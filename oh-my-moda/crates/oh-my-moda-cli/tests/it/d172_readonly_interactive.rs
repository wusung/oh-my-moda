//! D-172：互動模式（PTY）唯讀的 Bash 命令不詢問（AC-304-11、AC-304-20）。
#![cfg(target_os = "linux")]
#![allow(dead_code)]

use crate::d184_support::*;
use serde_json::json;
use crate::d184_support;

fn bash(command: &str) -> serde_json::Value {
    tool("bash", json!({ "command": command }))
}

/// 沒有詢問：第二個請求在沒有任何輸入時就送出，而且帶著執行結果。
fn runs_without_asking(sb: &Sandbox, command: &str, expected: &str) {
    let (tui, stub) = sb.turn(&[], vec![bash(command)]);
    let result = tool_result(&stub.request(2));
    assert!(result.contains(expected), "{command}: {result}");
    assert!(!tui.raw().contains("Permission required for"), "{command}: {}", tui.raw());
}

fn asks(sb: &Sandbox, command: &str) -> String {
    let (mut tui, stub) = sb.turn(&[], vec![bash(command)]);
    assert!(tui.prompt().0[0].contains(command.split(' ').next().unwrap()));
    tui.send("\x04"); // 只拒絕這一次
    tool_result(&stub.request(2))
}

#[test]
fn ac_304_11_read_only_commands_do_not_ask() {
    for command in ["ls | wc -l", "ls"] {
        runs_without_asking(&Sandbox::new(), command, r#"\"status\":0"#);
    }
    let sb = Sandbox::new();
    asks(&sb, "touch z");
    assert!(!sb.path("proj/z").exists());
}

#[test]
fn ac_304_20_wildcards_ask_when_a_file_is_denied() {
    let sandbox = || {
        let sb = Sandbox::new();
        std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
        std::fs::write(sb.path("home/.claude/settings.json"), r#"{"permissions": {"deny": ["Read(./secret.txt)"]}}"#).unwrap();
        std::fs::write(sb.path("proj/secret.txt"), "TOPSECRET\n").unwrap();
        sb
    };
    let result = asks(&sandbox(), "cat *.txt");
    assert!(!result.contains("TOPSECRET"), "{result}");
    runs_without_asking(&sandbox(), "ls", "secret.txt");
}
