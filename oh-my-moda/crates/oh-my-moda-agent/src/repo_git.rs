//! ommd 自行執行的 git（D-114／REQ-293 FR-293-11）。
//!
//! repo 的設定可以讓一般的 git 命令執行程式。資料夾未受信任時（`-p` 與子命令）：
//! - 停用 pager、`core.fsmonitor`、hooks、submodule 遞迴與所有傳輸協定；
//! - 會讀寫工作區內容的命令，在 repo 設定含 filter、textconv 等程式或條件式 include 時不執行；
//! - 這些命令也不進入 submodule：submodule 有自己的設定，不在上面的檢查範圍內。
//!
//! `core.fsmonitor` 與 git hook 指定的程式拿得到行程的環境變數，因此受信任的資料夾也一律停用
//! （D-382、D-385）。git 2.54 起可用設定定義 hook（`hook.<名>.command`），不受
//! `core.hooksPath` 控制，需逐一停用。
//!
//! 模型透過 Bash 執行的 git 不經過這裡，由權限規則管制。

use oh_my_moda_config::env::subprocess::sensitive_command;
use oh_my_moda_config::trust::{session_level, TrustLevel};
use std::path::Path;
use std::process::Command;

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

/// 受信任的資料夾也套用的覆寫（以 GIT_CONFIG_* 環境變數傳入，保持 `git <子命令>` argv 不變）。
const ALWAYS: [(&str, &str); 2] = [("core.fsmonitor", "false"), ("core.hooksPath", "/dev/null")];

/// `--config-env` 取值用的環境變數；名稱含 `=` 的鍵無法用 `-c` 表示。
const FALSE_ENV: &str = "OMMD_GIT_FALSE";

/// 未受信任的 repo 指定了要執行的程式，因此不執行 git。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepoRunsPrograms;

impl std::fmt::Display for RepoRunsPrograms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("skipped git: this folder is not trusted and its git configuration can run programs")
    }
}

impl std::error::Error for RepoRunsPrograms {}

/// 在 `dir` 執行 `git <args>` 的命令；`args[0]` 必須是子命令。呼叫端可再附加參數。
pub fn command(dir: &Path, args: &[&str]) -> Result<Command, RepoRunsPrograms> {
    command_at(session_level(), dir, args)
}

