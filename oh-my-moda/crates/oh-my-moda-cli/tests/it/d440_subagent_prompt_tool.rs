//! D-440：`-p` 帶 `--permission-prompt-tool` 時，子代理的工具呼叫由同一個核准工具裁決。
#![cfg(target_os = "linux")]

use crate::sa314_support::{call, Env, Run};
use serde_json::{json, Value};
use std::path::Path;

const MCP_STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
const PERM_STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/perm_mcp_server.py");
const APPROVE: &str = "mcp__perm__approve";

/// `srv` 有 `send`（要本人核准）與 `plain`；`perm` 是核准工具，回覆 `behavior`。
fn setup(permissions: Value, behavior: &str) -> (Env, String) {
    let env = Env::new().setting("permissions", permissions);
    let srv = json!({"STUB_LOG": env.at("mcp.log"), "STUB_PAGES": r#"[["send","plain"]]"#,
        "STUB_INTERACTION": r#"{"send":true}"#});
    let perm = json!({"PERM_LOG": env.at("perm.log"), "PERM_BEHAVIOR": behavior});
    let servers = json!({"srv": {"command": "python3", "args": ["-I", MCP_STUB], "env": srv},
        "perm": {"command": "python3", "args": ["-I", PERM_STUB], "env": perm}});
    let path = env.at("mcp.json");
    std::fs::write(&path, json!({"mcpServers": servers}).to_string()).unwrap();
    let path = path.to_str().unwrap().to_string();
    (env, path)
}

fn lines(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn server_calls(env: &Env) -> Vec<String> {
    let all = lines(&env.at("mcp.log")).into_iter().filter(|m| m["method"] == "tools/call");
    all.map(|m| m["params"]["name"].as_str().unwrap().to_string()).collect()
}

/// 核准工具收到的、關於 `tool` 的詢問次數。
fn asked(env: &Env, tool: &str) -> usize {
    lines(&env.at("perm.log")).iter().filter(|m| m["tool_name"] == tool).count()
}

fn delegate(prompt: &str) -> (String, Value) {
    call("Agent", json!({"description": "d", "prompt": prompt, "subagent_type": "general-purpose"}))
}

/// 主對話委派 `depth` 層，最內層的子代理呼叫 `inner` 一次。
fn run(env: &Env, config: &str, depth: usize, inner: (String, Value)) -> Run {
    let args = ["--mcp-config", config, "--permission-prompt-tool", APPROVE, "--allowed-tools", "Agent"];
    env.print_by_conversation(&args, move |first, turn, _| {
        let level = (1..=depth).find(|n| first.contains(&format!("level-{n}"))).unwrap_or(0);
        let next = if level < depth { delegate(&format!("level-{}", level + 1)) } else { inner.clone() };
        (turn == 0).then_some(next)
    })
}

/// 各請求提供的工具名稱，以及它是否屬於子代理。
fn request_tools(run: &Run) -> Vec<(bool, Vec<String>)> {
    let names = |r: &Value| r["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    let child = |r: &Value| r["messages"][0]["content"].to_string().contains("level-");
    run.requests.iter().map(|r| (child(r), names(r))).collect()
}

#[test]
fn d440_the_prompt_tool_decides_for_a_subagent() {
    for (behavior, expected) in [("allow", vec!["plain"]), ("deny", vec![])] {
        let (env, config) = setup(json!({"mode": "default"}), behavior);
        let run = run(&env, &config, 1, call("mcp__srv__plain", json!({})));
        assert_eq!(server_calls(&env), expected, "{behavior} {}", run.stderr);
        assert_eq!(asked(&env, "mcp__srv__plain"), 1, "{behavior} {}", run.stderr);
    }
}

/// 要本人核准的工具：核准工具回 allow 仍拒絕。
#[test]
fn d440_a_marked_tool_is_still_refused() {
    let (env, config) = setup(json!({"mode": "default"}), "allow");
    let run = run(&env, &config, 1, call("mcp__srv__send", json!({})));
    assert_eq!(server_calls(&env), Vec::<String>::new(), "{}", run.stderr);
    assert_eq!(asked(&env, "mcp__srv__send"), 1, "{}", run.stderr);
}

#[test]
fn d440_deny_rules_come_before_the_prompt_tool() {
    let (env, config) = setup(json!({"mode": "default", "deny": ["mcp__srv__plain"]}), "allow");
    let run = run(&env, &config, 1, call("mcp__srv__plain", json!({})));
    assert_eq!(server_calls(&env), Vec::<String>::new(), "{}", run.stderr);
    assert_eq!(asked(&env, "mcp__srv__plain"), 0, "{}", run.stderr);
}

/// 主對話與子代理都拿不到核准工具，直接呼叫也到不了它；不帶旗標時兩者都有。
#[test]
fn d440_the_prompt_tool_is_offered_to_no_conversation() {
    for flag in [true, false] {
        let (env, config) = setup(json!({"mode": "default"}), "allow");
        let mut args = vec!["--mcp-config", config.as_str(), "--allowed-tools", "Agent"];
        if flag {
            args.extend(["--permission-prompt-tool", APPROVE]);
        }
        let run = env.print_by_conversation(&args, |first, turn, _| {
            let next = if first.contains("level-1") { call(APPROVE, json!({"tool_name": "x"})) } else { delegate("level-1") };
            (turn == 0).then_some(next)
        });
        let offered = request_tools(&run);
        assert!(offered.iter().any(|(child, _)| *child) && offered.iter().any(|(child, _)| !*child), "{}", run.stderr);
        for (child, tools) in offered {
            assert!(tools.iter().any(|t| t == "mcp__srv__plain"), "{flag} {child} {tools:?}");
            assert_eq!(tools.iter().any(|t| t == APPROVE), !flag, "{flag} {child} {tools:?}");
        }
        if flag {
            assert_eq!(asked(&env, "x"), 0, "{}", run.stderr);
        }
    }
}

/// 子代理收到的工具結果（是否錯誤、內容）。
fn subagent_results(run: &Run) -> Vec<(bool, String)> {
    let children = run.requests.iter().filter(|r| r["messages"][0]["content"].to_string().contains("level-"));
    let messages = children.last().and_then(|r| r["messages"].as_array()).cloned().unwrap_or_default();
    let blocks = messages.iter().filter_map(|m| m["content"].as_array()).flatten();
    let results = blocks.filter(|b| b["type"] == "tool_result");
    results.map(|b| (b["is_error"] == true, b["content"].to_string())).collect()
}

/// 核准工具收到詢問後結束程序：不執行，子代理收到錯誤，主對話照常結束（`run` 斷言結束碼 0）。
#[test]
fn d440_a_prompt_tool_that_exits_refuses_the_call() {
    for (behavior, expected) in [("allow", vec!["plain"]), ("exit", vec![])] {
        let (env, config) = setup(json!({"mode": "default"}), behavior);
        let run = run(&env, &config, 1, call("mcp__srv__plain", json!({})));
        assert_eq!(server_calls(&env), expected, "{behavior} {}", run.stderr);
        let results = subagent_results(&run);
        assert_eq!(results.len(), 1, "{behavior} {results:?}");
        assert_eq!(results[0].0, behavior == "exit", "{behavior} {results:?}");
        if behavior == "exit" {
            assert!(results[0].1.contains("permission prompt tool mcp__perm__approve failed"), "{results:?}");
        }
    }
}

/// 巢狀一層：孫代理的呼叫也交給核准工具。
#[test]
fn d440_a_nested_subagent_asks_the_prompt_tool() {
    let (env, config) = setup(json!({"mode": "default"}), "allow");
    let touched = env.at("nested.txt");
    let command = format!("touch {}", touched.to_str().unwrap());
    let run = run(&env, &config, 2, call("bash", json!({"command": command})));
    assert_eq!(asked(&env, "Bash"), 1, "{}", run.stderr);
    assert!(touched.exists(), "{}", run.stderr);
}
