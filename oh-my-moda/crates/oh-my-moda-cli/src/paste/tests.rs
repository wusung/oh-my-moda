use super::*;

#[test]
fn placeholder_format_and_roundtrip() {
    let text = "line1\nline2\nline3";
    let ph = placeholder(7, text.lines().count());
    assert_eq!(ph, "[Pasted text #7 +3 lines]");
}

#[test]
fn fold_oversized_stores_and_placeholders() {
    let mut state = PasteState::new(default_cache_dir());
    let long = "x".repeat(900);
    let folded = fold_paste(&mut state, &long);
    assert!(folded.starts_with("[Pasted text #1 +1 lines]"));
    assert_eq!(state.text_for(1).map(String::as_str), Some(long.as_str()));
}

#[test]
fn fold_under_threshold_keeps_original() {
    let mut state = PasteState::new(default_cache_dir());
    let short = "hello";
    assert_eq!(fold_paste(&mut state, short), "hello");
    assert!(state.text_for(1).is_none());
}

#[test]
fn expand_placeholders_restores_full_text() {
    let mut state = PasteState::new(default_cache_dir());
    let full = "alpha\nbeta\n";
    let id = state.store(full);
    let ph = placeholder(id, full.lines().count());
    let input = format!("before {} after", ph);
    let out = expand_placeholders(&state, &input);
    assert_eq!(out, format!("before {} after", full));
    assert!(!out.contains("[Pasted text"));
}

#[test]
fn expand_placeholder_cache_lost_removed_and_notified() {
    let state = PasteState::new(default_cache_dir());
    let input = "say [Pasted text #9 +2 lines] now";
    let out = expand_placeholders(&state, input);
    assert_eq!(out, "say  now");
    assert!(!out.contains("[Pasted text #9"));
}

#[test]
fn strip_zero_width_removes_zwsp() {
    assert_eq!(strip_zero_width("a\u{200B}b\u{200C}c"), "abc");
    assert_eq!(strip_zero_width("no change"), "no change");
}

#[test]
fn is_oversized_thresholds() {
    assert!(!is_oversized("a".repeat(800).as_str()));
    assert!(is_oversized("a".repeat(801).as_str()));
    assert!(!is_oversized("a\nb\nc"));
    assert!(is_oversized("a\nb\nc\nd"));
}
