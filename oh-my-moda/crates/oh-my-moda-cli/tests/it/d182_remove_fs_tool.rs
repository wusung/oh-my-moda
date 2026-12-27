//! D-182：移除 `fs` 工具。以送往模型 stub 的請求與磁碟上的檔案為準（A1～A6）。
//!
//! 一律使用 127.0.0.1 stub、假 token、隔離的 HOME 與工作目錄；bypassPermissions 只在其中使用。
#![cfg(unix)]

use crate::d182_support::*;
use serde_json::{json, Value};
use crate::d182_support;

const SECRET: &str = "TOPSECRET-VALUE";
const FS_LIST: [&str; 3] = ["glob", "read", "write"];

fn bypass() -> Value {
    json!({"permissions": {"defaultMode": "bypassPermissions"}})
}

/// `fs` 的三種操作，目標是工作目錄內的 `secret.txt`。
fn fs_calls() -> Vec<Call> {
    vec![
        call("fs", json!({"operation": "write", "path": "secret.txt", "content": "CHANGED"})),
        call("fs", json!({"operation": "read", "path": "secret.txt"})),
        call("fs", json!({"operation": "list", "path": "."})),
    ]
}

fn env_with_secret() -> Env {
    let env = Env::new();
    env.put("secret.txt", SECRET);
    env
}

/// 三個 `fs` 呼叫都回工具不存在；檔案不變，內容與檔名都沒有送給模型。
fn assert_fs_is_gone(env: &Env, run: &Run, context: &str) {
    for i in 0..3 {
        let (text, is_error) = run.result(i);
        assert!(is_error && text.contains("No such tool available: fs"), "{context} #{i}: {text}");
    }
    assert_eq!(env.get("secret.txt").as_deref(), Some(SECRET), "{context}");
    let sent = json!(run.requests).to_string();
    assert!(!sent.contains(SECRET), "{context}：洩漏內容");
}

// ---- A1 ----

#[test]
fn a1_print_never_offers_fs() {
    let default = json!({"tools": ["default"]});
    let cases: [(&[&str], Value); 3] = [(&[], json!({})), (&["--tools", "default"], json!({})), (&[], default)];
    for (args, settings) in cases {
        let run = Env::new().print(args, settings, vec![]);
        let tools = run.tools(0);
        assert!(!tools.contains(&"fs".to_string()), "{args:?}: {tools:?}");
        for kept in ["bash", "edit", "glob", "grep", "read", "webfetch", "write"] {
            assert!(tools.contains(&kept.to_string()), "{args:?} 少了 {kept}: {tools:?}");
        }
        assert_eq!(run.fs_warnings(), 0, "沒有寫 fs 就不警告：{}", run.stderr);
    }
}

#[test]
fn a1_interactive_never_offers_fs() {
    let env = Env::new();
    let (requests, screen) = env.interactive(&[], json!({}), "hi");
    let tools = tool_names(&requests[0]);
    assert!(!tools.contains(&"fs".to_string()), "{tools:?}\n{screen}");
    assert!(FS_LIST.iter().all(|t| tools.contains(&t.to_string())), "{tools:?}");
}

#[test]
fn a1_subagents_never_get_fs() {
    let delegate = call("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose"}));
    let run = Env::new().print(&[], json!({}), vec![vec![delegate]]);
    assert!(run.requests.len() >= 3, "{}", run.stderr);
    for request in &run.requests {
        assert!(!tool_names(request).contains(&"fs".to_string()), "{:?}", tool_names(request));
    }
    let run = Env::new().command(&["forward-subagent", "--subagent-type", "default", "--prompt", "probe"], json!({}), vec![]);
    assert!(run.tools(0).contains(&"read".to_string()) && !run.tools(0).contains(&"fs".to_string()), "{:?}", run.tools(0));
}

/// 外掛子命令不送模型請求；確認寫了 `fs` 的設定不影響執行。
#[test]
fn a1_plugin_commands_accept_settings_that_name_fs() {
    // `--tools` 為變長引數（與 CC 相同），`--tools=fs` 只取一個值，不吞掉子命令（SA-017）。
    for args in [&["plugin", "list"][..], &["--tools=fs", "plugin", "list"]] {
        let run = Env::new().command(args, json!({"tools": ["fs"]}), vec![]);
        assert!(run.fs_warnings() <= 1 && !run.stderr.contains("unknown tool"), "{}", run.stderr);
    }
}

// ---- A2 ----

#[test]
fn a2_calling_fs_reports_a_missing_tool() {
    for args in [&[][..], &["--tools", "default"], &["--tools", "fs"], &["--output-format", "stream-json", "--verbose"]] {
        let env = env_with_secret();
        let run = env.print(args, bypass(), vec![fs_calls()]);
        assert_fs_is_gone(&env, &run, &format!("{args:?}"));
    }
}

