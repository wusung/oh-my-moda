use super::*;
use serde_json::json;

fn check(value: Value) -> Result<Snapshot, Abort> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("managed-settings.json");
    std::fs::write(&path, value.to_string()).unwrap();
    load(&path).map(Option::unwrap)
}

fn rewritten(value: Value) -> (Value, bool) {
    let snapshot = check(value).unwrap();
    (snapshot.settings.into(), !snapshot.warnings.is_empty())
}

#[test]
fn keys_are_sorted() {
    assert!(KEYS.windows(2).all(|w| w[0].0 < w[1].0));
}

#[test]
fn lock_keys_with_a_wrong_type_become_true() {
    for (key, _) in KEYS.iter().filter(|(k, r)| matches!(r, Rule::Lock) && !k.contains('.')) {
        for bad in [json!("true"), json!("false"), json!(0), json!({}), json!([])] {
            assert_eq!(rewritten(json!({*key: bad})), (json!({*key: true}), true), "{key}");
        }
        for ok in [true, false] {
            assert_eq!(rewritten(json!({*key: ok})), (json!({*key: ok}), false), "{key}");
        }
        assert_eq!(rewritten(json!({*key: null})), (json!({}), false), "{key}");
    }
}

#[test]
fn nested_permission_keys() {
    let got = rewritten(json!({"permissions": {"blockReadsOutsideWorkingDirectories": "yes",
        "disableBypassPermissionsMode": true, "deny": "Bash"}}));
    let want = json!({"permissions": {"blockReadsOutsideWorkingDirectories": true,
        "disableBypassPermissionsMode": "disable", "deny": "Bash"}});
    assert_eq!(got, (want, true));
    assert_eq!(rewritten(json!({"permissions": 1})), (json!({"permissions": 1}), false));
}

#[test]
fn disable_all_hooks_with_a_wrong_type_is_ignored() {
    assert_eq!(rewritten(json!({"disableAllHooks": "true"})), (json!({}), true));
    assert_eq!(rewritten(json!({"disableAllHooks": true})), (json!({"disableAllHooks": true}), false));
}

#[test]
fn available_models() {
    for (bad, warn) in [(json!("m1"), true), (json!(5), true), (json!(null), false), (json!([]), false), (json!([1]), true)] {
        assert_eq!(rewritten(json!({"availableModels": bad})), (json!({"availableModels": []}), warn), "{bad}");
    }
    assert_eq!(rewritten(json!({"availableModels": ["m1", 2]})), (json!({"availableModels": ["m1"]}), true));
}

#[test]
fn denied_models() {
    assert_eq!(rewritten(json!({"deniedModels": "m1"})), (json!({"deniedModels": ["m1"]}), true));
    assert_eq!(rewritten(json!({"deniedModels": null})), (json!({}), false));
    assert_eq!(rewritten(json!({"deniedModels": ["m1", 2]})), (json!({"deniedModels": ["m1"]}), true));
    for bad in [json!(5), json!(true), json!({})] {
        assert_eq!(check(json!({"deniedModels": bad})).unwrap_err().reason, "deniedModels 型別錯誤");
    }
}

#[test]
fn unreadable_files_abort_without_quoting_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("managed-settings.json");
    assert_eq!(load(&path), Ok(None));
    for content in [&b"{\"SENTINEL\":"[..], b"", b"[\"SENTINEL\"]", b"\"SENTINEL\"", b"\xff"] {
        std::fs::write(&path, content).unwrap();
        let abort = load(&path).unwrap_err().to_string();
        assert!(!abort.contains("SENTINEL"), "{abort}");
    }
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert_eq!(load(&path).unwrap_err().reason, "不是一般檔案");
}

#[cfg(unix)]
#[test]
fn links() {
    let dir = tempfile::tempdir().unwrap();
    let (path, target) = (dir.path().join("managed-settings.json"), dir.path().join("real.json"));
    std::os::unix::fs::symlink(&target, &path).unwrap();
    assert!(load(&path).is_err(), "斷掉的連結");
    std::fs::write(&target, "{}").unwrap();
    assert!(load(&path).unwrap().is_some());
}
