//! D-314（REQ-203）：plan 模式的互動 session。Write 不詢問、直接拒絕；非唯讀 Bash 詢問使用者。
#![cfg(target_os = "linux")]

use crate::d184_support::*;
use serde_json::{json, Value};

const DONE: &str = "main-done";

fn say(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

fn write_to(sb: &Sandbox) -> Value {
    tool("write", json!({"path": sb.path("proj/a.txt").to_str().unwrap(), "content": "x"}))
}

/// Write 不出現詢問，模型收到拒絕原因；對照組 default 模式會詢問。
#[test]
fn d314_write_is_refused_without_a_prompt() {
    let sb = Sandbox::new();
    let (tui, stub) = sb.turn(&["--permission-mode", "plan"], vec![write_to(&sb), say(DONE)]);
    tui.wait_for(DONE);
    assert!(!tui.raw().contains("Permission required for"), "不應詢問：{}", tui.raw());
    assert!(!sb.path("proj/a.txt").exists(), "檔案不得建立");
    let result = tool_result(&stub.request(2));
    assert!(result.contains("\"is_error\":true") && result.contains("Cannot write to "), "{result}");

    let sb = Sandbox::new();
    let (tui, _stub) = sb.turn(&["--permission-mode", "default"], vec![write_to(&sb), say(DONE)]);
    assert!(tui.prompt().0.iter().any(|l| l.contains("a.txt")), "對照組應詢問 a.txt");
}

/// 非唯讀 Bash：回答前不執行；`y` 執行，Ctrl+D 拒絕。`--permission-prompts auto` 也要詢問。
#[test]
fn d314_non_readonly_bash_asks_the_user() {
    let auto: &[&str] = &["--permission-mode", "plan", "--permission-prompts", "auto"];
    for (args, key, runs) in [(&auto[..2], "y\r", true), (&auto[..2], "\x04", false), (auto, "\x04", false)] {
        let sb = Sandbox::new();
        let call = tool("bash", json!({"command": "touch ran"}));
        let (mut tui, stub) = sb.turn(args, vec![call, say(DONE)]);
        let prompt = tui.prompt();
        assert!(prompt.unfolded().contains("touch ran"), "{args:?}：{:?}", prompt.0);
        assert!(!sb.path("proj/ran").exists(), "{args:?}：回答前不得執行");
        tui.send(key);
        tui.wait_for(DONE);
        assert_eq!(sb.path("proj/ran").exists(), runs, "{args:?} {key:?}");
        let result = tool_result(&stub.request(2));
        assert_eq!(result.contains("\"is_error\":true"), !runs, "{args:?} {key:?}：{result}");
    }
}
