//! SA-377（REQ-076 FR-076-09、FR-076-10）：狀態列 JSON 的 git 欄位——查詢與解析。
//!
//! `payload.rs` 只負責把結果放進 JSON，不執行 git（裁決 1）。查詢一律經
//! `oh_my_moda_agent::repo_git::command`，不直接用 `Command::new("git")`（裁決 3）。
//!
//! 整次查詢逾時 2 秒，逾時終止 git 整個行程群組並省略欄位；沒有值的欄位一律省略
//! （裁決 7）。背景執行緒的啟動與 JSON 欄位組裝在另一個 commit 完成（裁決 2、6）。

use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use super::exec::{kill_group, spawn_reader};
use oh_my_moda_agent::repo_git;

/// 整次 git 查詢的上限；逾時終止 git 行程，呼叫端省略欄位。
pub const GIT_TIMEOUT: Duration = Duration::from_secs(2);

/// `workspace.repo`：由 `origin` 遠端來源解析，不含帳號、密碼、連接埠、
/// 查詢字串與 fragment（裁決 4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoInfo {
    pub host: String,
    /// `owner` 可含斜線（GitLab 子群組 `g/sub`）。
    pub owner: String,
    pub name: String,
}

/// 目前目錄所在的 linked worktree 名稱：git 管理目錄 `worktrees/<名稱>` 的最後一段。
/// 主工作樹與非 git 目錄回傳 `None`（裁決 5）。
///
/// `deadline` 由呼叫端統一算出（`Instant::now() + GIT_TIMEOUT`），已過期不啟動 git。
pub fn git_worktree_name(dir: &Path, deadline: Instant) -> Option<String> {
    if Instant::now() >= deadline {
        return None;
    }
    // 一次查出 git-dir 與 common-dir，輸出兩行，逐行取出（名稱不含換行）。
    let output = run_git(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-dir", "--git-common-dir"],
        deadline,
    )?;
    let mut lines = output.split('\n');
    let git_dir = Path::new(lines.next()?);
    let common_dir = Path::new(lines.next()?);
    linked_name(git_dir, common_dir)
}

/// 純函式：git-dir 等於 `<common-dir>/worktrees/<名稱>` 且不再往下嵌套時
/// 才回傳 `<名稱>`；主工作樹、非 git 目錄、submodule 皆回 `None`。
pub(super) fn linked_name(git_dir: &Path, common_dir: &Path) -> Option<String> {
    let relative = git_dir.strip_prefix(common_dir).ok()?;
    let mut parts = relative.components();
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Component::Normal(dir)), Some(Component::Normal(name)), None) if dir == "worktrees" => {
            Some(name.to_string_lossy().into_owned())
        }
        _ => None,
    }
}

/// 從 `origin` 解析 `workspace.repo`；沒有 `origin`、本機路徑、`file://` 或
/// 缺少 `owner`／`name` 時整個省略（裁決 4）。
pub fn repo_info(dir: &Path, deadline: Instant) -> Option<RepoInfo> {
    if Instant::now() >= deadline {
        return None;
    }
    let url = run_git(dir, &["remote", "get-url", "origin"], deadline)?;
    parse_origin(url.trim())
}

/// 目前目錄的分支；detached 或查不到時回傳 `None`（裁決 6）。
pub fn branch(dir: &Path, deadline: Instant) -> Option<String> {
    if Instant::now() >= deadline {
        return None;
    }
    run_git(dir, &["symbolic-ref", "--quiet", "--short", "HEAD"], deadline)
}

/// 執行只讀取 metadata 的 git 子命令，回傳 stdout 內容（不含尾部換行）；逾時
/// 終止整個行程群組並回傳 `None`。`stdin` 設為 `null()`，git 不可讀使用者輸入。
fn run_git(dir: &Path, args: &[&str], deadline: Instant) -> Option<String> {
    let mut cmd = repo_git::command(dir, args).ok()?;
    cmd.stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let rx = spawn_reader(Some(stdout), 64 * 1024);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let remaining = deadline
                    .saturating_duration_since(Instant::now())
                    .max(Duration::from_millis(50));
                match rx.recv_timeout(remaining) {
                    Ok(out) => {
                        return String::from_utf8(out)
                            .ok()
                            .map(|text| text.trim_end_matches(['\n', '\r']).to_string())
                            .filter(|text| !text.is_empty());
                    }
                    Err(_) => {
                        kill_group(&mut child);
                        return None;
                    }
                }
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    kill_group(&mut child);
                    return None;
                }
                thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                kill_group(&mut child);
                return None;
            }
        }
    }
}

