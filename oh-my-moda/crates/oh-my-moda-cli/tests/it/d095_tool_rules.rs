//! D-095：subagent、`sendmessage` 與 worktree 工具的 deny、ask、allow 規則與 `--disallowed-tools` 都生效。
//!
//! 逐一檢查全部內建工具的測試在 `d095_every_tool.rs`。
#![cfg(unix)]

mod d114_support;
mod d235_support;

use d235_support::*;
use serde_json::json;

const SUBAGENT_TOOLS: [&str; 4] = ["create_subagent", "list_subagents", "get_subagent", "terminate_subagent"];
const MODES: [&str; 2] = ["default", "bypassPermissions"];
const USER: &str = "home/.ommd/settings.json";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const ID: &str = "00000000-0000-4000-8000-000000000095";

/// 呼叫 `tool` 的回合；最後一次呼叫就是 `tool`。
fn calls(tool: &str) -> Vec<Call> {
    match tool {
        "create_subagent" => vec![("create_subagent", json!({"agent_type": "general-purpose"}))],
        "list_subagents" => vec![("list_subagents", json!({}))],
        "get_subagent" => vec![("get_subagent", json!({"subagent_id": ID}))],
        "terminate_subagent" => vec![("terminate_subagent", json!({"subagent_id": ID}))],
        "sendmessage" => vec![("sendmessage", json!({"to": "nobody", "message": "hi"}))],
        "Agent" => vec![("Agent", json!({"description": "d", "prompt": "p"}))],
        "EnterWorktreeTool" => vec![enter("n1")],
        "ExitWorktreeTool" => vec![enter("n1"), keep()],
        other => panic!("{other}"),
    }
}

/// （規則的寫法, 工具名稱）
const RULES: [(&str, &str); 10] = [
    ("create_subagent", "create_subagent"),
    ("list_subagents", "list_subagents"),
    ("get_subagent", "get_subagent"),
    ("terminate_subagent", "terminate_subagent"),
    ("sendmessage", "sendmessage"),
    ("Agent", "Agent"),
    ("EnterWorktree", "EnterWorktreeTool"),
    ("EnterWorktreeTool", "EnterWorktreeTool"),
    ("ExitWorktree", "ExitWorktreeTool"),
    ("ExitWorktreeTool", "ExitWorktreeTool"),
];

/// 使用者設定；`sendmessage` 不在預設集合內（REQ-016 AC-016-02：`default` 與未指定相同），需明確指名。
fn repos(tool: &str, permissions: serde_json::Value) -> Repos {
    let r = Repos::new();
    let mut settings = json!({"permissions": permissions});
    if tool == "sendmessage" {
        // 另加一個工具：只剩一個工具時，移除後模型請求沒有可執行的工具，無法取得結果。
        settings["tools"] = json!(["read", "sendmessage"]);
    }
    r.write(USER, &settings.to_string());
    r
}

#[track_caller]
fn run(r: &Repos, mode: &str, args: &[&str], tool: &str) -> Out {
    let calls = calls(tool);
    let expected = calls.len();
    let out = r.session_in(mode, "proj", args, calls);
    assert_eq!(out.results.len(), expected, "{tool}：{}", out.stderr);
    out
}

/// 沒有「未知工具」或「不生效」的警告。
#[track_caller]
fn assert_no_warning(out: &Out, case: &str) {
    for text in ["未知工具", "not in effect", "ignoring"] {
        assert!(!out.stderr.contains(text), "{case}：{}", out.stderr);
    }
}

/// 被權限擋下，或執行前就移除；不是執行後才失敗。
fn is_blocked(text: &str) -> bool {
    ["No such tool available", "denied by settings", "matched ask rule", "needs approval"].iter().any(|t| text.contains(t))
}

#[track_caller]
fn assert_blocked(r: &Repos, out: &Out, tool: &str, case: &str) {
    let text = out.err(out.results.len() - 1);
    assert!(is_blocked(text), "{case}：{text}");
    assert_eq!(r.exists(N1), tool == "ExitWorktreeTool", "{case}");
    assert_eq!(r.has_branch("worktree-n1"), tool == "ExitWorktreeTool", "{case}");
}

