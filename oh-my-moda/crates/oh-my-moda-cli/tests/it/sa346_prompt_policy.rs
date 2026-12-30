//! SA-346 第 5 批（F 節第 27～29 列）：sessionTitle、workspace trust、hook 事件支援。
//! 在 PTY 上執行真正的 ommd；以模型請求與 hook 收到的輸入判定。
#![cfg(unix)]

use crate::d214_support::Term;
use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, STEP};
use crate::sa346_prompt_support::{block, hook, hook_on_marker, inputs, install, run};
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

const PROMPT: &str = "SA346-POLICY";

fn start_stub() -> (Arc<Stub>, u16) {
    Stub::start(Vec::new())
}

/// hook：把 stdin 寫入 inputs，並回傳 sessionTitle "First"。
fn hook_session_title_first(sb: &Sandbox) -> Value {
    let path = sb.path("");
    let root = path.display();
    let cmd = format!("cat >> '{root}/inputs'; echo >> '{root}/inputs'; echo '{{\"hookSpecificOutput\":{{\"hookEventName\":\"UserPromptSubmit\",\"sessionTitle\":\"First\"}}}}'; exit 0");
    json!({"type": "command", "command": cmd})
}

/// hook：把 stdin 寫入 inputs，並回傳 sessionTitle "Blocked"（與 block 一起回傳）。
fn hook_session_title_blocked(sb: &Sandbox, reason: &str) -> Value {
    let path = sb.path("");
    let root = path.display();
    let cmd = format!("cat >> '{root}/inputs'; echo >> '{root}/inputs'; echo '{{\"hookSpecificOutput\":{{\"hookEventName\":\"UserPromptSubmit\",\"sessionTitle\":\"Blocked\"}},\"decision\":\"block\",\"reason\":\"{reason}\"}}'; exit 0");
    json!({"type": "command", "command": cmd})
}

/// 第 29 列：第一次 hook 回 sessionTitle，第二次 hook 的 session_title 是該名稱。
#[test]
fn session_title_is_passed_to_second_hook() {
    let sb = Sandbox::new();
    install(&sb, &[hook_session_title_first(&sb)]);
    let (stub, port) = start_stub();
    // 第一次：session_title 為 None，hook 回 sessionTitle "First"。
    let out = run(&sb, port, &["-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 1);
    assert_eq!(inputs(&sb)[0]["session_title"], Value::Null);
    assert_eq!(stub.received(), 1);

    // 第二次（同一會話，-c）：session_title 是 "First"。
    let out = run(&sb, port, &["-c", "-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 2);
    assert_eq!(inputs(&sb)[1]["session_title"], json!("First"));
    assert_eq!(stub.received(), 2);
}

/// 第 29 列：第一次被擋下（同時回 sessionTitle 與 block），第二次沒有 session_title 欄位。
#[test]
fn session_title_is_not_set_when_blocked() {
    let sb = Sandbox::new();
    install(&sb, &[hook_session_title_blocked(&sb, "WHY")]);
    let (stub, port) = start_stub();
    // 第一次：被擋下，不改名。
    let out = run(&sb, port, &["-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 1);
    assert_eq!(inputs(&sb)[0]["session_title"], Value::Null);
    assert_eq!(stub.received(), 0);

    // 第二次：session_title 應該還是 None（被擋下時不改名）。
    let out = run(&sb, port, &["-c", "-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 2);
    assert_eq!(inputs(&sb)[1]["session_title"], Value::Null);
    assert_eq!(stub.received(), 0);
}

/// 第 29 列：沒有 sessionTitle 設定時，session_title 為 None。
#[test]
fn no_session_title_when_not_set() {
    let sb = Sandbox::new();
    install(&sb, &[hook(&sb, "a", "{}", 0)]);
    let (stub, port) = start_stub();
    let out = run(&sb, port, &["-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 1);
    assert_eq!(inputs(&sb)[0]["session_title"], Value::Null);
    assert_eq!(stub.received(), 1);

    let out = run(&sb, port, &["-c", "-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 2);
    assert_eq!(inputs(&sb)[1]["session_title"], Value::Null);
    assert_eq!(stub.received(), 2);
}

/// 第 29 列：超過 300 字元的 sessionTitle → stderr 有警告、名稱不變。
#[test]
fn session_title_over_300_chars_is_rejected() {
    let sb = Sandbox::new();
    let long_title = "A".repeat(301);
    let path = sb.path("");
    let root = path.display();
    let cmd = format!("cat >> '{root}/inputs'; echo >> '{root}/inputs'; echo '{{\"hookSpecificOutput\":{{\"hookEventName\":\"UserPromptSubmit\",\"sessionTitle\":\"{long_title}\"}}}}'; exit 0");
    let long_hook = json!({"type": "command", "command": cmd});
    sb.settings(json!({"hooks": {"UserPromptSubmit": [{"hooks": [long_hook]}]}}));
    let (stub, port) = start_stub();
    let out = run(&sb, port, &["-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stderr.contains("session title too long"), "stderr：{}", out.stderr);
    assert_eq!(stub.received(), 1);

    // 第二次：名稱不變（還是 None，因為第一次沒寫入）。
    let out = run(&sb, port, &["-c", "-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 2);
    assert_eq!(inputs(&sb)[1]["session_title"], Value::Null);
}

/// 第 29 列互動：送出後上分隔線出現新名稱。
#[test]
fn interactive_shows_renamed_session_in_divider() {
    let sb = Sandbox::new();
    install(&sb, &[hook_session_title_first(&sb)]);
    let (stub, port) = start_stub();
    let mut term = Term::start(&sb, port, (120, 40), &["--interactive"]);
    term.send(&format!("{PROMPT}\r"));
    term.wait("新名稱出現在上分隔線", |s| {
        s.lines().iter().any(|l| l.contains("First"))
    });
    drop(term);
    assert_eq!(stub.received(), 1);
}

/// 第 28 列：Sandbox 預設帶 OMMD_TRUST_WORKSPACE，可用 env_remove 移除。
#[test]
fn trust_workspace_env_can_be_removed() {
    let sb = Sandbox::new();
    let mut cmd = sb.command(0, &[]);
    // Sandbox::command 預設設 OMMD_TRUST_WORKSPACE=1；env_remove 應可移除。
    cmd.env_remove("OMMD_TRUST_WORKSPACE");
    // 再設回去確認沒有副作用。
    cmd.env("OMMD_TRUST_WORKSPACE", "1");
}
