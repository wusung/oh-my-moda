//! Bash 工具（含沙箱）與技能腳本使用的 shell（D-225，REQ-320 FR-320-01～06、REQ-328 FR-328-09）。
//!
//! - [`current`] 是唯一的來源：執行、權限判定、工具說明與 `ommd doctor` 都用同一個結果。
//!   第一次需要時才選，之後在整個行程內不變。
//! - `search`：選用順序；`probe`：確認候選程式是 bash；`project_env`：不採用的專案層變數。
//! - 只用 bash，沒有時退回 `sh`。不用 zsh：權限解析不支援它的語法。
//! - 環境只在 `clean_env` 處理。hook、`statusLine`、stdio MCP 與外掛安裝命令不經過這裡，維持 `sh`（比照 Claude Code）。

use crate::bash_script::ShellKind;
use crate::env::subprocess::{remove_inherited_credentials, sensitive_command};
use crate::rm_guard;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

mod probe;
mod project_env;
mod search;
mod snapshot;

pub use search::{Choice, Search};
pub use snapshot::bashrc_snapshot;

/// 找不到 bash 時的警告（FR-320-03）。
pub const NOT_FOUND: &str =
    "bash not found; the Bash tool is using sh, so bash syntax such as [[ ]] and arrays will fail";

/// 不傳給命令的變數（FR-320-04）。前兩個會執行檔案，可能把金鑰帶回來；
/// 其餘改變 bash 的語法，使權限判定與實際執行不同。
pub const REMOVED: [&str; 6] = ["BASH_ENV", "ENV", "SHELLOPTS", "BASHOPTS", "POSIXLY_CORRECT", "BASH_COMPAT"];

static CURRENT: OnceLock<Shell> = OnceLock::new();

/// 選用的 shell。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    path: PathBuf,
    /// bash 的版本；`sh` 為 `None`。
    version: Option<String>,
}

/// 這個行程使用的 shell。第一次呼叫時選擇，必要時在 stderr 警告一次。
pub fn current() -> &'static Shell {
    CURRENT.get_or_init(|| {
        project_env::report();
        let Choice { shell, warnings } = Search::from_environment().choose();
        for warning in warnings {
            eprintln!("warning: {warning}");
        }
        crate::debug::log_with("shell", || format!("Bash tool shell: {}", shell.describe()));
        shell
    })
}

/// 在第一次使用之前指定結果，供測試模擬沒有 bash 的環境；已經選過時回傳 `Err`。
pub fn fix(shell: Shell) -> Result<(), Shell> {
    CURRENT.set(shell)
}

impl Shell {
    fn bash(path: PathBuf, version: String) -> Self {
        Self { path, version: Some(version) }
    }

