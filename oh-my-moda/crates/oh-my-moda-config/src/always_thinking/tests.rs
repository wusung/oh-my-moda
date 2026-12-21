use super::*;

#[test]
fn first_boolean_wins_and_non_boolean_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, body: &str| {
        let p = dir.path().join(name);
        std::fs::write(&p, body).unwrap();
        p
    };
    let bad = file("a.json", r#"{"alwaysThinkingEnabled":"yes"}"#);
    let on = file("b.json", r#"{"alwaysThinkingEnabled":true}"#);
    let off = file("c.json", r#"{"alwaysThinkingEnabled":false}"#);
    assert_eq!(read_value(&[bad.clone(), on.clone(), off.clone()]), Some(true));
    assert_eq!(read_value(&[off, on]), Some(false));
    assert_eq!(read_value(&[bad, dir.path().join("missing.json")]), None);
}
