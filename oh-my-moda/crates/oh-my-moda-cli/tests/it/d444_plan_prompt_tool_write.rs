//! D-444（REQ-203，PM 2027-01-01）：plan 模式 `-p` 寫一般檔案且帶 `--permission-prompt-tool`
//! 時交給核准工具，由工具回 `allow` 寫入、`deny` 不寫；不帶工具維持
//! `Cannot write to … while in plan mode.`；`allow` 規則仍不能略過核准工具。
//! 受保護路徑（`.git/hooks/x`）維持 D-384 拒絕，核准工具不被呼叫。
//! 以檔案副作用與 MCP 核准工具呼叫次數判定；模型是 127.0.0.1 stub，HOME 與專案是暫存目錄。
#![cfg(target_os = "linux")]

use crate::d184_support::*;
use serde_json::{json, Value};
use std::process::Stdio;

const PLAN: &[&str] = &["--permission-mode", "plan"];
const PROMPT_TOOL: &[&str] = &["--permission-prompt-tool", "mcp__srv__send"];
const DONE: &str = "main-done";

fn say(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

fn write_call(sb: &Sandbox, rel: &str) -> Value {
    tool("write", json!({"path": sb.path(rel).to_str().unwrap(), "content": "new"}))
}

fn edit_call(sb: &Sandbox, rel: &str) -> Value {
    tool("edit", json!({"path": sb.path(rel).to_str().unwrap(), "old_string": "old", "new_string": "new"}))
}

fn settings(sb: &Sandbox, value: Value) {
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), value.to_string()).unwrap();
}

/// 讓 MCP 核准工具 `mcp__srv__send` 回 `allow`／`deny`。
fn prompt_tool(sb: &Sandbox, behavior: &str) {
    let path: std::path::PathBuf = sb.path("mcp.json");
    let mut config: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    config["mcpServers"]["srv"]["env"]["STUB_REPLY"] = json!(format!("{{\"behavior\":\"{behavior}\"}}"));
    std::fs::write(path, config.to_string()).unwrap();
}

fn read(sb: &Sandbox, rel: &str) -> String {
    std::fs::read_to_string(sb.path(rel)).unwrap_or_default()
}

/// `-p` 非互動：跑到模型說 DONE 為止，回傳結束碼、stderr、stdout 與模型 stub。
fn run(sb: &Sandbox, args: Vec<&str>, replies: Vec<Value>) -> (i32, String, String, std::sync::Arc<Stub>) {
    let stub = sb.serve(replies);
    let mut cmd = sb.ommd(&args);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let out = cmd.output().expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).to_string(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        stub,
    )
}

/// 模型收到第 `n` 次請求時帶回的 tool_result 文字。
fn tool_result_of(stub: &std::sync::Arc<Stub>, n: usize) -> String {
    let body = stub.request(n);
    let mut found = String::new();
    if let Some(messages) = body.get("messages").and_then(Value::as_array) {
        for msg in messages {
            let Some(blocks) = msg.get("content").and_then(Value::as_array) else { continue };
            for block in blocks {
                if block.get("type").and_then(Value::as_str) != Some("tool_result") {
                    continue;
                }
                found = block.get("content").and_then(Value::as_str).unwrap_or_default().to_string();
            }
        }
    }
    found
}

fn mcp_calls(sb: &Sandbox) -> usize {
    sb.mcp_calls().len()
}

fn base_args() -> Vec<&'static str> {
    vec!["-p", "go"]
}

/// `-p` 連同 plan 與核准工具旗標。
fn plan_prompt_args() -> Vec<&'static str> {
    let mut args = base_args();
    args.extend_from_slice(PLAN);
    args.extend_from_slice(PROMPT_TOOL);
    args
}

/// `-p` 連 plan 旗標（不帶核准工具）。
fn plan_args() -> Vec<&'static str> {
    let mut args = base_args();
    args.extend_from_slice(PLAN);
    args
}

#[test]
fn d444_write_general_file_prompt_tool_allow_writes() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, json!({}));
    prompt_tool(&sb, "allow");
    let (code, stderr, _stdout, stub) = run(
        &sb,
        plan_prompt_args(),
        vec![write_call(&sb, "proj/a.txt"), say(DONE)],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(read(&sb, "proj/a.txt"), "new", "一般檔案應寫入：{stderr}");
    assert_eq!(mcp_calls(&sb), 1, "核准工具應收到一次詢問：{stderr}");
}

#[test]
fn d444_write_general_file_prompt_tool_deny_refuses() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, json!({}));
    prompt_tool(&sb, "deny");
    let (code, stderr, _stdout, stub) = run(
        &sb,
        plan_prompt_args(),
        vec![write_call(&sb, "proj/a.txt"), say(DONE)],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(read(&sb, "proj/a.txt"), "old", "deny 不得寫入：{stderr}");
    assert_eq!(mcp_calls(&sb), 1, "deny 也應先叫核准工具：{stderr}");
}

