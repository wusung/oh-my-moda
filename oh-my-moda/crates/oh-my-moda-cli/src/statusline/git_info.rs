//! SA-377（REQ-076 FR-076-09、FR-076-10）：狀態列 JSON 的 git 欄位——查詢與解析。
//!
//! `payload.rs` 只負責把結果放進 JSON，不執行 git（裁決 1）。查詢一律經
//! `oh_my_moda_agent::repo_git::command`，不直接用 `Command::new("git")`（裁決 3）。
//!
//! 整次查詢逾時 2 秒，逾時終止 git 行程並省略欄位；沒有值的欄位一律省略
//! （裁決 7）。背景執行緒的啟動與 JSON 欄位組裝在另一個 commit 完成（裁決 2、6）。

use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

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
pub fn git_worktree_name(dir: &Path) -> Option<String> {
    let git_dir = run_git(dir, &["rev-parse", "--git-dir"])?;
    let mut segments: Vec<&str> = git_dir.split('/').filter(|segment| !segment.is_empty()).collect();
    let pos = segments.iter().position(|segment| *segment == "worktrees");
    let name = pos.and_then(|p| segments.get(p + 1)).filter(|n| !n.is_empty());
    name.map(|s| s.to_string())
}

/// 從 `origin` 解析 `workspace.repo`；沒有 `origin`、本機路徑、`file://` 或
/// 缺少 `owner`／`name` 時整個省略（裁決 4）。
pub fn repo_info(dir: &Path) -> Option<RepoInfo> {
    let url = run_git(dir, &["remote", "get-url", "origin"])?;
    parse_origin(url.trim())
}

/// 執行只讀取 metadata 的 git 子命令，回傳 stdout 內容；逾時終止行程並回傳 `None`。
fn run_git(dir: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = repo_git::command(dir, args).ok()?;
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let ok = status.success();
                let _ = child.wait();
                if !ok {
                    return None;
                }
                let mut out = Vec::new();
                child.stdout.take().unwrap().read_to_end(&mut out).ok()?;
                return String::from_utf8(out)
                    .ok()
                    .filter(|text| !text.trim().is_empty());
            }
            Ok(None) => {
                if started.elapsed() >= GIT_TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                thread::sleep(Duration::from_millis(25));
            }
            Err(_) => return None,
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

/// `scheme://` 之後的內容：已剝離使用者資訊、連接埠、查詢字串與 fragment。
fn strip_scheme(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    match scheme {
        "https" | "http" | "ssh" => Some(rest.to_string()),
        _ => None,
    }
}

/// 解析去除 scheme 後的內容。
fn parse_scheme_url(rest: &str) -> Option<RepoInfo> {
    // fragment 與查詢字串絕不進入 JSON、日誌或錯誤，這裡直接捨棄。
    let rest = rest.split('#').next().unwrap_or(rest).split('?').next().unwrap_or(rest);
    // `user:pass@host`：取最後一個 '@' 之後，帳號密碼不留存。
    let rest = rest.rsplit_once('@').map_or(rest, |(_, after)| after);
    let (host_part, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let host = host_part.split(':').next()?.to_string(); // 剝離連接埠
    if host.is_empty() {
        return None;
    }
    let segments: Vec<&str> = path.trim_matches('/').split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() < 2 {
        return None; // 缺少 owner 或 name
    }
    let name = segments.last().copied()?;
    let name = name.strip_suffix(".git").unwrap_or(&name).to_string();
    if name.is_empty() {
        return None;
    }
    Some(RepoInfo {
        host,
        owner: segments[..segments.len() - 1].join("/"),
        name,
    })
}

/// 解析 scp-like 語法 `git@host:path`。
fn parse_scp_like(url: &str) -> Option<RepoInfo> {
    let (_user, rest) = url.split_once('@')?;
    let (host, path) = rest.split_once(':')?;
    if host.is_empty() || path.is_empty() || path.starts_with('/') {
        return None;
    }
    let path = path.strip_suffix(".git").unwrap_or(path);
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() < 2 {
        return None;
    }
    let name = segments.last().copied()?;
    let name = name.strip_suffix(".git").unwrap_or(&name).to_string();
    if name.is_empty() {
        return None;
    }
    Some(RepoInfo {
        host: host.to_string(),
        owner: segments[..segments.len() - 1].join("/"),
        name: name.to_string(),
    })
}

#[cfg(test)]
mod tests;
