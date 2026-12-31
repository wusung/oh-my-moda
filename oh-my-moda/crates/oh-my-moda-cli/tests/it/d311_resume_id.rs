//! D-311：互動 `/resume <會話 id>` 先以 id 解析，再以名稱比對（REQ-010 FR-010-12）。
//! scope：只改 `session_switch.rs` 的 `Switch::resume`。
//! 不做：重播歷史畫面（FR-010-15、21）、`--resume` 啟動參數、`/teleport`、短 ID、id 前綴比對。
#![cfg(unix)]

use crate::d124_support::*;
use crate::d124_support;
use serde_json::Value;

/// AC-1：`/resume <舊 id>` 切換成功；狀態列 session_id 變成舊 id；下一則請求含舊會話訊息、不含目前會話訊息；新訊息寫進舊會話檔。
#[test]
fn resume_by_id_switches_session() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.turn("first-msg");
    pty.clear("/clear done"); // OLD_ID 改名 done；新會話當前
    let new_id = env.other_session(&[OLD_ID]);
    pty.turn("second-msg");

    pty.command(&format!("/resume {OLD_ID}"), "(loaded)");
    pty.wait_until("狀態列的會話", || env.status()["session_id"] == OLD_ID);
    pty.turn("third-msg");
    let request = env.last_request();
    assert!(request.contains("first-msg") && !request.contains("second-msg"), "{request}");
    assert!(env.read(&format!("{OLD_ID}.messages.jsonl")).contains("third-msg"));
}

/// AC-2：同一個 id 用大寫輸入，結果相同。
#[test]
fn resume_by_id_uppercase_same_result() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.turn("first-msg");
    pty.clear("/clear done");
    let new_id = env.other_session(&[OLD_ID]);
    pty.turn("second-msg");

    let upper = OLD_ID.to_uppercase();
    pty.command(&format!("/resume {upper}"), "(loaded)");
    pty.wait_until("狀態列的會話", || env.status()["session_id"] == OLD_ID);
    pty.turn("third-msg");
    let request = env.last_request();
    assert!(request.contains("first-msg") && !request.contains("second-msg"), "{request}");
}

/// AC-3：格式正確但不存在的 UUID → `找不到會話: <該 UUID>`，仍在原會話，沒有建立該 id 的會話檔。
#[test]
fn resume_nonexistent_uuid_keeps_current_session() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.turn("first-msg");

    let nonexistent = "00000000-0000-4000-8000-000000000999";
    let out = pty.command(&format!("/resume {nonexistent}"), &format!("找不到會話: {nonexistent}"));
    assert!(!out.contains("Unknown command"), "{out}");
    pty.wait_until("狀態列的會話", || env.status()["session_id"] == OLD_ID);
    assert_eq!(env.read(&format!("{nonexistent}.json")), "");
}

/// AC-4：會話名稱是一個不存在的 UUID 字串時，`/resume <該字串>` 以名稱切換成功。
/// 該字串可被解析為 UUID 但對應的 session id 不存在，應落回名稱比對。
#[test]
fn resume_name_is_uuid_string_switches_by_name() {
    let env = Env::new();
    let name_as_uuid = "00000000-0000-4000-8000-000000000002";
    let mut pty = env.start_sized(&["--session-id", OLD_ID], (30, 100));
    pty.turn("first-msg");
    // OLD_ID 改名為這個 UUID 字串；新會話沒有名稱，成為目前會話
    pty.clear(&format!("/clear {name_as_uuid}"));
    let new_id = env.other_session(&[OLD_ID]);
    pty.turn("second-msg");

    pty.command(&format!("/resume {name_as_uuid}"), "(loaded)");
    pty.wait_until("狀態列的會話", || env.status()["session_id"] == OLD_ID);
    pty.turn("third-msg");
    let request = env.last_request();
    assert!(request.contains("first-msg") && !request.contains("second-msg"), "{request}");
}

/// AC-5：兩個會話同名 → 訊息列出兩個 id，不切換；接著用其中一個 id 可以切換過去。
#[test]
fn resume_duplicate_name_lists_ids_and_does_not_switch() {
    let env = Env::new();
    let id2 = "d1240000-0000-4000-8000-000000000002";
    let mut pty1 = env.start_sized(&["--session-id", OLD_ID, "--name", "same"], (30, 100));
    pty1.wait_for("─ same ─");
    pty1.turn("first-msg");
    let mut pty2 = env.start_sized(&["--session-id", id2, "--name", "same"], (30, 100));
    pty2.wait_for("─ same ─");
    pty2.turn("second-msg");

    let out = pty2.command("/resume same", "多個會話名為");
    assert!(out.contains(OLD_ID), "{out}");
    assert!(out.contains(id2), "{out}");
    pty2.wait_until("狀態列的會話", || env.status()["session_id"] == id2);

    pty2.command(&format!("/resume {OLD_ID}"), "(loaded)");
    pty2.wait_until("狀態列的會話", || env.status()["session_id"] == OLD_ID);
}

/// AC-6：以 id 切換一次，會話記錄的 runs 只加 1（與以名稱切換相同）。
#[test]
fn resume_by_id_increments_runs_once() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.turn("first-msg");
    pty.clear("/clear done");
    let new_id = env.other_session(&[OLD_ID]);
    pty.turn("second-msg");

    let before: Value = serde_json::from_str(&env.read(&format!("{OLD_ID}.json"))).unwrap();
    let before_runs = before["runs"].as_u64().unwrap();

    pty.command(&format!("/resume {OLD_ID}"), "(loaded)");

    let after: Value = serde_json::from_str(&env.read(&format!("{OLD_ID}.json"))).unwrap();
    let after_runs = after["runs"].as_u64().unwrap();
    assert_eq!(after_runs, before_runs + 1);
}
