//! D-144：deny、ask 規則的工具名稱可用 `*`，比對完整名稱，`*` 涵蓋 MCP 工具；allow 只接受 `mcp__<server>__` 之後的 `*`。
#![cfg(unix)]

use crate::d235_support::{bash, enter, pwd, Repos};
use crate::d251_support::{Chat, QUESTION};
use crate::sa305_support::{run_with, stub, Run};
use serde_json::{json, Value};
use crate::sa305_support;
use crate::d235_support;
use crate::d251_support;

const USER: &str = "home/.ommd/settings.json";
const MODES: [&str; 2] = ["default", "bypassPermissions"];
const REMOVED: &str = "No such tool available";

/// 以 MCP server `t`（工具 `echo`）執行 `ommd -p`；模型不論有沒有提供工具都會呼叫。
fn run(mode: &str, permissions: Value, extra: &[&str], calls: &[(&str, Value)]) -> Run {
    let args = [&["--permission-mode", mode][..], extra].concat();
    let r = run_with(&[("t", stub(json!({})))], calls, &args, json!({"permissions": permissions}));
    assert!(r.ok && r.requests.len() == calls.len() + 1, "{}", r.stderr);
    r
}

fn echo() -> (&'static str, Value) {
    ("mcp__t__echo", json!({"text": "hi"}))
}

/// 第 `i` 次呼叫的結果。
fn result(r: &Run, i: usize) -> String {
    r.tool_result(i + 1).to_string()
}

#[test]
fn l5_deny_star_removes_every_tool() {
    let calls = [("bash", json!({"command": "echo ran-$((1+1))"})), ("list_subagents", json!({})), echo()];
    for mode in MODES {
        for (permissions, extra) in [(json!({"deny": ["*"]}), &[][..]), (json!({}), &["--disallowed-tools", "*"])] {
            let r = run(mode, permissions, extra, &calls);
            assert_eq!(r.tool_names(0), [""; 0], "{mode} {extra:?}");
            for i in 0..calls.len() {
                assert!(result(&r, i).contains(REMOVED), "{mode} {extra:?}：{}", result(&r, i));
            }
            assert!(r.received("t", "tools/call").is_empty());
            assert!(!r.stderr.contains("not in effect") && !r.stderr.contains("ignoring"), "{}", r.stderr);
        }
    }
}

/// 對照：沒有規則時全部提供且會執行。
#[test]
fn l5_without_rules_nothing_changes() {
    let r = run("bypassPermissions", json!({}), &[], &[("bash", json!({"command": "echo ran-$((1+1))"})), echo()]);
    for tool in ["bash", "Agent", "memory", "mcp__t__echo", "EnterWorktreeTool"] {
        assert!(r.tool_names(0).iter().any(|t| t == tool), "{tool}：{:?}", r.tool_names(0));
    }
    assert!(result(&r, 0).contains("ran-2"), "{}", result(&r, 0));
    assert_eq!(r.received("t", "tools/call").len(), 1);
}

/// 比對完整名稱；正式名稱或別名符合即可，不分大小寫。
#[test]
fn l5_deny_globs_compare_the_whole_name() {
    let all = run("default", json!({}), &[], &[]).tool_names(0);
    let cases: [(&str, &[&str]); 8] = [
        ("Ba*", &["bash"]),
        ("ba*", &["bash"]),
        ("*ash", &["bash"]),
        ("EnterWork*", &["EnterWorktreeTool"]),
        ("*Worktree", &["EnterWorktreeTool", "ExitWorktreeTool"]),
        ("*_subagent", &["create_subagent", "get_subagent", "terminate_subagent"]),
        ("*__echo", &["mcp__t__echo"]),
        ("as*", &[]),
    ];
    for (rule, removed) in cases {
        let r = run("bypassPermissions", json!({"deny": [rule]}), &[], &[("bash", json!({"command": "true"}))]);
        let expected: Vec<_> = all.iter().filter(|t| !removed.contains(&t.as_str())).cloned().collect();
        assert_eq!(expected.len() + removed.len(), all.len(), "{rule}：{all:?}");
        assert_eq!(r.tool_names(0), expected, "{rule}");
        assert_eq!(result(&r, 0).contains(REMOVED), removed.contains(&"bash"), "{rule}：{}", result(&r, 0));
    }
}

