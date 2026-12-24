//! 建立執行使用者命令的行程（REQ-328 FR-328-09、REQ-320 FR-320-06）。
//!
//! Bash 工具（含沙箱）與技能腳本都經過這裡，環境只在 `clean_env` 處理。
//! hook、`statusLine`、stdio MCP 與外掛安裝命令不經過這裡（比照 Claude Code）。
//! 目前只使用 `sh`；選用 bash 屬 D-225，在同一份程式上擴充。

use crate::env::subprocess::remove_inherited_credentials;
use crate::rm_guard;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

static CURRENT: LazyLock<Shell> = LazyLock::new(Shell::sh);

/// 執行命令的 shell。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    path: PathBuf,
}

/// 這個行程使用的 shell。
pub fn current() -> &'static Shell {
    &CURRENT
}

impl Shell {
    /// 系統的 `sh`，由 `PATH` 尋找。
    pub fn sh() -> Self {
        Self { path: PathBuf::from("sh") }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 直接執行 `command` 的行程。
    pub fn command(&self, command: &str) -> Command {
        let mut cmd = Command::new(&self.path);
        self.add_args(&mut cmd, command);
        cmd
    }

    /// 由 `wrapper`（例如 `bwrap … --`）執行 `command`；`program` 是在其中看到的 shell 路徑。
    pub fn append_to(&self, wrapper: &mut Command, program: &Path, command: &str) {
        wrapper.arg(program);
        self.add_args(wrapper, command);
    }

    fn add_args(&self, cmd: &mut Command, command: &str) {
        cmd.arg("-c").arg(command);
        self.clean_env(cmd);
    }

    /// 執行沒有執行權限的腳本。
    pub fn script(&self, script: &Path) -> Command {
        let mut cmd = Command::new(&self.path);
        cmd.arg(script);
        self.clean_env(&mut cmd);
        cmd
    }

    /// 命令不得繼承使用者的金鑰（D-116）；`PATH` 最前面加上 `rm` 的攔截程式（D-256）。
    fn clean_env(&self, cmd: &mut Command) {
        remove_inherited_credentials(cmd);
        if let Some(path) = rm_guard::path(std::env::var_os("PATH")) {
            cmd.env("PATH", path);
        }
    }
}

/// 給自行清空環境的呼叫端（技能腳本）：命令使用的 `PATH`，沒有設定時以 `default` 代替。
pub fn path_or(default: &str) -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_else(|| default.into());
    rm_guard::path(Some(path.clone())).unwrap_or(path)
}

#[cfg(test)]
mod tests;
