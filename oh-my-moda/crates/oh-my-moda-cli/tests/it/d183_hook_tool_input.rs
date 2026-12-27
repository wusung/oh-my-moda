//! D-183: check scripts written for Claude Code (`jq -r .tool_input.file_path`) guard
//! ommd's Write, Edit and Read; scripts reading `.tool_input.path` keep working.
#![cfg(unix)]

use crate::d183_support::Project;
use serde_json::{Value, json};
use crate::d183_support;

const ALLOW: [&str; 2] = ["--allowedTools", "Write,Edit,Read"];

/// A PreToolUse hook that blocks when the value of `field` equals `blocked`.
fn guard(field: &str, blocked: &str) -> Value {
    let command = format!("p=$(jq -r '.tool_input.{field}'); if [ \"$p\" = '{blocked}' ]; then echo D183-BLOCKED >&2; exit 2; fi");
    json!({"hooks": {"PreToolUse": [{"matcher": "Write|Edit|Read", "hooks": [{"type": "command", "command": command}]}]}})
}

fn input(tool: &str, path: &str) -> Value {
    match tool {
        "write" => json!({"path": path, "content": "NEW"}),
        "edit" => json!({"path": path, "old_string": "OLD", "new_string": "NEW"}),
        _ => json!({"path": path}),
    }
}

#[test]
fn file_path_script_blocks_write_edit_and_read() {
    for tool in ["write", "edit", "read"] {
        for spelling in ["secret.txt", "./x/../secret.txt"] {
            let p = Project::new();
            p.put("secret.txt", "OLD");
            let result = p.call(tool, input(tool, spelling), guard("file_path", &p.abs("secret.txt")), &ALLOW);
            assert!(result.contains("D183-BLOCKED"), "{tool} {spelling}: {result}");
            assert!(!result.contains("OLD"), "{tool} {spelling}: {result}");
            assert_eq!(p.get("secret.txt").as_deref(), Some("OLD"), "{tool} {spelling}");
        }
    }
}

#[test]
fn other_files_are_not_blocked() {
    for (tool, content) in [("write", "NEW"), ("edit", "NEW"), ("read", "OLD")] {
        let p = Project::new();
        p.put("other.txt", "OLD");
        let result = p.call(tool, input(tool, "other.txt"), guard("file_path", &p.abs("secret.txt")), &ALLOW);
        assert!(!result.contains("D183-BLOCKED"), "{tool}: {result}");
        assert_eq!(p.get("other.txt").as_deref(), Some(content), "{tool}");
        assert_eq!(result.contains("OLD"), tool == "read", "{tool}: {result}");
    }
}

#[test]
fn forged_file_path_does_not_bypass_the_script() {
    let p = Project::new();
    p.put("secret.txt", "OLD");
    let call = json!({"path": "secret.txt", "file_path": "/tmp/harmless", "content": "NEW"});
    let result = p.call("write", call, guard("file_path", &p.abs("secret.txt")), &ALLOW);
    assert!(result.contains("D183-BLOCKED"), "{result}");
    assert_eq!(p.get("secret.txt").as_deref(), Some("OLD"));
}

#[test]
fn path_script_still_sees_the_original_value() {
    let p = Project::new();
    let result = p.call("write", input("write", "./secret.txt"), guard("path", "./secret.txt"), &ALLOW);
    assert!(result.contains("D183-BLOCKED"), "{result}");
    assert_eq!(p.get("secret.txt"), None);
}

/// `~/` in `file_path` names the file that the tool really opens.
#[test]
fn home_relative_path_is_expanded_for_the_script() {
    let p = Project::new();
    let secret = p.home().join("secret.txt");
    let result = p.call("write", input("write", "~/secret.txt"), guard("file_path", secret.to_str().unwrap()), &ALLOW);
    assert!(result.contains("D183-BLOCKED"), "{result}");
    let result = p.call("write", input("write", "~/other.txt"), guard("file_path", secret.to_str().unwrap()), &ALLOW);
    assert!(p.home().join("other.txt").exists() && !secret.exists(), "{result}");
}