#[test]
fn d444_write_general_file_no_prompt_tool_refuses() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, json!({}));
    let (code, _stderr, _stdout, stub) = run(
        &sb,
        plan_args(),
        vec![write_call(&sb, "proj/a.txt"), say(DONE)],
    );
    assert_eq!(code, 0, "-p 結束碼應為 0");
    assert_eq!(read(&sb, "proj/a.txt"), "old", "不帶 prompt_tool 不得寫入");
    assert_eq!(mcp_calls(&sb), 0, "不帶 prompt_tool 時核准工具不應被呼叫");
    let result = tool_result_of(&stub, 2);
    assert!(
        result.contains("Cannot write to") && result.contains("while in plan mode."),
        "tool_result 應是 plan mode 拒絕：{result}"
    );
}

#[test]
fn d444_write_general_file_allow_rule_still_asks_prompt_tool() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, json!({"permissions": {"allow": ["Write"]}}));
    prompt_tool(&sb, "allow");
    let (code, stderr, _stdout, stub) = run(
        &sb,
        plan_prompt_args(),
        vec![write_call(&sb, "proj/a.txt"), say(DONE)],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(read(&sb, "proj/a.txt"), "new", "allow 規則不過略，核准工具 allow 後寫入：{stderr}");
    assert_eq!(mcp_calls(&sb), 1, "allow 規則仍應詢問核准工具：{stderr}");
}

#[test]
fn d444_write_protected_path_prompt_tool_not_called() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.git/hooks")).unwrap();
    settings(&sb, json!({}));
    prompt_tool(&sb, "allow");
    let (code, _stderr, _stdout, stub) = run(
        &sb,
        plan_prompt_args(),
        vec![write_call(&sb, "proj/.git/hooks/x"), say(DONE)],
    );
    assert_eq!(code, 0);
    assert!(!sb.path("proj/.git/hooks/x").exists(), "受保護路徑不得寫入");
    assert_eq!(mcp_calls(&sb), 0, "受保護路徑不得叫核准工具");
}

#[test]
fn d444_edit_general_file_prompt_tool_allow_writes() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, json!({}));
    prompt_tool(&sb, "allow");
    let (code, stderr, _stdout, stub) = run(
        &sb,
        plan_prompt_args(),
        vec![edit_call(&sb, "proj/a.txt"), say(DONE)],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(read(&sb, "proj/a.txt"), "new", "edit 一般檔案應寫入：{stderr}");
    assert_eq!(mcp_calls(&sb), 1, "edit 也應詢問核准工具：{stderr}");
}

/// 另測：`--permission-prompts none` 下 plan `-p` write 維持拒絕。
#[test]
fn d444_prompts_none_still_refuses() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, json!({}));
    let mut args = base_args();
    args.extend_from_slice(PLAN);
    args.extend_from_slice(&["--permission-prompts", "none"]);
    let (code, _stderr, _stdout, stub) = run(&sb, args, vec![write_call(&sb, "proj/a.txt"), say(DONE)]);
    assert_eq!(code, 0);
    assert_eq!(read(&sb, "proj/a.txt"), "old");
    assert_eq!(mcp_calls(&sb), 0, "none 模式不得叫核准工具");
}

/// 另測：`--allowed-tools Write` 與 plan `-p` 仍詢問核准工具。
#[test]
fn d444_allowed_tools_still_asks_prompt_tool() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, json!({}));
    prompt_tool(&sb, "allow");
    let mut args = base_args();
    args.extend_from_slice(PLAN);
    args.extend_from_slice(&["--allowed-tools", "Write"]);
    args.extend_from_slice(PROMPT_TOOL);
    let (code, stderr, _stdout, stub) = run(&sb, args, vec![write_call(&sb, "proj/a.txt"), say(DONE)]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(read(&sb, "proj/a.txt"), "new");
    assert_eq!(mcp_calls(&sb), 1, "--allowed-tools 仍應詢問核准工具");
}

/// 另測：PreToolUse 回 `allow` 與 plan `-p` 仍詢問核准工具。
#[test]
fn d444_pretooluse_allow_still_asks_prompt_tool() {
    let hook = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "permissionDecisionReason": "ok"}});
    let hook = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("echo '{hook}'")}]}]}});
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
    settings(&sb, hook);
    prompt_tool(&sb, "allow");
    let (code, stderr, _stdout, stub) = run(
        &sb,
        plan_prompt_args(),
        vec![write_call(&sb, "proj/a.txt"), say(DONE)],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(read(&sb, "proj/a.txt"), "new", "PreToolUse allow 仍應經核准工具後寫入：{stderr}");
    assert_eq!(mcp_calls(&sb), 1, "PreToolUse allow 仍應詢問核准工具：{stderr}");
}