#[test]
fn l2_bare_deny_blocks_and_hides_the_tool() {
    for (rule, tool) in RULES {
        for mode in MODES {
            for flag in [false, true] {
                let case = format!("{rule} {mode} flag={flag}");
                let r = repos(tool, if flag { json!({}) } else { json!({"deny": [rule]}) });
                let args = ["--disallowed-tools", rule];
                let out = run(&r, mode, if flag { &args } else { &[] }, tool);
                assert_blocked(&r, &out, tool, &case);
                assert_no_warning(&out, &case);
                assert!(!out.offered.iter().any(|t| t == tool), "{case}：{:?}", out.offered);
            }
        }
    }
}

/// `-p` 沒有人能回答，命中 ask 就拒絕；工具仍提供給模型。
#[test]
fn l2_bare_ask_needs_approval() {
    for (rule, tool) in RULES {
        for mode in MODES {
            let case = format!("{rule} {mode}");
            let r = repos(tool, json!({"ask": [rule]}));
            let out = run(&r, mode, &[], tool);
            assert_blocked(&r, &out, tool, &case);
            assert_no_warning(&out, &case);
            assert!(out.offered.iter().any(|t| t == tool), "{case}：{:?}", out.offered);
        }
    }
}

/// 對照：沒有規則、只有 allow 規則時都會執行，也沒有警告。
#[test]
fn l2_tools_run_without_a_restriction() {
    for (rule, tool) in RULES {
        for mode in MODES {
            for allow in [false, true] {
                let case = format!("{rule} {mode} allow={allow}");
                let r = repos(tool, if allow { json!({"allow": [rule]}) } else { json!({}) });
                let out = run(&r, mode, &[], tool);
                let (_, text) = out.results.last().unwrap();
                assert!(!is_blocked(text), "{case}：{text}");
                if !["get_subagent", "terminate_subagent", "sendmessage"].contains(&tool) {
                    out.ok(out.results.len() - 1);
                }
                assert_no_warning(&out, &case);
            }
        }
    }
}

/// 裸名 deny `Agent`（舊名 `Task`）涵蓋四個 subagent 工具；帶內容的規則與 ask 不擴大。
#[test]
fn l2_only_bare_deny_of_agent_covers_subagent_tools() {
    for tool in SUBAGENT_TOOLS {
        for rule in ["Agent", "Task"] {
            let r = repos(tool, json!({"deny": [rule]}));
            let out = run(&r, "bypassPermissions", &[], tool);
            assert_blocked(&r, &out, tool, &format!("{rule} {tool}"));
            assert!(!out.offered.iter().any(|t| t == tool || t == "Agent"), "{:?}", out.offered);
        }
        for permissions in [json!({"deny": ["Agent(explore)"]}), json!({"ask": ["Agent"]})] {
            let r = repos(tool, permissions.clone());
            let out = run(&r, "bypassPermissions", &[], tool);
            assert!(!is_blocked(&out.results[0].1), "{permissions} {tool}：{:?}", out.results);
        }
    }
}

/// 每一層設定與命令列的規則都生效，合併後 deny 優先於 ask，ask 優先於 allow。
#[test]
fn l6_every_layer_applies_and_deny_wins() {
    const LAYERS: [&str; 4] = ["managed.json", USER, "proj/.claude/settings.json", "proj/.claude/settings.local.json"];
    let rule = |list: &str| json!({"permissions": {list: ["EnterWorktree"]}}).to_string();
    for layer in LAYERS {
        for (list, reason) in [("deny", "No such tool available"), ("ask", "ask rule")] {
            let r = Repos::new();
            r.write(layer, &rule(list));
            let out = run(&r, "bypassPermissions", &["--allowed-tools", "EnterWorktreeTool"], "EnterWorktreeTool");
            assert_blocked(&r, &out, "EnterWorktreeTool", &format!("{layer} {list}"));
            assert!(out.err(0).contains(reason), "{layer} {list}：{}", out.err(0));
        }
    }
    let r = Repos::new();
    r.write(USER, &rule("ask"));
    let out = run(&r, "bypassPermissions", &["--disallowed-tools", "EnterWorktreeTool"], "EnterWorktreeTool");
    assert!(out.err(0).contains("No such tool available"), "{}", out.err(0));
}