// ---- A3 ----

/// 對照組以 `write`、`read` 證明 hook 與 deny 真的有作用，再確認 `fs` 繞不過去。
#[test]
fn a3_hooks_cannot_be_bypassed_through_fs() {
    let hook = |matcher: &str| json!({"matcher": matcher, "hooks": [{"type": "command", "command": "touch hook-ran; echo blocked >&2; exit 2"}]});
    let mut settings = bypass();
    settings["hooks"] = json!({"PreToolUse": [hook("Write|Edit"), hook("Read")]});
    for control in [call("write", json!({"path": "secret.txt", "content": "CHANGED"})), call("read", json!({"path": "secret.txt"}))] {
        let env = env_with_secret();
        let run = env.print(&[], settings.clone(), vec![vec![control]]);
        assert!(run.result(0).1 && env.get("hook-ran").is_some(), "{:?}", run.result(0));
        assert_eq!(env.get("secret.txt").as_deref(), Some(SECRET));
    }
    let env = env_with_secret();
    let run = env.print(&[], settings, vec![fs_calls()]);
    assert_fs_is_gone(&env, &run, "hook");
}

#[test]
fn a3_deny_rules_cannot_be_bypassed_through_fs() {
    for rules in [vec!["Write"], vec!["Edit"], vec!["Read"], vec!["Write", "Edit", "Read"]] {
        let mut settings = bypass();
        settings["permissions"]["deny"] = json!(rules);
        for args in [&[][..], &["--tools", "fs"]] {
            let env = env_with_secret();
            let run = env.print(args, settings.clone(), vec![fs_calls()]);
            assert_fs_is_gone(&env, &run, &format!("{rules:?} {args:?}"));
            for rule in &rules {
                assert!(!run.tools(0).contains(&rule.to_lowercase()), "{rules:?} {args:?}: {:?}", run.tools(0));
            }
        }
    }
}

// ---- A4 ----

/// `--tools` 目前只加不減（SA-017），這裡只要求三個工具都在、沒有 `fs`。
#[test]
fn a4_tools_flag_maps_fs_and_warns_once() {
    for list in ["fs", "FS", "fs,Read,fs", "bash fs"] {
        let run = Env::new().print(&["--tools", list], json!({"tools": ["bash"]}), vec![]);
        let tools = run.tools(0);
        assert!(FS_LIST.iter().all(|t| tools.contains(&t.to_string())), "{list}: {tools:?}");
        assert!(!tools.contains(&"fs".to_string()), "{list}: {tools:?}");
        assert!(!run.stderr.contains("unknown tool"), "{}", run.stderr);
        assert_eq!(run.fs_warnings(), 1, "{list}: {}", run.stderr);
    }
}

#[test]
fn a4_settings_tools_map_fs_and_warn_once() {
    for tools in [json!(["fs"]), json!("fs"), json!(["Fs", "read"])] {
        let run = Env::new().print(&[], json!({ "tools": tools }), vec![]);
        assert_eq!(run.tools(0), FS_LIST, "{tools}");
        assert_eq!(run.fs_warnings(), 1, "{tools}: {}", run.stderr);
        let line = run.stderr.lines().find(|l| l.contains("`fs`")).unwrap();
        assert!(["Read", "Write", "Glob"].iter().all(|t| line.contains(t)), "{line}");
    }
}

#[test]
fn a4_interactive_settings_warn_once() {
    let (requests, screen) = Env::new().interactive(&[], json!({"tools": ["fs"]}), "hi");
    let tools = tool_names(&requests[0]);
    assert!(FS_LIST.iter().all(|t| tools.contains(&t.to_string())) && !tools.contains(&"fs".to_string()), "{tools:?}");
    assert_eq!(screen.matches("`fs`").count(), 1, "{screen}");
}

