//! REQ-238: environment memory injection.
//!
//! Builds the per-run environment context block injected into ommd's system
//! prompt so the model knows the current working environment: working
//! directory, platform (OS + architecture), current date, and git status
//! (current branch + dirty flag). Aligned with Claude Code's per-user /
//! per-machine system prompt sections (see docs/requirements/sa/
//! REQ-238-environment-memory-injection.md).
//!
//! Every field is best-effort: an unreadable cwd, a missing git directory, or
//! an unavailable git binary simply omits that field and never fails the run
//! (NFR-238-02: local file reads plus two short-lived git processes).

use std::path::Path;

use chrono::Local;

use crate::repo_git;

pub(crate) mod probe;

/// Captured snapshot of the current execution environment.
#[derive(Debug, Clone, Default)]
pub struct EnvironmentInfo {
    /// Absolute current working directory.
    pub cwd: Option<String>,
    /// Platform description, e.g. `Linux x86_64`.
    pub platform: Option<String>,
    /// Current local date in ISO 8601 (`YYYY-MM-DD`).
    pub date: Option<String>,
    /// Current git branch name (`None` outside a git repository).
    pub git_branch: Option<String>,
    /// Whether the git working tree has uncommitted changes (`None` outside a
    /// git repository).
    pub git_dirty: Option<bool>,
}

/// Run `git <args>` in `cwd`; return trimmed stdout on success, else `None`.
fn git_output(cwd: &Path, args: &[&str]) -> Option<String> {
    repo_git::command(cwd, args)
        .ok()?
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Current git branch name; `None` outside a git repository.
pub fn git_branch(cwd: &Path) -> Option<String> {
    git_output(cwd, &["rev-parse", "--abbrev-ref", "HEAD"])
}

/// Whether the git working tree has uncommitted changes; `None` outside a git
/// repository. `git status --porcelain` 輸出為空表示乾淨，即 `Some(false)`
///；git 執行失敗（非倉庫或 git 不可用），或未受信任的 repo 設定了要執行的程式
/// 而略過（D-114）時回傳 `None`。
pub fn git_dirty(cwd: &Path) -> Option<bool> {
    repo_git::command(cwd, &["status", "--porcelain"])
        .ok()?
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| !String::from_utf8_lossy(&output.stdout).trim().is_empty())
}

/// Capture the current environment. Each field fails independently and safely.
pub fn capture_environment() -> EnvironmentInfo {
    capture_environment_inner(true)
}

/// Capture the environment without git fields (used when `--system-prompt[-file]`
/// replaces the system prompt: git status must not be sent).
pub fn capture_environment_no_git() -> EnvironmentInfo {
    capture_environment_inner(false)
}

fn capture_environment_inner(with_git: bool) -> EnvironmentInfo {
    // D-284：讀執行單元目錄（子代理進入 worktree 後指向該 worktree），不讀行程目錄。
    let cwd = crate::exec_cwd::current().ok();

    EnvironmentInfo {
        cwd: cwd.as_ref().map(|p| p.to_string_lossy().into_owned()),
        platform: Some(format!(
            "{} {}",
            capitalize(std::env::consts::OS),
            std::env::consts::ARCH
        )),
        date: Some(Local::now().format("%Y-%m-%d").to_string()),
        git_branch: if with_git {
            cwd.as_ref().and_then(|cwd| git_branch(cwd))
        } else {
            None
        },
        git_dirty: if with_git {
            cwd.as_ref().and_then(|cwd| git_dirty(cwd))
        } else {
            None
        },
    }
}

fn capitalize(s: &str) -> String {
    match s.chars().next() {
        None => s.to_string(),
        Some(first) => first.to_uppercase().collect::<String>() + &s[first.len_utf8()..],
    }
}

/// Render `info` as the system prompt text block; empty when nothing to
/// report.
pub fn render(info: &EnvironmentInfo) -> String {
    let mut lines: Vec<String> = Vec::with_capacity(5);
    lines.push("## Environment".to_string());
    if let Some(cwd) = &info.cwd {
        lines.push(format!("- cwd: {cwd}"));
    }
    if let Some(platform) = &info.platform {
        lines.push(format!("- platform: {platform}"));
    }
    if let Some(date) = &info.date {
        lines.push(format!("- date: {date}"));
    }
    match (&info.git_branch, info.git_dirty) {
        (Some(branch), Some(dirty)) => lines.push(format!(
            "- git: branch {branch} ({})",
            if dirty { "dirty" } else { "clean" }
        )),
        (Some(branch), None) => lines.push(format!("- git: branch {branch}")),
        (None, _) => {}
    }
    if lines.len() > 1 {
        lines.join("\n") + "\n"
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests;
