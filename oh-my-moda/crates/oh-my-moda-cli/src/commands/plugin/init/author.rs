//! 清單的作者（同 Claude Code）：名稱取 `--author` 或 git 的 `user.name`，email 一律取 git 的 `user.email`。

use oh_my_moda_agent::repo_git;
use serde::Serialize;
use std::process::Stdio;

#[derive(Serialize)]
pub(super) struct Author {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
}

impl std::fmt::Display for Author {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)?;
        self.email.iter().try_for_each(|email| write!(f, " <{email}>"))
    }
}

/// 沒有名稱時回 `None`，包括 `--author ""`。
pub(super) fn resolve(name: Option<String>) -> Option<Author> {
    let name = name.or_else(|| git_config("user.name")).filter(|n| !n.trim().is_empty())?;
    Some(Author { name, email: git_config("user.email") })
}

/// 以目前目錄為準，專案層優先於全域。沒有設定或無法執行 git 時回 `None`。
fn git_config(key: &str) -> Option<String> {
    let dir = std::env::current_dir().ok()?;
    let mut git = repo_git::command(&dir, &["config", "--get", key]).ok()?;
    let out = git.stdin(Stdio::null()).output().ok().filter(|out| out.status.success())?;
    let value = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!value.is_empty()).then_some(value)
}
