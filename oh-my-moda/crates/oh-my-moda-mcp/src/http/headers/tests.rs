use super::*;

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn reserved_headers_are_ignored() {
    let built = build(&map(&[("Accept", "x"), ("mcp-session-id", "y"), ("Host", "z"), ("X-Api-Key", "k")])).unwrap();
    assert_eq!(built.len(), 1);
    assert_eq!(built["x-api-key"], "k");
}

#[test]
fn invalid_value_error_names_header_but_not_value() {
    let err = build(&map(&[("X-Token", "line1\nline2")])).unwrap_err();
    assert!(err.contains("X-Token"), "{err}");
    assert!(!err.contains("line1"), "{err}");
}

#[test]
fn invalid_name_is_rejected() {
    assert!(build(&map(&[("bad name", "v")])).is_err());
}

#[test]
fn media_type_ignores_case_and_parameters() {
    assert_eq!(media_type("Application/JSON; charset=utf-8"), "application/json");
    assert_eq!(media_type("text/event-stream"), "text/event-stream");
}