    /// 系統的 `sh`，可能是 dash 或 bash。
    pub fn sh() -> Self {
        Self { path: PathBuf::from("sh"), version: None }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 權限判定應採用的解讀（FR-320-08）。
    pub fn kind(&self) -> ShellKind {
        if self.version.is_some() { ShellKind::Bash } else { ShellKind::Sh }
    }

    /// 例如 `/bin/bash (bash 5.3.9(1)-release)`。
    pub fn describe(&self) -> String {
        match &self.version {
            Some(version) => format!("{} (bash {version})", self.path.display()),
            None => format!("{} (bash not found)", self.path.display()),
        }
    }

    /// 直接執行 `command` 的行程。
    pub fn command(&self, command: &str) -> Command {
        let mut cmd = sensitive_command(&self.path);
        self.add_args(&mut cmd, command);
        cmd
    }

    /// 只加上 `command` 的參數（`-c 命令` 與環境），程式由呼叫端決定（例如 `systemd-run … -- <shell>`）。
    /// 與 [`Shell::command`] 的參數完全相同。
    pub fn add_command_args(&self, cmd: &mut Command, command: &str) {
        self.add_args(cmd, command);
    }

    /// 由 `wrapper`（例如 `bwrap … --`）執行 `command`；`program` 是在其中看到的 shell 路徑。
    pub fn append_to(&self, wrapper: &mut Command, program: &Path, command: &str) {
        wrapper.arg(program);
        self.add_args(wrapper, command);
    }

    /// 確認候選程式用；不加攔截程式，因為第一次使用時要先安裝，機器忙碌時可能超過確認的時限。
    fn check_command(&self, command: &str) -> Command {
        let mut cmd = sensitive_command(&self.path);
        self.add_command(&mut cmd, command);
        self.clean_vars(&mut cmd);
        cmd
    }

    fn add_args(&self, cmd: &mut Command, command: &str) {
        self.add_command(cmd, command);
        self.clean_env(cmd);
    }

    fn add_command(&self, cmd: &mut Command, command: &str) {
        if self.kind() == ShellKind::Bash {
            // `--norc`：有 `SSH_CLIENT` 而沒有 `SHLVL` 時，`bash -c` 也會載入 `~/.bashrc`
            cmd.args(["--noprofile", "--norc"]);
        }
        cmd.arg("-c").arg(command);
    }

    /// 執行沒有執行權限的腳本：shebang 指定 `sh` 時用 `sh`，其餘用選用的 shell。
    pub fn script(&self, script: &Path) -> Command {
        let bash = self.kind() == ShellKind::Bash && !asks_for_sh(script);
        let mut cmd = sensitive_command(if bash { self.path.as_path() } else { Path::new("sh") });
        if bash {
            cmd.args(["--noprofile", "--norc"]);
        }
        cmd.arg(script);
        self.clean_env(&mut cmd);
        cmd
    }

    /// 命令的環境：[`Shell::clean_vars`]，再於 `PATH` 最前面加上 `rm` 的攔截程式（D-256）。
    fn clean_env(&self, cmd: &mut Command) {
        self.clean_vars(cmd);
        if let Some(path) = rm_guard::path(std::env::var_os("PATH")) {
            cmd.env("PATH", path);
        }
    }

    /// 移除金鑰（D-116）與 [`REMOVED`]；使用者匯出的函式保留。
    /// `check_command` 直接以 `Command::new` 建立，需在此移除金鑰。
    fn clean_vars(&self, cmd: &mut Command) {
        remove_inherited_credentials(cmd);
        for name in REMOVED {
            cmd.env_remove(name);
        }
        if self.kind() == ShellKind::Bash {
            cmd.env("SHELL", &self.path);
        }
        // 有 `SSH_CLIENT` 而 `SHLVL` 太小時，命令中再執行的 `bash -c` 會載入 `~/.bashrc`，把金鑰帶回來
        let level = std::env::var("SHLVL").ok().and_then(|v| v.parse::<i64>().ok());
        if level.is_none_or(|n| n < 1) {
            cmd.env("SHLVL", "1");
        }
    }
}

/// 給自行清空環境的呼叫端（技能腳本）：命令使用的 `PATH`，沒有設定時以 `default` 代替。
pub fn path_or(default: &str) -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_else(|| default.into());
    rm_guard::path(Some(path.clone())).unwrap_or(path)
}

/// 第一行是否為 `#!/bin/sh`、`#!/usr/bin/env sh` 等。
fn asks_for_sh(script: &Path) -> bool {
    use std::io::Read;
    let mut head = Vec::new();
    let read = std::fs::File::open(script).and_then(|f| f.take(256).read_to_end(&mut head));
    let head = String::from_utf8_lossy(&head);
    let Some(line) = head.lines().next().and_then(|l| l.strip_prefix("#!")).filter(|_| read.is_ok()) else { return false };
    let name = |word: &str| word.rsplit('/').next().unwrap_or_default().to_string();
    let mut words = line.split_whitespace().map(name);
    match words.next().as_deref() {
        Some("env") => words.find(|w| !w.starts_with('-') && !w.contains('=')).as_deref() == Some("sh"),
        program => program == Some("sh"),
    }
}

#[cfg(all(test, unix))]
mod tests;
