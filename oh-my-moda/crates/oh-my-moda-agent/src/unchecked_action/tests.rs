use super::*;

#[test]
fn truthy_values() {
    for v in ["1", "true", "TRUE", " yes ", "on"] {
        assert!(is_truthy(Some(v)), "{v}");
    }
    for v in ["0", "false", "", "no", "2"] {
        assert!(!is_truthy(Some(v)), "{v}");
    }
    assert!(!is_truthy(None));
}

#[test]
fn record_keeps_first_and_take_clears() {
    let _ = take();
    record("Bash(rm -rf x)", "first");
    record("Write", "second");
    let got = take().expect("recorded");
    assert_eq!(got.tool, "Bash(rm -rf x)");
    assert!(got.message().starts_with("auto mode could not verify action Bash(rm -rf x): first"));
    assert!(take().is_none());
}
