//! SA-138（REQ-129 FR-129-07～10）：stream-json 在長時間 hook 期間送 `tool_progress` 心跳。
//!
//! 間隔用 `OMMD_TOOL_HEARTBEAT_MS` 縮短。hook 心跳的 `tool_use_id` 以 `hook-` 開頭。
#![cfg(unix)]

use crate::sa359_support::{ommd, Opts, Out};
use serde_json::{json, Value};
use std::collections::BTreeSet;

const BYPASS: &str = "bypassPermissions";

/// 記下事件名稱（證明 hook 有執行），再睡 `seconds` 秒。
fn hook(event: &str, seconds: &str) -> Value {
    json!({"type": "command", "command": format!("echo {event} >> \"$HOME/ran\"; sleep {seconds}; : CANARY-CMD; echo CANARY-OUT >&2")})
}

fn settings(entries: &[(&str, Vec<Value>)]) -> Value {
    let map: serde_json::Map<String, Value> =
        entries.iter().map(|(event, hooks)| (event.to_string(), json!([{"hooks": hooks}]))).collect();
    json!({"hooks": map})
}

fn tool(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn bash(id: &str, command: &str) -> Value {
    tool(id, "bash", json!({"command": command}))
}

fn run(format: &str, mode: &str, interval: &str, settings: Value, steps: Vec<Value>) -> Out {
    let mut args = vec!["-p", "go", "--permission-mode", mode, "--output-format", format];
    if format == "stream-json" {
        args.push("--verbose");
    }
    let envs = vec![("OMMD_TOOL_HEARTBEAT_MS".to_string(), interval.to_string())];
    let out = ommd(&args, Opts { user_settings: Some(settings), steps, envs, ..Default::default() });
    assert!(out.ok, "{}", out.all());
    out
}

fn ran(out: &Out) -> BTreeSet<String> {
    std::fs::read_to_string(out._dir.path().join("home/ran")).unwrap_or_default().lines().map(str::to_string).collect()
}

fn events(out: &Out) -> Vec<Value> {
    out.stdout.lines().filter_map(|line| serde_json::from_str(line).ok()).collect()
}

fn hook_beats(out: &Out) -> Vec<Value> {
    events(out).into_iter().filter(|e| e["tool_use_id"].as_str().is_some_and(|id| id.starts_with("hook-"))).collect()
}

fn names(beats: &[Value]) -> BTreeSet<String> {
    beats.iter().filter_map(|e| e["tool_name"].as_str().map(str::to_string)).collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// 主對話會等結果的事件送；SessionStart、SubagentStart、SubagentStop 與子代理內的事件不送。
#[test]
fn sends_only_for_main_conversation_events() {
    crate::isolated::isolated!();
    let all = ["PreToolUse", "PostToolUse", "PostToolUseFailure", "Stop", "UserPromptSubmit", "SessionStart", "SubagentStart", "SubagentStop"];
    let entries: Vec<(&str, Vec<Value>)> = all.iter().map(|event| (*event, vec![hook(event, "0.7")])).collect();
    let steps = vec![
        bash("main_ok", "echo CANARY-IN"),
        bash("main_fail", "false"),
        tool("agent_1", "Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose", "run_in_background": false})),
        bash("inner_1", "true"),
        json!({"type": "text", "text": "sub done"}),
    ];
    let out = run("stream-json", BYPASS, "250", settings(&entries), steps);

    assert_eq!(ran(&out), set(&all), "每個事件的 hook 都要有執行：{}", out.all());
    let beats = hook_beats(&out);
    assert_eq!(names(&beats), set(&["PreToolUse", "PostToolUse", "PostToolUseFailure", "Stop", "UserPromptSubmit"]), "{}", out.stdout);
    for beat in &beats {
        let (name, parent) = (beat["tool_name"].as_str().unwrap(), beat["parent_tool_use_id"].as_str().unwrap());
        assert_ne!(parent, "inner_1", "子代理內的 hook 不送：{beat}");
        assert!(beat["tool_use_id"].as_str().unwrap().starts_with(&format!("hook-{name}-{parent}-heartbeat-")), "{beat}");
        assert_eq!((&beat["type"], &beat["heartbeat"]), (&json!("tool_progress"), &json!(true)), "{beat}");
        assert!(beat["session_id"].is_string() && beat["uuid"].is_string() && beat["elapsed_time_seconds"].is_number());
        assert!(!beat.to_string().contains("CANARY"), "心跳不得含命令、輸入、輸出：{beat}");
    }
    let parents = |event: &str| -> BTreeSet<String> {
        beats.iter().filter(|b| b["tool_name"] == event).filter_map(|b| b["parent_tool_use_id"].as_str().map(str::to_string)).collect()
    };
    assert_eq!(parents("PostToolUseFailure"), set(&["main_fail"]));
    assert!(parents("PreToolUse").contains("main_ok"));
    let all_events = events(&out);
    assert_eq!(all_events.first().map(|e| &e["subtype"]), Some(&json!("init")), "{}", out.stdout);
    assert_eq!(all_events.last().map(|e| &e["type"]), Some(&json!("result")), "{}", out.stdout);
}

