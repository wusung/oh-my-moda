use super::*;

#[test]
fn userinfo_is_masked_and_path_is_kept() {
    assert_eq!(mask_userinfo("GET https://u:FAKE@h.example:8/x@y"), "GET https://***@h.example:8/x@y");
    assert_eq!(mask_userinfo("no url here, a@b"), "no url here, a@b");
}

#[test]
fn header_values_and_control_characters_are_removed() {
    let s = Sanitizer::new(Redactor::default(), ["FAKE-SECRET"].into_iter());
    let out = s.clean("bad \u{1b}[31mFAKE-SECRET\nnext");
    assert!(!out.contains("FAKE-SECRET") && !out.contains('\u{1b}') && !out.contains('\n'), "{out:?}");
    assert!(out.contains("<redacted>"), "{out:?}");
}

#[test]
fn server_text_is_labelled_and_truncated() {
    let s = Sanitizer::new(Redactor::default(), std::iter::empty());
    let out = s.server_text(&"x".repeat(SHOWN_CHARS + 10));
    assert!(out.starts_with("server message: "), "{out}");
    assert!(out.ends_with("..."), "{out}");
}