fn command_at(level: TrustLevel, dir: &Path, args: &[&str]) -> Result<Command, RepoRunsPrograms> {
    if level != TrustLevel::Untrusted {
        let mut cmd = sensitive_command("git");
        cmd.current_dir(dir);
        // 覆寫與設定式 hook 停用以 GIT_CONFIG_* 傳入，保持 argv 為 `git <子命令> …`，
        // 不打亂呼叫方（或測試用假指令）對參數位置的假設。
        let hooks = config_hooks(dir)?;
        let mut pairs: Vec<(String, String)> =
            ALWAYS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        pairs.extend(hooks.iter().map(|name| (format!("hook.{name}.enabled"), "false".into())));
        append_config(&mut cmd, 0, &pairs);
        cmd.args(args);
        return Ok(cmd);
    }
    let subcommand = args.first().copied().unwrap_or_default();
    // `worktree list` 用於禁止寫入其他 worktree，略過會讓該限制失效。
    let metadata_only = METADATA_ONLY.contains(&subcommand) || args.starts_with(&["worktree", "list"]);
    let mut cmd = restricted(dir);
    disable_config_hooks(&mut cmd, &config_hooks(dir)?);
    if metadata_only {
        cmd.args(args);
        return Ok(cmd);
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
    if runs_programs(dir, extra_keys) {
        return Err(RepoRunsPrograms);
    }
    cmd.arg(subcommand).args(flags).args(&args[1..]);
    Ok(cmd)
}

/// 生效設定中以 `hook.<名>.*` 定義的 hook 名稱。讀取設定不會執行 hook。
/// 讀不到設定時不執行 git；找不到 git 則回空清單，由之後的命令回報原因。
fn config_hooks(dir: &Path) -> Result<Vec<String>, RepoRunsPrograms> {
    let mut cmd = sensitive_command("git");
    cmd.current_dir(dir);
    let out = match cmd.args(["config", "--includes", "--null", "--name-only", "--get-regexp", r"^hook\."]).output() {
        Ok(out) => out,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(RepoRunsPrograms),
    };
    match out.status.code() {
        Some(0 | 1) => Ok(hook_names(&String::from_utf8_lossy(&out.stdout))),
        _ => Err(RepoRunsPrograms),
    }
}

/// `--null --name-only` 輸出中的子區段名稱；名稱本身可以含 `.`、空白或 `=`。
fn hook_names(listing: &str) -> Vec<String> {
    let keys = listing.split('\0').filter_map(|key| key.strip_prefix("hook."));
    let mut names: Vec<String> = keys.filter_map(|rest| rest.rsplit_once('.')).map(|(name, _)| name.to_string()).collect();
    names.sort();
    names.dedup();
    names
}

/// 在子命令之前逐一停用設定式 hook。參數直接傳給行程，不經 shell。
fn disable_config_hooks(cmd: &mut Command, names: &[String]) {
    for name in names {
        let key = format!("hook.{name}.enabled");
        if name.contains('=') {
            // git 以最後一個 `=` 切開 `--config-env`，以第一個 `=` 切開 `-c`。
            cmd.env(FALSE_ENV, "false").arg(format!("--config-env={key}={FALSE_ENV}"));
        } else {
            cmd.arg("-c").arg(format!("{key}=false"));
        }
    }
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

/// 會自行呼叫 git 的外部工具（`gh`、`glab`）：以環境變數傳入同樣的覆寫。
pub fn restrict_tool(cmd: &mut Command) {
    restrict_tool_at(session_level(), cmd);
}

fn restrict_tool_at(level: TrustLevel, cmd: &mut Command) {
    if level != TrustLevel::Untrusted {
        // 使用者自己以環境變數傳入的 git 設定要保留，接在其後。
        append_tool_config(cmd, inherited_count(std::env::var("GIT_CONFIG_COUNT").ok()), &ALWAYS);
        return;
    }
    cmd.env("GIT_PAGER", "cat"); // 優先於 `core.pager` 與 `pager.*`
    append_tool_config(cmd, 0, &OVERRIDES);
}

/// 使用者以環境變數傳入的 git 設定筆數。
fn inherited_count(value: Option<String>) -> usize {
    value.and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// `pairs` 之後再停用工作目錄生效設定中的 hook；讀不到時只靠 `core.hooksPath`。
fn append_tool_config(cmd: &mut Command, start: usize, pairs: &[(&str, &str)]) {
    let dir = cmd.get_current_dir().map(Path::to_path_buf);
    let names = dir.and_then(|d| config_hooks(&d).ok()).unwrap_or_default();
    let mut all: Vec<(String, String)> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    all.extend(names.iter().map(|name| (format!("hook.{name}.enabled"), "false".into())));
    append_config(cmd, start, &all);
}

/// 以 GIT_CONFIG_KEY_* / GIT_CONFIG_COUNT 傳入設定；不改動 argv。
fn append_config(cmd: &mut Command, start: usize, pairs: &[(String, String)]) {
    cmd.env("GIT_CONFIG_COUNT", (start + pairs.len()).to_string());
    for (i, (key, value)) in pairs.iter().enumerate() {
        cmd.env(format!("GIT_CONFIG_KEY_{}", start + i), key).env(format!("GIT_CONFIG_VALUE_{}", start + i), value);
    }
}

/// repo 自己的設定（含 include 的檔案）是否指定了程式。無法確認時視為是。
/// 不使用 restricted()：該函式會加入 `-c core.fsmonitor=false` 等覆寫，會讓
/// runs_programs 自身偵測到 core.fsmonitor 並誤判。
fn runs_programs(dir: &Path, extra_keys: &str) -> bool {
    let keys = format!("^({PROGRAM_KEYS}{extra_keys})");
    let query = ["config", "--includes", "--show-scope", "--name-only", "--get-regexp", &keys];
    let mut cmd = sensitive_command("git");
    cmd.current_dir(dir);
    cmd.env("GIT_ALLOW_PROTOCOL", "none").env("GIT_NO_LAZY_FETCH", "1");
    let Ok(out) = cmd.args(query).output() else { return true };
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
