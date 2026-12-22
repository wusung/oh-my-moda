use super::*;

#[test]
fn first_bool_wins_and_other_types_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, body: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, body).unwrap();
        path
    };
    let missing = dir.path().join("missing.json");
    let unset = file("unset.json", r#"{"model":"x"}"#);
    let bad = file("bad.json", r#"{"showTurnDuration":"no"}"#);
    let off = file("off.json", r#"{"showTurnDuration":false}"#);
    let on = file("on.json", r#"{"showTurnDuration":true}"#);
    assert_eq!(read_value(&[missing.clone(), unset.clone(), bad.clone(), off.clone(), on.clone()]), Some(false));
    assert_eq!(read_value(&[on, off]), Some(true));
    assert_eq!(read_value(&[missing, unset, bad]), None);
}
