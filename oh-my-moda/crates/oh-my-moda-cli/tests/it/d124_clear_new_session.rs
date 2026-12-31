//! D-124：互動 `/clear`（別名 `/reset`、`/new`）開始新會話，舊會話保留可續接。
//!
//! 在 pty 上執行 `ommd`，模型為 127.0.0.1 的 stub；HOME 與會話目錄都在 tempdir。
#![cfg(unix)]


use crate::d124_support::*;
use crate::d124_support;

/// AC 1、3：清除後的請求不含舊對話；兩段對話在不同檔，舊檔內容不變。
fn clears_context(command: &str) {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    let first = pty.turn("first-msg");
    assert!(env.last_request().contains("first-msg"));
    let before = env.read(&format!("{OLD_ID}.messages.jsonl"));
    let record = env.read(&format!("{OLD_ID}.json"));

    pty.clear(command);
    let second = pty.turn("second-msg");
    let request = env.last_request();
    assert!(request.contains("second-msg"), "{request}");
    assert!(!request.contains("first-msg") && !request.contains(&first), "{command}: {request}");

    let new_id = env.other_session(&[OLD_ID]);
    assert_eq!(env.read(&format!("{OLD_ID}.messages.jsonl")), before);
    assert_eq!(env.read(&format!("{OLD_ID}.json")), record);
    let new = env.read(&format!("{new_id}.messages.jsonl"));
    assert!(new.contains("second-msg") && new.contains(&second) && !new.contains("first-msg"), "{new}");
}

#[test]
fn clear_starts_new_conversation() {
    clears_context("/clear");
}

/// AC 4：別名同效。
#[test]
fn reset_and_new_are_aliases() {
    clears_context("/reset");
    clears_context("/new");
}

/// AC 2：`--resume <舊 ID>` 的請求含完整舊內容。
#[test]
fn old_session_resumes_from_command_line() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    let first = pty.turn("first-msg");
    pty.clear("/clear");
    pty.turn("second-msg");
    pty.exit();

    let mut pty = env.start(&["--resume", OLD_ID]);
    pty.turn("third-msg");
    let request = env.last_request();
    assert!(request.contains("first-msg") && request.contains(&first), "{request}");
    assert!(!request.contains("second-msg"), "{request}");
}

/// AC 2、6：互動 `/resume` 切回舊會話後，請求、會話檔與工具子程序都用舊 ID。
#[test]
fn interactive_resume_switches_everything_back() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    let first = pty.turn("first-msg");
    pty.clear("/clear old-talk");
    pty.turn("second-msg");
    pty.resume("old-talk");
    pty.turn("run-env third-msg");

    let request = env.last_request();
    assert!(request.contains("first-msg") && request.contains(&first), "{request}");
    assert!(!request.contains("second-msg"), "{request}");
    let old = env.read(&format!("{OLD_ID}.messages.jsonl"));
    assert!(old.contains("first-msg") && old.contains("third-msg") && !old.contains("second-msg"), "{old}");
    assert_eq!(env.tool_ids(), [OLD_ID]);
    assert_eq!(env.hook_ids(), [OLD_ID]);

    // `/usage` 讀的也是切回的會話。
    let resumed = pty.usage_tokens();
    pty.clear("/clear");
    assert!(resumed > (0, 0));
    assert_eq!(pty.usage_tokens(), (0, 0));
}

/// AC 6：工具子程序的 `OMMD_SESSION_ID` 與 hook payload 的 `session_id` 是新 ID。
#[test]
fn tools_and_hooks_see_the_new_session_id() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.turn("run-env one");
    pty.clear("/clear");
    pty.turn("run-env two");
    let new_id = env.other_session(&[OLD_ID]);
    assert_eq!(env.tool_ids(), [OLD_ID, new_id.as_str()]);
    assert_eq!(env.hook_ids(), [OLD_ID, new_id.as_str()]);
}

/// C：`/clear` 後的新會話紀錄含代理。
#[test]
fn clear_new_session_carries_agent() {
    let env = Env::new();
    let agents = r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#;
    let mut pty = env.start(&["--session-id", OLD_ID, "--agents", agents, "--agent", "reviewer"]);
    pty.turn("hello");
    pty.clear("/clear");
    let new_id = env.other_session(&[OLD_ID]);
    let record = env.read(&format!("{new_id}.json"));
    let record_value: serde_json::Value = serde_json::from_str(&record).expect("session record must be valid JSON");
    assert_eq!(
        record_value["agent"].as_str(),
        Some("reviewer"),
        "new session after /clear should carry agent: {record_value:?}"
    );
    assert_eq!(
        record_value["agent_model"].as_str(),
        Some("claude-opus-5"),
        "new session after /clear should carry agent_model: {record_value:?}"
    );
}
