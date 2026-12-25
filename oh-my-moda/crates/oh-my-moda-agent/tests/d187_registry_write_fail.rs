//! D-187 登記基底 (c)：登記寫入失敗（登記檔位置被目錄佔住）時，EnterWorktree 仍成功，
//! 警告附在結果訊息。獨立成一個測試二進位，因為行程的工作目錄狀態會跨測試保留。
#![cfg(unix)]

use oh_my_moda_agent::active_registry::{default_dir, register};
use oh_my_moda_agent::tool::{EnterWorktreeTool, Tool};
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::fs;
use std::path::Path;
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

#[tokio::test]
async fn enter_worktree_succeeds_when_registry_write_fails() {
    let root = tempfile::tempdir().unwrap();
    let state = root.path().join("state");
    let repo = root.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "init"]);
    let wt = repo.join(".claude").join("worktrees").join("w1");
    git(&repo, &["worktree", "add", "-q", "-b", "wt-w1", wt.to_str().unwrap()]);
    let repo = repo.canonicalize().unwrap();
    let wt = wt.canonicalize().unwrap();

    // SAFETY: 本測試檔只有這一個測試，不會與其他執行緒競爭環境變數。
    unsafe {
        std::env::set_var("XDG_STATE_HOME", &state);
        std::env::set_var("HOME", root.path());
    }
    std::env::set_current_dir(&repo).unwrap();

    let dir = default_dir();
    register(&dir, &repo).expect("啟動登記");
    // 登記檔位置被目錄佔住 → 之後的改寫必定失敗。
    let file = dir.join(std::process::id().to_string());
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();

    let tool = EnterWorktreeTool::new(Arc::new(Settings::default()));
    let out = tool.invoke(json!({"path": wt.to_str().unwrap()})).await.expect("登記失敗時 EnterWorktree 仍應成功");
    assert_eq!(out["success"], json!(true));
    let msg = out["message"].as_str().unwrap();
    assert!(msg.contains("ommd 登記"), "登記失敗應以警告附在結果訊息：{msg}");
    assert!(msg.contains("Switched to existing worktree"), "工具結果本體不應改變：{msg}");
}
