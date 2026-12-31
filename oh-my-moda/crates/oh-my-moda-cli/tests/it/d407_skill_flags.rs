//! D-407：技能 frontmatter 的布林值。隔離 HOME、127.0.0.1 假伺服器、假金鑰。

use crate::d217_support::Sandbox;
use crate::d330_support::{text, tool, Stub};
use serde_json::{json, Value};
use std::process::Stdio;

const BODY: &str = "D407-SKILL-BODY";

/// 先呼叫 Skill 工具，收到結果後結束。
fn call_skill(body: &Value) -> (u16, Value) {
    if body["messages"].to_string().contains("tool_result") {
        text("done")
    } else {
        tool("Skill", json!({"skill": "d407"}))
    }
}

fn pong(_: &Value) -> (u16, Value) {
    text("PONG")
}

/// 以 `-p prompt` 執行，回傳送給模型的全部訊息。`flag` 是 frontmatter 的一行。
fn requests(answer: fn(&Value) -> (u16, Value), flag: &str, prompt: &str) -> String {
    let (sb, stub) = (Sandbox::new(), Stub::start(answer));
    let dir = sb.path("home/.claude/skills/d407");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), format!("---\nname: d407\ndescription: d\n{flag}\n---\n{BODY}\n")).unwrap();
    let mut cmd = sb.command(stub.port, &["--dangerously-skip-permissions", "-p", prompt]);
    cmd.stdin(Stdio::null()).output().unwrap();
    stub.posts().iter().map(|request| request["messages"].to_string()).collect()
}

#[test]
fn d407_yes_blocks_the_model() {
    let blocked = requests(call_skill, "disable-model-invocation: yes", "go");
    assert!(blocked.contains("tool_result") && !blocked.contains(BODY), "{blocked}");
    let allowed = requests(call_skill, "disable-model-invocation: no", "go");
    assert!(allowed.contains(BODY), "{allowed}");
}

#[test]
fn d407_an_empty_user_invocable_blocks_the_user() {
    let blocked = requests(pong, "user-invocable:", "/d407");
    assert!(!blocked.contains(BODY), "{blocked}");
    let allowed = requests(pong, "when_to_use: w", "/d407");
    assert!(allowed.contains(BODY), "{allowed}");
}