/// CC 不送 `PermissionRequest`；對照：同一次執行的 `PreToolUse` 有送。
#[test]
fn permission_request_sends_nothing() {
    crate::isolated::isolated!();
    let entries = [("PreToolUse", vec![hook("PreToolUse", "0.7")]), ("PermissionRequest", vec![hook("PermissionRequest", "0.7")])];
    let out = run("stream-json", "default", "250", settings(&entries), vec![bash("t1", "touch \"$HOME/x\"")]);
    assert_eq!(ran(&out), set(&["PreToolUse", "PermissionRequest"]), "{}", out.all());
    assert_eq!(names(&hook_beats(&out)), set(&["PreToolUse"]), "{}", out.stdout);
}

/// `async: true` 的 hook 不送；對照：只拿掉 `async`。
#[test]
fn async_hook_sends_nothing() {
    crate::isolated::isolated!();
    for background in [true, false] {
        let mut entry = hook("PreToolUse", "0.7");
        entry["async"] = json!(background);
        let out = run("stream-json", BYPASS, "250", settings(&[("PreToolUse", vec![entry])]), vec![bash("t1", "true")]);
        assert_eq!(ran(&out), set(&["PreToolUse"]), "{}", out.all());
        assert_eq!(hook_beats(&out).is_empty(), background, "async={background}：{}", out.stdout);
    }
}

/// 同一次觸發的兩個 hook 共用一個計時器：各 1.3 秒、間隔 2 秒，恰一則；間隔大於總時間則沒有。
#[test]
fn hooks_of_one_event_share_a_timer() {
    crate::isolated::isolated!();
    for (interval, expected) in [("2000", 1), ("60000", 0)] {
        let hooks = vec![hook("first", "1.3"), hook("second", "1.3")];
        let out = run("stream-json", BYPASS, interval, settings(&[("Stop", hooks)]), vec![]);
        assert_eq!(ran(&out), set(&["first", "second"]), "{}", out.all());
        assert_eq!(hook_beats(&out).len(), expected, "{}", out.stdout);
    }
}

/// `text` 與 `json` 沒有心跳。對照為上面各個 stream-json 案例。
#[test]
fn text_and_json_output_have_no_heartbeat() {
    crate::isolated::isolated!();
    for format in ["text", "json"] {
        let entries = [("PreToolUse", vec![hook("PreToolUse", "0.7")]), ("Stop", vec![hook("Stop", "0.7")])];
        let out = run(format, BYPASS, "250", settings(&entries), vec![bash("t1", "true")]);
        assert_eq!(ran(&out), set(&["PreToolUse", "Stop"]), "{}", out.all());
        assert!(!out.stdout.contains("tool_progress"), "{format}：{}", out.stdout);
    }
}