/// `-p` 沒有人能回答：命中 ask 就拒絕，但工具仍提供。
#[test]
fn l5_ask_globs_refuse_in_print_mode() {
    let calls = [("bash", json!({"command": "echo ran-$((1+1))"})), ("list_subagents", json!({})), echo()];
    for mode in MODES {
        let r = run(mode, json!({"ask": ["*"], "allow": ["Bash", "mcp__t__*"]}), &[], &calls);
        for i in 0..calls.len() {
            assert!(result(&r, i).contains("ask rule"), "{mode}：{}", result(&r, i));
        }
        assert!(r.tool_names(0).contains(&"bash".to_string()) && r.received("t", "tools/call").is_empty());
    }
    let r = run("bypassPermissions", json!({"ask": ["Ba*"]}), &[], &calls);
    assert!(result(&r, 0).contains("ask rule"), "{}", result(&r, 0));
    assert!(!result(&r, 1).contains("ask rule"), "{}", result(&r, 1));
    assert_eq!(r.received("t", "tools/call").len(), 1);
}

#[test]
fn l5_ask_star_prompts_in_a_terminal() {
    for mode in MODES {
        let r = Repos::new();
        r.write(USER, &json!({"permissions": {"ask": ["*"]}}).to_string());
        let mut chat = Chat::start_in(mode, &r, "proj", &[]);
        let created = || r.exists("proj/.claude/worktrees/worktree-n1");
        let (out, screen) = chat.turn_asked(vec![enter("n1")], |_| "n");
        out.err(0);
        assert!(screen.matches(QUESTION).count() == 1 && !created(), "{mode}：{screen}");
        let (out, screen) = chat.turn_asked(vec![pwd()], |_| "y");
        out.at(0, &r, "proj");
        assert_eq!(screen.matches(QUESTION).count(), 1, "{mode}：{screen}");
    }
}

/// allow 的 `*`、`B*` 略過並警告，設定檔與命令列相同；帶括號與 MCP 的寫法不變。
#[test]
fn l5_unanchored_allow_globs_are_ignored_with_a_warning() {
    for rule in ["*", "B*", "mcp__*", "Mcp__t__*"] {
        for flag in [false, true] {
            let r = Repos::new();
            if !flag {
                r.write(USER, &json!({"permissions": {"allow": [rule]}}).to_string());
            }
            let args = ["--allowed-tools", rule];
            let out = r.session_in("default", "proj", if flag { &args } else { &[] }, vec![bash("touch made")]);
            assert_eq!(out.results.len(), 1, "{}", out.stderr);
            out.err(0);
            assert!(!r.exists("proj/made"), "{rule} {flag}");
            let warned = out.stderr.lines().any(|l| l.contains(&format!("'{rule}'")) && l.contains("mcp__<server>__"));
            assert!(warned, "{rule} {flag}：{}", out.stderr);
        }
    }
    let r = Repos::new();
    r.write(USER, &json!({"permissions": {"allow": ["Bash(touch *)"]}}).to_string());
    let out = r.session_in("default", "proj", &[], vec![bash("touch made")]);
    out.ok(0);
    assert!(r.exists("proj/made") && !out.stderr.contains("touch *"), "{}", out.stderr);

    let anchored = [(json!({"allow": ["mcp__t__*"]}), ["--trust-workspace"].as_slice()), (json!({}), &["--allowed-tools", "mcp__t__*"])];
    for (permissions, args) in anchored {
        let r = run("default", permissions, args, &[echo()]);
        assert_eq!(r.received("t", "tools/call").len(), 1, "{args:?}：{}", r.stderr);
    }
}

/// 帶括號的規則，工具名稱不能用 `*`：略過並警告，不會變成比對所有工具。
#[test]
fn l5_globs_with_a_specifier_are_ignored_with_a_warning() {
    let r = run("bypassPermissions", json!({"deny": ["B*(echo *)"]}), &[], &[("bash", json!({"command": "echo ran-$((1+1))"}))]);
    assert!(result(&r, 0).contains("ran-2"), "{}", result(&r, 0));
    assert!(r.stderr.contains("B*(echo *)"), "{}", r.stderr);
}
