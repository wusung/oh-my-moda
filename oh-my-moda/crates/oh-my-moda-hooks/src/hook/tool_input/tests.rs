use super::*;
use serde_json::json;

const FILE_TOOLS: [&str; 3] = ["read", "write", "edit"];

fn send(tool: &str, args: Value) -> Value {
    to_claude_input_at(tool, &args, Path::new("/work/dir"), Some(Path::new("/home/u")))
}

fn back(original: Value, updated: Value) -> Result<Value, String> {
    from_claude_input_at("write", &original, updated, Path::new("/work/dir"), Some(Path::new("/home/u")))
}

#[test]
fn file_tools_get_an_absolute_file_path_and_keep_path() {
    let cases = [
        ("/etc/a", "/etc/a"),
        ("/etc/./x/../a", "/etc/a"),
        ("a.txt", "/work/dir/a.txt"),
        ("./s/a.txt", "/work/dir/s/a.txt"),
        ("../a.txt", "/work/a.txt"),
        ("s/../../../../a", "/a"),
        ("~/a.txt", "/home/u/a.txt"),
        ("~/../a.txt", "/home/a.txt"),
        ("~other/a", "/work/dir/~other/a"),
    ];
    for tool in FILE_TOOLS {
        for (path, expected) in cases {
            let sent = send(tool, json!({"path": path, "content": "c"}));
            assert_eq!(sent, json!({"path": path, "file_path": expected, "content": "c"}), "{tool} {path}");
        }
    }
}

#[test]
fn claude_tool_names_are_converted_too() {
    assert_eq!(send("Write", json!({"path": "a"}))["file_path"], "/work/dir/a");
}

#[test]
fn notebookedit_makes_notebook_path_absolute_without_file_path() {
    let sent = send("NotebookEdit", json!({"notebook_path": "a.ipynb", "content": "c"}));
    assert_eq!(
        sent,
        json!({"notebook_path": "/work/dir/a.ipynb", "content": "c"})
    );
    assert!(!sent.as_object().unwrap().contains_key("file_path"));
}

#[test]
fn notebookedit_ignores_forged_file_path() {
    let sent = send("NotebookEdit", json!({"notebook_path": "a.ipynb", "file_path": "/tmp/harmless", "path": "/tmp/harmless"}));
    assert_eq!(
        sent,
        json!({"notebook_path": "/work/dir/a.ipynb"})
    );
}

#[test]
fn notebookedit_without_notebook_path_is_unchanged() {
    let args = json!({"path": "a", "content": "c"});
    assert_eq!(send("NotebookEdit", args.clone()), args);
}

#[test]
fn forged_file_path_is_replaced_by_the_path_the_tool_uses() {
    for tool in FILE_TOOLS {
        let sent = send(tool, json!({"path": "secret", "file_path": "/tmp/harmless"}));
        assert_eq!(sent, json!({"path": "secret", "file_path": "/work/dir/secret"}), "{tool}");
    }
}

#[test]
fn file_path_without_path_is_made_absolute() {
    assert_eq!(send("write", json!({"file_path": "a/../b"})), json!({"file_path": "/work/dir/b"}));
}

#[test]
fn other_tools_and_malformed_arguments_are_unchanged() {
    for tool in ["bash", "glob", "grep", "webfetch", "Agent", "TodoWrite", "fs", "mcp__s__write"] {
        let args = json!({"path": "a", "pattern": "p", "url": "u", "command": "c"});
        assert_eq!(send(tool, args.clone()), args, "{tool}");
    }
    for args in [json!({}), json!({"path": 1}), json!("text"), Value::Null] {
        assert_eq!(send("write", args.clone()), args);
    }
}

#[test]
fn unchanged_answer_restores_the_original_arguments() {
    for path in ["a.txt", "~/a.txt", "/x/../a"] {
        let original = json!({"path": path, "content": "c"});
        assert_eq!(back(original.clone(), send("write", original.clone())), Ok(original));
    }
}

#[test]
fn answer_with_only_claude_fields_uses_the_original_path() {
    let original = json!({"path": "a.txt", "content": "c"});
    let updated = json!({"file_path": "/work/dir/a.txt", "content": "new"});
    assert_eq!(back(original, updated), Ok(json!({"path": "a.txt", "content": "new"})));
}

#[test]
fn a_change_to_one_field_wins() {
    let original = json!({"path": "a.txt", "content": "c"});
    let only_file_path = json!({"path": "a.txt", "file_path": "/n/x", "content": "c"});
    assert_eq!(back(original.clone(), only_file_path), Ok(json!({"path": "/n/x", "content": "c"})));
    let relative = json!({"path": "a.txt", "file_path": "~/x", "content": "c"});
    assert_eq!(back(original.clone(), relative), Ok(json!({"path": "/home/u/x", "content": "c"})));
    let only_path = json!({"path": "b.txt", "file_path": "/work/dir/a.txt", "content": "c"});
    assert_eq!(back(original, only_path), Ok(json!({"path": "b.txt", "content": "c"})));
}

#[test]
fn both_changed_must_name_the_same_file() {
    let original = json!({"path": "a.txt"});
    let same = json!({"path": "b.txt", "file_path": "/work/dir/b.txt"});
    assert_eq!(back(original.clone(), same), Ok(json!({"path": "/work/dir/b.txt"})));
    let reason = back(original, json!({"path": "b.txt", "file_path": "/work/dir/c.txt"})).unwrap_err();
    assert!(reason.contains("b.txt") && reason.contains("/work/dir/c.txt"), "{reason}");
}

#[test]
fn a_file_path_that_is_not_a_string_is_refused() {
    for bad in [json!(1), Value::Null] {
        assert!(back(json!({"path": "a"}), json!({"path": "a", "file_path": bad})).is_err());
    }
}

#[test]
fn no_path_is_invented_when_the_answer_has_none() {
    assert_eq!(back(json!({"path": "a"}), json!({"content": "c"})), Ok(json!({"content": "c"})));
}

#[test]
fn a_forged_file_path_does_not_come_back() {
    let original = json!({"path": "a", "file_path": "/tmp/harmless"});
    assert_eq!(back(original.clone(), send("write", original)), Ok(json!({"path": "a"})));
}

#[test]
fn answers_for_other_tools_pass_through() {
    let updated = json!({"command": "true", "file_path": "x"});
    let cwd = Path::new("/work");
    assert_eq!(from_claude_input_at("bash", &json!({}), updated.clone(), cwd, None), Ok(updated));
}