/// 解析 `git remote get-url origin` 輸出的 URL，回傳 `(host, owner, name)`。
fn parse_origin(url: &str) -> Option<RepoInfo> {
    if url.is_empty() || url.starts_with("file://") {
        return None;
    }
    if let Some(rest) = strip_scheme(url) {
        return parse_scheme_url(rest);
    }
    // scp-like：`git@host:path`；本機路徑（含相對路徑）不解析。
    parse_scp_like(url)
}

/// `scheme://` 之後的內容，不剝離使用者資訊（由 `parse_scheme_url` 處理）。
fn strip_scheme(url: &str) -> Option<&str> {
    let (scheme, rest) = url.split_once("://")?;
    match scheme {
        "https" | "http" | "ssh" => Some(rest),
        _ => None,
    }
}

/// 解析去除 scheme 後的內容。
fn parse_scheme_url(rest: &str) -> Option<RepoInfo> {
    // fragment 與查詢字串絕不進入 JSON、日誌或錯誤，這裡直接捨棄。
    let rest = rest.split('#').next().unwrap_or(rest);
    let rest = rest.split('?').next().unwrap_or(rest);
    // 用第一個 '/' 分成 authority 與路徑。
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i + 1..]),
        None => (rest, ""),
    };
    // 路徑含 '@' 時無法判斷歸屬，整個省略。
    if path.contains('@') {
        return None;
    }
    // authority 取最後一個 '@' 之後（去掉 userinfo），再解析 host。
    let hostpart = authority.rsplit_once('@').map_or(authority, |(_, after)| after);
    from_parts(host_of(hostpart)?, path)
}

/// 解析 scp-like 語法 `git@host:path`。
fn parse_scp_like(url: &str) -> Option<RepoInfo> {
    // 第一個 ':' 之前若含 '/'，視為本機路徑，省略。
    let colon = url.find(':')?;
    if url[..colon].contains('/') {
        return None;
    }
    let (left, right) = url.split_at(colon);
    let path = &right[1..];
    let path = path.split('?').next().unwrap_or(path).split('#').next().unwrap_or(path);
    // 路徑含 '@' 時整個省略。
    if path.contains('@') {
        return None;
    }
    // userinfo 不應含多個 '@'，否則歸屬不明，整個省略。
    if left.matches('@').count() != 1 {
        return None;
    }
    let host = left.split_once('@').map_or(left, |(_, after)| after);
    from_parts(host, path)
}

/// 從 `host:port` 或 `[::1]:port` 取出 host，不含連接埠。
/// IPv6 保留方括號；沒有 `]` 時省略。
fn host_of(authority: &str) -> Option<&str> {
    if authority.starts_with('[') {
        return authority.find(']').map(|end| &authority[..=end]);
    }
    authority.split(':').next()
}

/// 由 `host` 與路徑片段組成 `RepoInfo`；路徑需至少 `owner/name` 兩段，
/// `name` 只去掉一次結尾的 `.git`。
fn from_parts(host: &str, path: &str) -> Option<RepoInfo> {
    if host.is_empty() {
        return None;
    }
    let segments: Vec<&str> = path
        .trim_matches('/')
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() < 2 {
        return None;
    }
    let name = segments.last()?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    if name.is_empty() {
        return None;
    }
    Some(RepoInfo {
        host: host.to_string(),
        owner: segments[..segments.len() - 1].join("/"),
        name: name.to_string(),
    })
}

/// 背景 git 查詢的對象，也是快取的鍵。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Target {
    pub cwd: PathBuf,
    /// (worktree 路徑, 進入 worktree 前的原目錄)
    pub worktree: Option<(PathBuf, PathBuf)>,
}

/// 背景 git 查詢的結果；全部 `None` 表示沒有 git 欄位。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct GitFields {
    pub git_worktree: Option<String>,
    pub repo: Option<RepoInfo>,
    pub branch: Option<String>,
    pub original_branch: Option<String>,
}

#[cfg(test)]
mod tests;
