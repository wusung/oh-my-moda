//! SA-346（REQ-309 FR-309-02、AC-309-01）：`PreToolUse` 的 matcher 依 Claude Code 規則比對，永遠不會相符的名稱在啟動時警告。
//! 模型固定呼叫一次 Bash；hook 以 exit 2 擋下，因此「Bash 沒有執行」代表 hook 有觸發。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::{Out, print};
use serde_json::{Value, json};

const PHRASE: &str = "is not a tool name and never matches";

fn hooks(matcher: &str) -> Value {
    json!({"hooks": {"PreToolUse": [{"matcher": matcher, "hooks": [{"type": "command", "command": "exit 2"}]}]}})
}

fn warnings(out: &Out) -> Vec<&str> {
    out.stderr.lines().filter(|l| l.contains(PHRASE)).collect()
}

#[test]
fn sa346_names_match_in_full_and_other_forms_are_regexes() {
    let cases = [
        ("Bash", true, 0),
        ("^Ba", true, 0),
        ("Edit, Bash", true, 0),
        ("*", true, 0),
        ("", true, 0),
        ("Edit|Write", false, 0),
        ("Ba", false, 1),
    ];
    for (matcher, triggered, warned) in cases {
        let env = Env::new();
        let path = env.user(&hooks(matcher));
        let out = print(&env, &[], &[]);
        assert_eq!(out.code, Some(0), "{matcher}: {}", out.stderr);
        assert_eq!(!out.ran, triggered, "{matcher}: {}", out.stderr);
        let lines = warnings(&out);
        assert_eq!(lines.len(), warned, "{matcher}: {}", out.stderr);
        assert!(lines.iter().all(|l| l.contains(&path) && l.contains("\"Ba\"")), "{lines:?}");
        assert!(!out.stdout.contains(PHRASE), "{}", out.stdout);
    }
}

/// 外掛的 hook 用相同的比對規則，警告附外掛名稱。
#[test]
fn sa346_plugin_hooks_follow_the_same_rules() {
    for (matcher, triggered) in [("Bash", true), ("Ba", false)] {
        let env = Env::new();
        let root = env.path("sa346-plugin");
        for dir in [".claude-plugin", "hooks"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join(".claude-plugin/plugin.json"), r#"{"name": "sa346-plugin"}"#).unwrap();
        std::fs::write(root.join("hooks/hooks.json"), hooks(matcher).to_string()).unwrap();
        let out = print(&env, &[], &["--plugin-dir", root.to_str().unwrap()]);
        assert_eq!(out.code, Some(0), "{matcher}: {}", out.stderr);
        assert_eq!(!out.ran, triggered, "{matcher}: {}", out.stderr);
        let warned = out.stderr.lines().any(|l| l.contains("sa346-plugin") && l.contains("不是工具名稱"));
        assert_eq!(warned, !triggered, "{matcher}: {}", out.stderr);
    }
}
