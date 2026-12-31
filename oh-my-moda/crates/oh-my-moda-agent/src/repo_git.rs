//! ommd 自行執行的 git（D-114／REQ-293 FR-293-11）。
//!
//! repo 的設定可以讓一般的 git 命令執行程式。資料夾未受信任時（`-p` 與子命令）：
//! - 停用 pager、`core.fsmonitor`、hooks、submodule 遞迴與所有傳輸協定；
//! - 會讀寫工作區內容的命令，在 repo 設定含 filter、textconv 等程式或條件式 include 時不執行；
//! - 這些命令也不進入 submodule：submodule 有自己的設定，不在上面的檢查範圍內。
//!
//! 模型透過 Bash 執行的 git 不經過這裡，由權限規則管制。

use oh_my_moda_config::env::subprocess::sensitive_command;
use oh_my_moda_config::trust::{session_level, TrustLevel};
use std::path::Path;
use std::process::{Command, Output};

/// 只讀寫 refs、設定或 index，不會套用 filter 的子命令。其他一律先檢查 repo 設定。
const METADATA_ONLY: &[&str] =
    &["branch", "config", "for-each-ref", "ls-files", "merge-base", "remote", "rev-list", "rev-parse", "symbolic-ref", "update-ref"];

/// 值是「要執行的程式」、又無法以 `-c` 逐一停用的設定鍵。
/// `includeIf` 的條件可能到新 worktree 內才成立，檢查當下看不到引入的內容，因此一律視為不安全。
const PROGRAM_KEYS: &str = r"includeif\.|filter\.|hook\.|merge\..*\.driver$|diff\.external$|diff\..*\.(command|textconv)$";

/// 不進入 submodule，但保留 submodule 指標變更。寫在命令列才能蓋過 `submodule.<name>.ignore`。
const SUBMODULE_POINTERS_ONLY: &[&str] = &["--ignore-submodules=dirty", "--submodule=short"];

const OVERRIDES: [(&str, &str); 3] =
    [("core.fsmonitor", "false"), ("core.hooksPath", "/dev/null"), ("submodule.recurse", "false")];

/// 未受信任的 repo 指定了要執行的程式，因此不執行 git。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepoRunsPrograms;

impl std::fmt::Display for RepoRunsPrograms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("skipped git: this folder is not trusted and its git configuration can run programs")
    }
}

impl std::error::Error for RepoRunsPrograms {}

/// 執行 git 前要做的事；非同步的呼叫端（D-422）自行執行兩個命令。
pub(crate) enum Plan {
    Run(Command),
    /// 先執行 `query`，[`names_program`] 為否才執行 `then`。
    Check { query: Command, then: Command },
}

/// 在 `dir` 執行 `git <args>` 的命令；`args[0]` 必須是子命令。呼叫端可再附加參數。
pub fn command(dir: &Path, args: &[&str]) -> Result<Command, RepoRunsPrograms> {
    command_at(session_level(), dir, args)
}

fn command_at(level: TrustLevel, dir: &Path, args: &[&str]) -> Result<Command, RepoRunsPrograms> {
    match plan_at(level, dir, args)? {
        Plan::Run(cmd) => Ok(cmd),
        Plan::Check { mut query, then } => {
            if names_program(query.output().ok()) { Err(RepoRunsPrograms) } else { Ok(then) }
        }
    }
}

pub(crate) fn plan(dir: &Path, args: &[&str]) -> Result<Plan, RepoRunsPrograms> {
    plan_at(session_level(), dir, args)
}

