use super::*;

#[test]
fn userinfo_is_masked_and_path_is_kept() {
    assert_eq!(mask_userinfo("GET https://u:FAKE@h.example:8/x@y"), "GET https://***@h.example:8/x@y");
    assert_eq!(mask_userinfo("no url here, a@b"), "no url here, a@b");
}

#[test]
fn header_values_and_control_characters_are_removed() {
    let s = Sanitizer::new(Redactor::default(), [("X-Api", "FAKE-SECRET")].into_iter());
    let out = s.clean("bad \u{1b}[31mFAKE-SECRET\nnext");
    assert!(!out.contains("FAKE-SECRET") && !out.contains('\u{1b}') && !out.contains('\n'), "{out:?}");
    assert!(out.contains("<redacted>"), "{out:?}");
}

#[test]
fn scheme_prefixed_value_masks_its_content_too() {
    let s = Sanitizer::new(Redactor::default(), [("X-Api", "Bearer FAKE-SECRET")].into_iter());
    let out = s.clean("invalid token FAKE-SECRET, Bearer FAKE-SECRET");
    assert!(!out.contains("FAKE-SECRET"), "{out}");
}

#[test]
fn short_unnamed_values_do_not_rewrite_ordinary_text() {
    let s = Sanitizer::new(Redactor::default(), [("X-Mode", "1")].into_iter());
    assert_eq!(s.clean("code 1 of 10"), "code 1 of 10");
}

#[test]
fn short_values_of_sensitive_names_are_masked() {
    let s = Sanitizer::new(Redactor::default(), [("X-Token", "abc")].into_iter());
    assert_eq!(s.clean("got abc"), "got <redacted>");
}

#[test]
fn session_id_added_later_is_masked_including_earlier_values() {
    let s = Sanitizer::new(Redactor::default(), std::iter::empty());
    s.add_secret("sess-1");
    s.add_secret("sess-2");
    let out = s.clean("sess-1 and sess-2");
    assert!(!out.contains("sess-"), "{out}");
}

#[test]
fn outcome_note_only_for_tools_call() {
    assert_eq!(with_outcome("x".into(), "tools/call"), format!("x {OUTCOME_UNKNOWN}"));
    assert_eq!(with_outcome("x".into(), "initialize"), "x");
}

#[test]
fn userinfo_in_url_is_masked_in_clean_text() {
    let s = Sanitizer::new(Redactor::default(), std::iter::empty());
    assert_eq!(s.clean("has url 'ftp://user:FAKE@h.example/x'"), "has url 'ftp://***@h.example/x'");
}

#[test]
fn server_text_is_labelled_and_truncated() {
    let s = Sanitizer::new(Redactor::default(), std::iter::empty());
    let out = s.server_text(&"x".repeat(SHOWN_CHARS + 10));
    assert!(out.starts_with("server message: "), "{out}");
    assert!(out.ends_with("..."), "{out}");
}
