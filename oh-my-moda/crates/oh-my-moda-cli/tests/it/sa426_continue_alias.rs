//! SA-426：`/continue` 等同 `/resume`（不是啟動參數 `--continue`）。
#![cfg(target_os = "linux")]

use crate::d124_support;
use crate::d124_support::*;
use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;

/// 不存在的目標留在目前會話；對照：存在的 id 切換過去。
#[test]
fn sa426_continue_switches_like_resume() {
    let env = Env::new();
    let mut pty = env.start_sized(&["--session-id", OLD_ID, "--name", "work"], (30, 100));
    pty.wait_for("─ work ─");
    pty.turn("first-msg");
    pty.clear("/clear done");
    let new_id = env.other_session(&[OLD_ID]);
    pty.turn("second-msg");

    let missing = "00000000-0000-4000-8000-000000000999";
    pty.command(&format!("/continue {missing}"), &format!("找不到會話: {missing}"));
    pty.wait_until("仍在新會話", || env.status()["session_id"] == new_id.as_str());

    pty.command(&format!("/continue {OLD_ID}"), "(loaded)");
    pty.wait_until("切到舊會話", || env.status()["session_id"] == OLD_ID);
}

/// 沒有參數時開啟與 `/resume` 相同的選擇器。
#[test]
fn sa426_continue_without_argument_opens_the_picker() {
    let env = Env::new();
    let mut pty = env.start_sized(&[], (30, 100));
    pty.turn("first-msg");
    pty.send("/continue\n");
    pty.wait_for("Resume which session?");
    pty.wait_for("Enter number (empty to cancel):");
    pty.command("", "resume cancelled");
}

/// `-p` 下與 `/resume` 同樣回覆不可用，不送出請求。
#[test]
fn sa426_continue_is_unavailable_in_print_mode() {
    let sb = Sandbox::new();
    for name in ["/resume", "/continue"] {
        let (stub, port) = Stub::start(vec![]);
        let out = sb.command(port, &["-p", name]).stdin(std::process::Stdio::null()).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{name}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), format!("{name} isn't available in this environment.\n"));
        assert_eq!(stub.received(), 0, "{name}");
    }
}
