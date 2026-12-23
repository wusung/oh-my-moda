use super::*;

fn classify(layer: &str, name: &str, text: &str) -> PolicyFiles {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, text).unwrap();
    let files = read_files(vec![(layer.to_string(), path.clone())]);
    assert!(files.broken.iter().all(|p| *p == path));
    files
}

#[test]
fn syntax_errors_empty_and_non_object_are_broken() {
    for layer in ["managed", "user"] {
        for text in [r#"{"a":1"#, "not json at all", r#"{"a" 1}"#, "", "[]", "null", "\"x\""] {
            let files = classify(layer, "s.json", text);
            assert_eq!((files.broken.len(), files.layers.len()), (1, 0), "{layer} {text:?}");
        }
        assert_eq!(classify(layer, "s.yaml", "a: [1").broken.len(), 1, "{layer} yaml");
    }
}

#[test]
fn valid_objects_are_not_broken() {
    for (name, text) in [("s.json", "{}"), ("s.json", r#"{"permissions":[]}"#), ("s.yaml", "a: 1")] {
        let files = classify("managed", name, text);
        assert_eq!((files.broken.len(), files.layers.len()), (0, 1), "{name} {text}");
    }
}

/// `.json` 一律以 JSON 解析：YAML 解析器不接受的有效 JSON 也要讀得到規則。
#[test]
fn json_is_not_parsed_as_yaml() {
    let files = classify("managed", "s.json", r#"{"note":"\ud83d\ude00","deniedMcpServers":[]}"#);
    assert!(files.broken.is_empty());
    assert!(files.layers[0].value.get("deniedMcpServers").is_some());
}

#[test]
fn missing_file_is_absent() {
    let dir = tempfile::tempdir().unwrap();
    for layer in ["managed", "user"] {
        let files = read_files(vec![(layer.to_string(), dir.path().join("none.json"))]);
        assert!(files.broken.is_empty() && files.layers.is_empty(), "{layer}");
    }
}

/// 斷掉的符號連結：managed 算損毀；其他層與權限載入相同，視為不存在。
#[cfg(unix)]
#[test]
fn dangling_symlink_is_broken_only_for_managed() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("link.json");
    std::os::unix::fs::symlink(dir.path().join("none"), &link).unwrap();
    for (layer, broken) in [("managed", 1), ("user", 0)] {
        assert_eq!(read_files(vec![(layer.to_string(), link.clone())]).broken.len(), broken, "{layer}");
    }
}
