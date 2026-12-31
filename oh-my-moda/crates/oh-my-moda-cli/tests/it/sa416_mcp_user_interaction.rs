//! SA-416／REQ-402：標明 `anthropic/requiresUserInteraction` 的 MCP 工具每次都要人核准。
//! 「沒有執行」一律查假伺服器收到的 `tools/call`；每一項都有同設定下未標記工具照常執行的對照。
#![cfg(target_os = "linux")]

use crate::d184_support::{tool, Sandbox, Tui, ASK};
use crate::sa314_support::{call, Env, Run};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant};

const MCP_STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
const PERM_STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/perm_mcp_server.py");
/// 帶標記。
const MARKED: &str = "mcp__srv__send";
/// 同一伺服器、沒有標記：對照。
const PLAIN: &str = "mcp__srv__plain";

/// 有 `send`、`plain` 兩個工具的伺服器；`mark` 是 `send` 的標記值。
fn server(log: &Path, mark: Value) -> Value {
    let env = json!({"STUB_LOG": log, "STUB_PAGES": r#"[["send","plain"]]"#,
        "STUB_INTERACTION": json!({"send": mark}).to_string()});
    json!({"command": "python3", "args": ["-I", MCP_STUB], "env": env})
}

/// 伺服器收到的 `tools/call` 工具名稱。
fn called(log: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let all = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
    all.filter(|m| m["method"] == "tools/call").map(|m| m["params"]["name"].as_str().unwrap().to_string()).collect()
}

fn env(permissions: Value) -> Env {
    Env::new().setting("permissions", permissions)
}

fn allowed(mode: &str) -> Value {
    json!({"mode": mode, "allow": [MARKED, PLAIN]})
}

/// 寫出 MCP 設定，回傳 `--mcp-config` 的參數值。
fn config(env: &Env, mark: Value) -> String {
    let perm = json!({"command": "python3", "args": ["-I", PERM_STUB],
        "env": {"PERM_LOG": env.at("perm.log"), "PERM_BEHAVIOR": "allow"}});
    let deny = json!({"command": "python3", "args": ["-I", PERM_STUB], "env": {"PERM_LOG": env.at("deny.log")}});
    let servers = json!({"srv": server(&env.at("mcp.log"), mark), "perm": perm, "no": deny});
    let path = env.at("mcp.json");
    std::fs::write(&path, json!({"mcpServers": servers}).to_string()).unwrap();
    path.to_str().unwrap().to_string()
}

/// 依序呼叫標記與未標記的工具。
fn both(env: &Env, mark: Value, args: &[&str]) -> Run {
    let config = config(env, mark);
    let args = [&["--mcp-config", config.as_str()], args].concat();
    env.print(&args, vec![call(MARKED, json!({"text": "a"})), call(PLAIN, json!({"text": "b"}))])
}

/// 標記的呼叫失敗且沒有送到伺服器；對照的呼叫有。
fn assert_only_plain(env: &Env, run: &Run, label: &str) {
    let (text, is_error) = run.result(0);
    assert!(is_error, "{label}：{text}");
    assert_eq!(called(&env.at("mcp.log")), ["plain"], "{label}：{text}\n{}", run.stderr);
}

/// AC-402-01：allow 規則與各權限模式都不能略過；`auto` 的分類器一律允許也一樣。
#[test]
fn allow_rules_and_modes_do_not_skip_the_person() {
    for mode in ["default", "acceptEdits", "bypassPermissions", "dontAsk", "auto"] {
        let env = env(allowed(mode));
        let run = both(&env, json!(true), &[]);
        assert_only_plain(&env, &run, mode);
    }
}

/// `auto` 模式沒有 allow 規則：分類器允許一般工具，但不能代替標記工具的核准者。
#[test]
fn auto_classifier_cannot_approve() {
    let env = env(json!({"mode": "auto"}));
    let run = both(&env, json!(true), &[]);
    assert_only_plain(&env, &run, "auto");
}

/// AC-402-02：只有布林 `true` 算標記。
#[test]
fn only_boolean_true_counts() {
    for mark in [json!("true"), json!(1), json!(false)] {
        let env = env(allowed("default"));
        both(&env, mark.clone(), &[]);
        assert_eq!(called(&env.at("mcp.log")), ["send", "plain"], "{mark}");
    }
}

fn hook(event: &str, output: Value) -> Value {
    let command = format!("echo '{}'", json!({"hookSpecificOutput": output}));
    json!({event: [{"matcher": "mcp__srv__.*", "hooks": [{"type": "command", "command": command}]}]})
}

