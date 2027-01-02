use super::*;
use crate::exec_cwd;
use crate::tool::agent::depth;
use crate::tool::bash::tasks::{self, Starter};
use std::path::PathBuf;
use uuid::Uuid;

#[tokio::test]
async fn now_captures_current_depth_and_cwd() {
    let process = std::env::current_dir().unwrap();
    let captured = Captured::now().unwrap();
    assert_eq!(captured.cwd, process);
    assert_eq!(captured.depth, depth::current());
}

#[tokio::test]
async fn scope_restores_captured_depth_and_cwd() {
    let process = std::env::current_dir().unwrap();
    let outer_depth = depth::current();
    let outer_cwd = exec_cwd::current().unwrap();

    // 在 scope_in 內（不影響 MAIN），以 Captured 擷取並還原。
    let inner_target = process.join("inner-target");
    exec_cwd::scope_in(&inner_target, async {
        let captured = Captured::now().unwrap();
        let captured_depth = captured.depth;
        let captured_cwd = captured.cwd.clone();
        assert_eq!(captured_cwd, inner_target, "captured cwd should be the inner directory");
        assert_eq!(captured_depth, outer_depth, "captured depth should match outer");

        // 在捕獲的範圍內執行，應該看到捕獲的值。
        captured.scope(async {
            assert_eq!(depth::current(), captured_depth, "scope should restore depth");
            assert_eq!(exec_cwd::current().unwrap(), captured_cwd, "scope should restore cwd");
        }).await;

        // 離開 scope 後，應該回到 scope_in 設定的值。
        assert_eq!(depth::current(), outer_depth);
        assert_eq!(exec_cwd::current().unwrap(), inner_target);
    }).await;

    // 離開 scope_in 後應該還原。
    assert_eq!(exec_cwd::current().unwrap(), outer_cwd);
}

#[tokio::test]
async fn scope_without_captured_uses_main_session_values() {
    // 沒有 scope 時，新的工作內會讀到主會話的值。
    let process = std::env::current_dir().unwrap();
    let outer_depth = depth::current();

    // 在沒有 Captured 包住的情況下，直接讀取。
    assert_eq!(depth::current(), outer_depth);
    assert_eq!(exec_cwd::current().unwrap(), process);
}

#[test]
fn captured_now_starter_is_main() {
    let captured = Captured::now().unwrap();
    assert!(matches!(captured.starter, Starter::Main));
}

#[tokio::test]
async fn scope_restores_subagent_starter() {
    // 子代理啟動的工作在新 task 內，current_starter() 應回傳 Subagent，不會被當成 Main。
    let subagent_id = Uuid::new_v4();
    let captured = Captured {
        starter: Starter::Subagent(subagent_id),
        depth: 0,
        cwd: std::env::current_dir().unwrap(),
        worktree: None,
        output: None,
        main_session: None,
    };

    captured.scope(async {
        assert_eq!(tasks::current_starter(), Starter::Subagent(subagent_id));
    }).await;

    // 離開 scope 後，外層仍是 Main（測試行程本身沒有設定 Subagent）。
    assert_eq!(tasks::current_starter(), Starter::Main);
}
