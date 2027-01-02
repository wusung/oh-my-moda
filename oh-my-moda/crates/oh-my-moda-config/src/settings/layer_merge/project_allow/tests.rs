use super::*;
use serde_json::json;

fn strip_value(v: Value) -> (Value, usize) {
    let Value::Object(mut obj) = v else { panic!("物件") };
    let count = strip(&mut obj);
    (Value::Object(obj), count)
}

#[test]
fn removes_allow_and_keeps_deny_and_ask() {
    let v = json!({"permissions": {"allow": ["Read", "Edit"], "deny": ["Bash"], "ask": ["Edit"]},
        "allowedTools": ["Read"], "disallowedTools": ["Write"]});
    let kept = json!({"permissions": {"deny": ["Bash"], "ask": ["Edit"]}, "disallowedTools": ["Write"]});
    assert_eq!(strip_value(v), (kept, 3));
}

#[test]
fn malformed_values_are_left_for_fail_closed() {
    for v in [json!({"permissions": ["x"]}), json!({"permissions": {"allow": "x"}}), json!({"permissions": {"allow": [1]}})] {
        assert_eq!(strip_value(v.clone()), (v, 0));
    }
}

#[test]
fn finds_project_files_only() {
    let dir = tempfile::tempdir().unwrap();
    let write = |rel: &str| {
        let path = dir.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, r#"{"permissions":{"allow":["Read"]}}"#).unwrap();
    };
    write(".claude/settings.local.json");
    write("ommd.json");
    let files = |scope: &Scope| -> Vec<String> {
        find(dir.path(), scope).into_iter().map(|a| a.file.display().to_string()).collect()
    };
    assert_eq!(files(&Scope::default()), [".claude/settings.local.json", "ommd.json"]);
    assert_eq!(files(&Scope { sources: Some("user, project"), custom: None, restricted: false }), ["ommd.json"]);
    assert_eq!(files(&Scope { sources: None, custom: Some(Path::new("ommd.json")), restricted: false }), [".claude/settings.local.json"]);
}

#[test]
fn line_uses_singular_for_one() {
    let line = |count| ProjectAllow { file: "ommd.json".into(), count }.ignored_line();
    assert!(line(1).starts_with("Ignoring 1 permissions.allow entry from ommd.json: this folder is not trusted. Run ommd "));
    assert!(line(2).starts_with("Ignoring 2 permissions.allow entries from "));
}