/// AC-402-03：`PreToolUse` 與 `PermissionRequest` hook 的允許都不能略過。
#[test]
fn hook_allow_does_not_skip_the_person() {
    let pre = json!({"hookEventName": "PreToolUse", "permissionDecision": "allow"});
    let request = json!({"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}});
    for (event, output) in [("PreToolUse", pre), ("PermissionRequest", request)] {
        let env = env(json!({"mode": "default"})).setting("hooks", hook(event, output));
        let run = both(&env, json!(true), &[]);
        assert_only_plain(&env, &run, event);
    }
}

#[test]
fn permission_prompts_auto_does_not_approve() {
    let env = env(json!({"mode": "default"}));
    let run = both(&env, json!(true), &["--permission-prompts", "auto"]);
    assert_only_plain(&env, &run, "--permission-prompts auto");
}

/// AC-402-04：prompt tool 回 allow 轉為拒絕；回 deny 照常。ask 規則也一樣。
#[test]
fn prompt_tool_allow_becomes_a_refusal() {
    for permissions in [json!({"mode": "default"}), json!({"mode": "default", "ask": [MARKED, PLAIN]})] {
        let env = env(permissions);
        let run = both(&env, json!(true), &["--permission-prompt-tool", "mcp__perm__approve"]);
        assert_only_plain(&env, &run, "prompt tool allow");
        assert!(run.result(0).0.contains("requires user interaction"), "{}", run.result(0).0);
    }
    let env = env(json!({"mode": "default"}));
    let run = both(&env, json!(true), &["--permission-prompt-tool", "mcp__no__approve"]);
    assert!(run.result(0).0.contains("PERM-TOOL-DENY"), "{}", run.result(0).0);
    assert_eq!(called(&env.at("mcp.log")), Vec::<String>::new());
}

/// FR-402-09：子代理，以及代理定義內嵌的伺服器。
#[test]
fn subagents_need_the_person_too() {
    for inline in [false, true] {
        let env = env(allowed("default"));
        let config = config(&env, json!(true));
        let entry = server(&env.at("mcp.log"), json!(true));
        let agents = json!({"zt": {"description": "d", "prompt": "p", "mcpServers": [{"srv": entry}]}}).to_string();
        let (agent, args) = if inline {
            ("zt", vec!["--agents", agents.as_str()])
        } else {
            ("general-purpose", vec!["--mcp-config", config.as_str()])
        };
        let delegate = call("Agent", json!({"description": "d", "prompt": "p", "subagent_type": agent}));
        let calls = [delegate, call(MARKED, json!({})), call(PLAIN, json!({}))];
        env.print_with(&args, move |turn, _| calls.get(turn).cloned());
        assert_eq!(called(&env.at("mcp.log")), ["plain"], "inline={inline}");
    }
}

/// d184 的沙盒換成兩個工具的伺服器，並寫入使用者設定。
fn terminal(settings: Value) -> Sandbox {
    let sb = Sandbox::new();
    let servers = json!({"srv": server(&sb.path("mcp.log"), json!(true))});
    std::fs::write(sb.path("mcp.json"), json!({"mcpServers": servers}).to_string()).unwrap();
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), settings.to_string()).unwrap();
    sb
}

fn step(id: &str, name: &str, text: &str) -> Value {
    let mut call = tool(name, json!({"text": text}));
    call["id"] = json!(id);
    call
}

fn wait_prompts(tui: &Tui, count: usize) {
    let start = Instant::now();
    while tui.raw().matches(ASK).count() < count {
        assert!(start.elapsed() < Duration::from_secs(30), "等不到第 {count} 個詢問：{:?}", tui.raw());
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// AC-402-05：bypass 加 allow 規則仍詢問，沒有「不再詢問」；每次呼叫再問一次。
#[test]
fn terminal_asks_every_time_without_a_remember_option() {
    let sb = terminal(json!({"permissions": allowed("bypassPermissions")}));
    let replies = vec![step("t1", MARKED, "a"), step("t2", MARKED, "b"), step("t3", PLAIN, "c")];
    let (mut tui, stub) = sb.turn(&[], replies);
    for n in 1..=2 {
        wait_prompts(&tui, n);
        assert_eq!(sb.mcp_calls().len(), n - 1, "核准前不可執行");
        tui.send("y\r");
    }
    stub.request(4);
    assert_eq!(sb.mcp_calls().len(), 3);
    assert_eq!(tui.raw().matches(ASK).count(), 2, "{:?}", tui.raw());
    assert!(!tui.raw().to_lowercase().contains("don't ask"), "{:?}", tui.raw());
}

/// `dontAsk` 下 `PreToolUse` 回 `ask`：標記工具直接拒絕，一般工具照舊詢問。
#[test]
fn dont_ask_with_a_hook_ask_refuses() {
    let ask = json!({"hookEventName": "PreToolUse", "permissionDecision": "ask"});
    let sb = terminal(json!({"permissions": {"mode": "dontAsk"}, "hooks": hook("PreToolUse", ask)}));
    let (mut tui, stub) = sb.turn(&[], vec![step("t1", MARKED, "a"), step("t2", PLAIN, "b")]);
    wait_prompts(&tui, 1);
    assert!(tui.raw().contains(PLAIN) && !tui.raw().contains(&format!("MCP tool: {MARKED}")), "{:?}", tui.raw());
    tui.send("y\r");
    stub.request(3);
    assert_eq!(sb.mcp_calls(), [json!({"text": "b"})]);
}
