use super::*;

fn read_json(content: &str) -> Option<String> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("managed.json");
    std::fs::write(&file, content).unwrap();
    read("managed", &file)
}

#[test]
fn text_is_returned_unchanged() {
    assert_eq!(read_json(r##"{"claudeMd": "# Hello managed\n"}"##).as_deref(), Some("# Hello managed\n"));
}

#[test]
fn other_values_are_ignored() {
    for content in [r#"{"claudeMd": 5}"#, r#"{"claudeMd": ["a"]}"#, r#"{"claudeMd": "   "}"#, "{}", "not json"] {
        assert_eq!(read_json(content), None, "{content}");
    }
    assert_eq!(read("managed", Path::new("/nonexistent/managed.json")), None);
}