/// 委派給 `tools: ["fs"]` 的類型；回傳子代理看到的工具與整次執行。
fn delegate(settings: Value) -> (Vec<String>, Run) {
    let agents = json!({"name": "r", "description": "d", "prompt": "SENTINEL-R", "tools": ["fs"]}).to_string();
    let go = || vec![call("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "r"}))];
    // 主會話 → 子代理 → 主會話（再委派一次）→ 子代理 → 主會話
    let run = Env::new().print(&["--agents", &agents], settings, vec![go(), vec![], go()]);
    let subs: Vec<_> = run.requests.iter().filter(|r| r["system"].to_string().contains("SENTINEL-R")).map(tool_names).collect();
    assert_eq!(subs.len(), 2, "{}", run.stderr);
    assert_eq!(subs[0], subs[1]);
    (subs[0].clone(), run)
}

#[test]
fn a4_agent_type_tools_map_fs_within_the_parent_set() {
    let deny_write = json!({"permissions": {"deny": ["Write"]}});
    let cases = [
        (json!({}), &["glob", "read", "write"][..]),
        (json!({"tools": ["fs", "agent"]}), &["glob", "read", "write"]),
        (json!({"tools": ["read", "glob", "agent"]}), &["glob", "read"]),
        (json!({"tools": ["bash", "agent"]}), &[]),
        (deny_write, &["glob", "read"]),
    ];
    for (settings, want) in cases {
        let (tools, run) = delegate(settings.clone());
        assert_eq!(tools, want, "{settings}");
        assert_eq!(run.fs_warnings(), 1, "{settings}: {}", run.stderr);
        assert!(!run.stderr.contains("unknown tool"), "{}", run.stderr);
    }
}

#[test]
fn a4_deny_write_wins_over_the_mapping() {
    let settings = json!({"tools": ["fs"], "permissions": {"defaultMode": "bypassPermissions", "deny": ["Write"]}});
    let env = Env::new();
    let run = env.print(&[], settings, vec![vec![call("write", json!({"path": "n.txt", "content": "x"}))]]);
    assert_eq!(run.tools(0), ["glob", "read"]);
    assert!(run.result(0).1 && env.get("n.txt").is_none(), "{:?}", run.result(0));
}

// ---- A5 ----

/// 寫一個新檔、讀一個舊檔。
fn write_and_read() -> Vec<Vec<Call>> {
    vec![vec![call("write", json!({"path": "n.txt", "content": "x"})), call("read", json!({"path": "secret.txt"}))]]
}

#[test]
fn a5_rules_naming_fs_are_silent_and_never_widen() {
    let baseline = Env::new().print(&[], json!({}), vec![]).tools(0);
    for list in ["allow", "deny", "ask"] {
        let env = env_with_secret();
        let run = env.print(&[], json!({"permissions": { list: ["fs"] }}), write_and_read());
        assert_eq!(run.fs_mentions(), 0, "{list}: {}", run.stderr);
        assert_eq!(run.tools(0), baseline, "{list}");
        assert!(run.result(0).1 && env.get("n.txt").is_none(), "{list}：Write 仍需核准：{:?}", run.result(0));
        assert!(run.result(1).0.contains(SECRET), "{list}：Read 照常可用：{:?}", run.result(1));
    }
}

#[test]
fn a5_deny_fs_leaves_read_and_write_alone() {
    for (args, rules) in [(&[][..], json!(["fs"])), (&["--disallowed-tools", "fs"], json!([]))] {
        let env = env_with_secret();
        let settings = json!({"permissions": {"defaultMode": "bypassPermissions", "deny": rules}});
        let run = env.print(args, settings, write_and_read());
        assert!(!run.result(0).1 && env.get("n.txt").as_deref() == Some("x"), "{args:?}: {:?}", run.result(0));
        assert!(run.result(1).0.contains(SECRET), "{args:?}: {:?}", run.result(1));
        assert_eq!(run.fs_mentions(), 0, "{args:?}: {}", run.stderr);
    }
}

#[test]
fn a5_allowed_tools_flag_does_not_turn_fs_into_other_tools() {
    let env = Env::new();
    let run = env.print(&["--allowed-tools", "fs"], json!({}), write_and_read());
    assert!(run.result(0).1 && env.get("n.txt").is_none(), "{:?}", run.result(0));
    assert_eq!(run.fs_mentions(), 0, "{}", run.stderr);
}

// ---- A6 ----

const OLD_SESSION: &str = "5a182000-0000-4000-8000-000000000001";

#[test]
fn a6_old_sessions_with_fs_calls_resume() {
    let env = env_with_secret();
    env.old_session(OLD_SESSION);
    let run = env.print(&["--resume", OLD_SESSION], json!({}), vec![]);
    let sent = run.requests[0]["messages"].to_string();
    assert!(sent.contains("OLD-FS-CONTENT") && sent.contains(r#""name":"fs""#), "舊呼叫要送回模型：{sent}");
    assert!(sent.contains(PROMPT), "{sent}");
    assert!(run.stdout.contains("DONE"), "{}", run.stdout);
}

#[test]
fn a6_old_sessions_resume_interactively() {
    let env = env_with_secret();
    env.old_session(OLD_SESSION);
    let (requests, screen) = env.interactive(&["--resume", OLD_SESSION], json!({}), "again");
    let sent = requests[0]["messages"].to_string();
    assert!(sent.contains("OLD-FS-CONTENT") && sent.contains("again"), "{sent}\n{screen}");
}
