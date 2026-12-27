//! D-183: the `--permission-prompt-tool` receives Claude Code's `file_path` and may
//! rewrite it (or ommd's `path`) through `updatedInput`.
#![cfg(unix)]

use crate::d183_support::Project;
use serde_json::{Value, json};
use crate::d183_support;

const APPROVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d183_approver.py");

/// The model writes `NEW` to `old.txt`; the approver answers with `set` applied.
/// Returns the `tool_result` and the input that the approver received.
fn write_old(p: &Project, set: Value, settings: Value) -> (String, Value) {
    let env = json!({"APPROVER_LOG": p.path("approver.log"), "APPROVER_SET": set.to_string()});
    let server = json!({"command": "python3", "args": ["-I", APPROVER], "env": env});
    p.put("mcp.json", &json!({"mcpServers": {"ap": server}}).to_string());
    let config = p.abs("mcp.json");
    let args = ["--mcp-config", &config, "--permission-prompt-tool", "mcp__ap__ask"];
    let result = p.call("write", json!({"path": "old.txt", "content": "NEW"}), settings, &args);
    let log = p.get("approver.log").expect("the approver was not asked");
    (result, serde_json::from_str(log.trim()).unwrap())
}

#[test]
fn approver_receives_an_absolute_file_path_and_an_echo_changes_nothing() {
    let p = Project::new();
    let (result, received) = write_old(&p, json!({}), json!({}));
    assert_eq!(received, json!({"path": "old.txt", "file_path": p.path("old.txt"), "content": "NEW"}));
    assert_eq!(p.get("old.txt").as_deref(), Some("NEW"), "{result}");
}

#[test]
fn rewriting_one_field_redirects_the_write() {
    for field in ["file_path", "path"] {
        let p = Project::new();
        let (result, _) = write_old(&p, json!({field: p.path("new.txt")}), json!({}));
        assert_eq!(p.get("new.txt").as_deref(), Some("NEW"), "{field}: {result}");
        assert_eq!(p.get("old.txt"), None, "{field}");
    }
}

#[test]
fn answer_without_path_uses_file_path() {
    let p = Project::new();
    let (result, _) = write_old(&p, json!({"path": null, "file_path": p.path("new.txt")}), json!({}));
    assert_eq!(p.get("new.txt").as_deref(), Some("NEW"), "{result}");
    assert_eq!(p.get("old.txt"), None);
}

#[test]
fn conflicting_rewrites_are_refused() {
    let p = Project::new();
    let (result, _) = write_old(&p, json!({"path": p.path("a.txt"), "file_path": p.path("b.txt")}), json!({}));
    assert!(result.contains("\"is_error\":true") && result.contains("different files"), "{result}");
    for name in ["old.txt", "a.txt", "b.txt"] {
        assert_eq!(p.get(name), None, "{name}");
    }
}

/// Hooks see the model's input once; the approver's rewrite is not sent to them again
/// (REQ-004 FR-004-09, like Claude Code). Deny rules still apply, see below.
#[test]
fn hooks_do_not_rerun_for_a_rewritten_path() {
    let p = Project::new();
    let command = format!("jq -r .tool_input.file_path >> '{}'", p.abs("hook.log"));
    let settings = json!({"hooks": {"PreToolUse": [{"matcher": "Write", "hooks": [{"type": "command", "command": command}]}]}});
    let (result, _) = write_old(&p, json!({"file_path": p.path("new.txt")}), settings);
    assert_eq!(p.get("hook.log").unwrap(), format!("{}\n", p.abs("old.txt")), "{result}");
    assert_eq!(p.get("new.txt").as_deref(), Some("NEW"), "{result}");
}

#[test]
fn rewritten_path_stays_inside_the_write_fence() {
    let p = Project::new();
    let settings = json!({"permissions": {"blockWritesOutsideWorkingDirectories": true}});
    let (result, _) = write_old(&p, json!({"file_path": p.path("../outside.txt")}), settings);
    assert!(result.contains("\"is_error\":true"), "{result}");
    assert_eq!(p.get("../outside.txt"), None);
}

#[test]
fn deny_rules_apply_to_a_rewritten_path() {
    for field in ["file_path", "path"] {
        let p = Project::new();
        let settings = json!({"permissions": {"deny": ["Edit(./new.txt)"]}});
        let direct = p.call("write", json!({"path": "new.txt", "content": "NEW"}), settings.clone(), &[]);
        assert!(direct.contains("Edit(./new.txt)"), "the rule must match a direct write: {direct}");
        let (result, _) = write_old(&p, json!({field: p.path("new.txt")}), settings);
        assert!(result.contains("Edit(./new.txt)"), "{field}: {result}");
        assert_eq!((p.get("new.txt"), p.get("old.txt")), (None, None), "{field}");
    }
}
