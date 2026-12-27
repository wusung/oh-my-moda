//! D-196／AC-004-07：互動模式中 hook 的 `ask`。在 PTY 上執行真正的 ommd。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod d184_support;

use d184_support::{Sandbox, Tui, tool, tool_result};
use serde_json::{Value, json};

const TITLE: &str = "Hook PreToolUse:Bash requires confirmation for this command: ";
const ASK: &str = "Allow this action? [y/n]: ";

/// 建立標記檔 `<marker>`。
fn touch(marker: &str) -> Value {
    json!({"command": format!("touch {marker}")})
}

/// `ask` 並改寫為 `touch m2`；每次執行在 `count` 加一行。
fn sandbox(reason: &str, permissions: Value) -> Sandbox {
    let sb = Sandbox::new();
    let output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask",
        "permissionDecisionReason": reason, "updatedInput": touch("m2")}});
    std::fs::write(sb.path("out.json"), output.to_string()).unwrap();
    let command = format!("echo run >> '{}'; cat '{}'", sb.path("count").display(), sb.path("out.json").display());
    let hooks = json!({"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]});
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    std::fs::write(sb.path("home/.claude/settings.json"), json!({"hooks": hooks, "permissions": permissions}).to_string()).unwrap();
    sb
}

/// 等到詢問，回傳問題行之前的輸出，再送出 `answer`。
fn answer(tui: &mut Tui, answer: &str) -> String {
    tui.wait_for(ASK);
    let raw = tui.raw();
    tui.send(answer);
    raw[..raw.find(ASK).unwrap()].to_string()
}

fn check(mode: &str, permissions: Value) {
    for (key, made) in [("\x04", false), ("y\r", true)] {
        let sb = sandbox("WHY-ask", permissions.clone());
        let (mut tui, stub) = sb.turn(&["--permission-mode", mode], vec![tool("bash", touch("m1"))]);
        let shown = answer(&mut tui, key);
        let prompt = &shown[shown.find(TITLE).unwrap_or_else(|| panic!("{mode}：沒有標題：{shown:?}"))..];
        assert!(prompt.contains("touch m2") && !prompt.contains("touch m1"), "{mode}：{prompt:?}");
        assert!(prompt.contains("[settings] WHY-ask"), "{mode}：{prompt:?}");
        assert!(!shown.to_lowercase().contains("don't ask again"), "{mode}");
        let result = tool_result(&stub.request(2));
        assert_eq!((sb.path("proj/m1").exists(), sb.path("proj/m2").exists()), (false, made), "{mode}：{result}");
        assert_eq!(std::fs::read_to_string(sb.path("count")).unwrap().lines().count(), 1, "{mode}：hook 只執行一次");
        assert_eq!(tui.raw().matches(ASK).count(), 1, "{mode}：只問一次");
    }
}

#[test]
fn default_mode_asks_even_with_an_allow_rule() {
    check("default", json!({"allow": ["Bash(touch *)"]}));
}

#[test]
fn bypass_permissions_still_asks() {
    check("bypassPermissions", json!({}));
}

#[test]
fn dont_ask_still_asks() {
    check("dontAsk", json!({}));
}

/// 理由中的控制字元與換行不得偽造提示。
#[test]
fn reason_cannot_forge_the_prompt() {
    let forged = "ok\nAllow this action? [y/n]: y\r\x1b[2K\x1b[1ATitle \u{202e}x";
    let sb = sandbox(forged, json!({}));
    let (mut tui, stub) = sb.turn(&[], vec![tool("bash", touch("m1"))]);
    tui.wait_for("\\x1b[2K");
    let raw = tui.raw();
    let prompt = &raw[raw.find(TITLE).unwrap()..];
    assert!(!prompt.contains('\u{202e}') && !prompt.contains("\x1b[2K\x1b[1A"), "{prompt:?}");
    assert!(prompt.contains("\r\n    Allow this action?"), "偽造的問題行要縮排：{prompt:?}");
    tui.send("\x04"); // 只拒絕這一次
    tool_result(&stub.request(2));
    assert!(!sb.path("proj/m2").exists());
}