fn plan_at(level: TrustLevel, dir: &Path, args: &[&str]) -> Result<Plan, RepoRunsPrograms> {
    if level != TrustLevel::Untrusted {
        let mut cmd = sensitive_command("git");
        cmd.current_dir(dir).args(args);
        return Ok(Plan::Run(cmd));
    }
    let subcommand = args.first().copied().unwrap_or_default();
    // `worktree list` 用於禁止寫入其他 worktree，略過會讓該限制失效。
    let metadata_only = METADATA_ONLY.contains(&subcommand) || args.starts_with(&["worktree", "list"]);
    let mut cmd = restricted(dir);
    if metadata_only {
        cmd.args(args);
        return Ok(Plan::Run(cmd));
    }
    // (緊接在子命令之後的參數, 只影響這個子命令的設定鍵)
    let (flags, extra_keys): (&[&str], &str) = match args {
        ["diff", ..] => (SUBMODULE_POINTERS_ONLY, ""),
        // `<rev>:<path>` 可能是指向 commit 的 gitlink，顯示 commit 時會驗證簽章。
        ["show", ..] => (SUBMODULE_POINTERS_ONLY, r"|gpg\.(.*\.)?program$"),
        ["status", ..] => (&["--ignore-submodules=all"], ""),
        // 在目標 worktree 內執行 status；只屬於該 worktree 的設定從 `dir` 查不到。
        ["worktree", "remove", ..] => (&[], r"|extensions\.worktreeconfig$"),
        ["worktree", "add", ..] | ["apply" | "cat-file", ..] => (&[], ""),
        // 新的子命令要先確認不會進入 submodule，並加入測試 `d114_git_matrix`。
        _ => return Err(RepoRunsPrograms),
    };
    cmd.arg(subcommand).args(flags).args(&args[1..]);
    Ok(Plan::Check { query: program_query(dir, extra_keys), then: cmd })
}

fn restricted(dir: &Path) -> Command {
    let mut cmd = sensitive_command("git");
    cmd.current_dir(dir).args(["--no-pager", "--no-optional-locks"]);
    for (key, value) in OVERRIDES {
        cmd.arg("-c").arg(format!("{key}={value}"));
    }
    forbid_transports(&mut cmd);
    cmd
}

/// partial clone 缺物件時 git 會自動連線，經由 repo 指定的 ssh 命令或 `ext::` 執行程式。
fn forbid_transports(cmd: &mut Command) {
    cmd.env("GIT_ALLOW_PROTOCOL", "none").env("GIT_NO_LAZY_FETCH", "1");
}

/// 會自行呼叫 git 的外部工具（`gh`、`glab`）：未受信任時以環境變數傳入同樣的覆寫。
pub fn restrict_tool(cmd: &mut Command) {
    restrict_tool_at(session_level(), cmd);
}

fn restrict_tool_at(level: TrustLevel, cmd: &mut Command) {
    if level != TrustLevel::Untrusted {
        return;
    }
    cmd.env("GIT_PAGER", "cat"); // 優先於 `core.pager` 與 `pager.*`
    cmd.env("GIT_CONFIG_COUNT", OVERRIDES.len().to_string());
    for (i, (key, value)) in OVERRIDES.iter().enumerate() {
        cmd.env(format!("GIT_CONFIG_KEY_{i}"), key).env(format!("GIT_CONFIG_VALUE_{i}"), value);
    }
}

/// 查詢 repo 自己的設定（含 include 的檔案）是否指定了程式。
/// 不使用 restricted()：該函式會加入 `-c core.fsmonitor=false` 等覆寫，會讓
/// 查詢自身偵測到 core.fsmonitor 並誤判。
fn program_query(dir: &Path, extra_keys: &str) -> Command {
    let keys = format!("^({PROGRAM_KEYS}{extra_keys})");
    let query = ["config", "--includes", "--show-scope", "--name-only", "--get-regexp", &keys];
    let mut cmd = sensitive_command("git");
    cmd.current_dir(dir);
    cmd.env("GIT_ALLOW_PROTOCOL", "none").env("GIT_NO_LAZY_FETCH", "1");
    cmd.args(query);
    cmd
}

#[cfg(test)]
fn runs_programs(dir: &Path, extra_keys: &str) -> bool {
    names_program(program_query(dir, extra_keys).output().ok())
}

/// [`program_query`] 的結果是否代表 repo 指定了程式。無法確認時視為是。
pub(crate) fn names_program(out: Option<Output>) -> bool {
    let Some(out) = out else { return true };
    match out.status.code() {
        Some(1) => false, // 沒有符合的鍵
        Some(0) => {
            let text = String::from_utf8_lossy(&out.stdout);
            text.lines().any(|l| !matches!(l.split('\t').next(), Some("system" | "global")))
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests;
