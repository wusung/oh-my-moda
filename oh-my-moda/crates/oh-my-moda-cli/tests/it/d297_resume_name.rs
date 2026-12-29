//! D-297：互動模式 `/resume <名稱>` 分派（REQ-207 AC-207-16 #3）。
//! (a) 存在的名稱切換且上分隔線更新；(b) 不存在則說明並維持原會話；
//! (c) `/resume` 無參數維持選單；(d) 名稱精確比對（大小寫、前綴都不算）。
#![cfg(unix)]


use crate::d124_support::*;
use crate::d124_support;

/// (a) `/resume done` 切到名為 `done` 的會話，上分隔線結尾為 ` done ─`，之後的請求帶舊會話歷史。
#[test]
fn resume_by_name_switches_and_updates_separator() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.turn("first-msg");
    pty.clear("/clear done"); // OLD_ID 改名 done；新會話沒有名稱
    let new_id = env.other_session(&[OLD_ID]);
    pty.turn("second-msg");
    pty.wait_until("狀態列的會話", || env.status()["session_id"] == new_id.as_str());

    pty.command("/resume done", "(loaded)");
    pty.wait_for("─ done ─");
    pty.wait_until("狀態列切到 done", || env.status()["session_id"] == OLD_ID);
    pty.turn("third-msg");
    let request = env.last_request();
    assert!(request.contains("first-msg") && !request.contains("second-msg"), "{request}");
}

/// (b) 找不到 `nope`：說明、不回報未知命令、維持原會話（ID 與分隔線不變）。
#[test]
fn resume_unknown_name_explains_and_keeps_current_session() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.turn("first-msg");

    let out = pty.command("/resume nope", "找不到會話: nope");
    assert!(!out.contains("Unknown command"), "{out}");
    pty.wait_until("狀態列的會話", || env.status()["session_id"] == OLD_ID);
    pty.wait_for("─ work ─");
    pty.turn("second-msg");
    let request = env.last_request();
    assert!(request.contains("first-msg"), "{request}");
    assert!(env.read(&format!("{OLD_ID}.messages.jsonl")).contains("second-msg"));
}

/// (c) `/resume` 無參數仍開會話選單；取消後維持原會話。
#[test]
fn resume_without_argument_still_opens_the_picker() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.send("/resume\n");
    pty.wait_for("Enter number");
    let out = pty.command("", "resume cancelled");
    assert!(!out.contains("Unknown command"), "{out}");
    pty.wait_for("─ work ─");
}

/// (d) 名稱精確比對：大小寫不同或只有前綴相符都視為找不到，不切換。
#[test]
fn resume_name_match_is_exact() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.clear("/clear done"); // OLD_ID 改名 done，目前會話沒有名稱
    let current = env.other_session(&[OLD_ID]);

    let out = pty.command("/resume Done", "找不到會話: Done");
    assert!(!out.contains("Unknown command"), "{out}");
    pty.command("/resume do", "找不到會話: do");
    pty.wait_until("狀態列的會話", || env.status()["session_id"] == current.as_str());
    assert_eq!(name_of(&env, OLD_ID).as_deref(), Some("done"));
}

fn name_of(env: &Env, id: &str) -> Option<String> {
    let record: serde_json::Value = serde_json::from_str(&env.read(&format!("{id}.json"))).unwrap();
    record["name"].as_str().map(str::to_string)
}
