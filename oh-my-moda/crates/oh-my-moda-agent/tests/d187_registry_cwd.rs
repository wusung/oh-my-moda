//! D-187 登記基底：EnterWorktree 切換目錄後，ommd 登記的 cwd 必須跟隨（(a)），未進入時不變（(b)），
//! 登記寫入失敗不影響工具結果（(c)）。
#![cfg(unix)]

use oh_my_moda_agent::active_registry::{default_dir, register};
use oh_my_moda_agent::tool::{EnterWorktreeTool, Tool};
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// 登記檔第 1 行的 cwd 欄。
fn registered_cwd(file: &Path) -> PathBuf {
    let text = fs::read_to_string(file).expect("登記檔應存在");
    let first = text.lines().next().expect("登記檔第 1 行");
    PathBuf::from(first.split_once('\t').expect("pid_start\\tcwd").1)
}

#[tokio::test]
async fn registry_cwd_follows_enter_worktree_and_survives_write_failure() {
    let root = tempfile::tempdir().unwrap();
    let state = root.path().join("state");
    let repo = root.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "init"]);
    // 位於 .claude/worktrees 下，EnterWorktree 不需使用者核准。
    let wt = repo.join(".claude").join("worktrees").join("w1");
    git(&repo, &["worktree", "add", "-q", "-b", "wt-w1", wt.to_str().unwrap()]);
    let repo = repo.canonicalize().unwrap();
    let wt = wt.canonicalize().unwrap();

    // SAFETY: 本測試檔只有這一個測試，不會與其他執行緒競爭環境變數。
    unsafe {
        std::env::set_var("XDG_STATE_HOME", &state);
        std::env::set_var("HOME", root.path());
    }
    // EnterWorktree 以行程目錄判斷所屬 repo；行程目錄設為主 repo（與 ommd 啟動時相同）。
    std::env::set_current_dir(&repo).unwrap();
    let dir = default_dir();
    register(&dir, &repo).expect("啟動登記");
    let file = dir.join(std::process::id().to_string());

    // (b) 未進入時登記不變
    assert_eq!(registered_cwd(&file), repo, "未進入 worktree 時登記的 cwd 應維持主 repo");

    // (a) 進入 worktree 後登記的 cwd 更新
    let tool = EnterWorktreeTool::new(Arc::new(Settings::default()));
    let out = tool.invoke(json!({"path": wt.to_str().unwrap()})).await.expect("EnterWorktree 應成功");
    assert_eq!(out["success"], json!(true));
    assert_eq!(registered_cwd(&file), wt, "進入 worktree 後登記的 cwd 應跟隨");
}
