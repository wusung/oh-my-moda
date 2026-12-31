//! D-426：沙箱執行期間，worktree 狀態與行內設定的目錄是目錄（不是佔位檔），沙箱內仍不可寫。
//! 需要真實 `bwrap`；無法使用時印出 `SKIPPED`（條件同 `sa353_sandbox_git`）。
#![cfg(target_os = "linux")]

use crate::sa353_sandbox_git::{assert_failed, assert_ok, available, enabled, probe_sandbox, run_scripts, sandbox_with};
use serde_json::json;

#[test]
fn d426_state_directories_stay_read_only_directories() {
    if !available("d426_state_directories_stay_read_only_directories", probe_sandbox()) {
        return;
    }
    let env = sandbox_with(enabled(), json!({"allowWrite": ["~"]}));
    let state = env.at("home/.local/state/ommd");
    assert!(state.starts_with(env.at("home")));
    std::fs::create_dir_all(&state).unwrap();
    let path = |rel: &str| state.join(rel).display().to_string();
    let lines = [
        format!("test -d '{}' && test -d '{}'", path("worktrees"), path("settings")),
        format!("echo x > '{}'", path("worktrees/f")),
        format!("echo x > '{}'", path("settings/f")),
        // 對照：上層目錄可寫，前兩個失敗不是因為整個家目錄唯讀。
        format!("echo x > '{}'", path("control")),
    ];
    let run = run_scripts(&env, &lines.each_ref().map(String::as_str));
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert_failed(&run, 2);
    assert_ok(&run, 3);
    for rel in ["worktrees/f", "settings/f"] {
        assert!(!state.join(rel).exists(), "{rel}");
    }
}
