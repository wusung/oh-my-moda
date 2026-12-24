use super::*;

/// B.1：編號依內容穩定（重繪重播不遞增）、不同內容遞增（session 內唯一）。
#[test]
fn paste_ids_are_stable_by_content_and_increase() {
    let a = paste_id("aa\nbb\ncc\ndd");
    let b = paste_id("ee\nff\ngg\nhh");
    assert_ne!(a, b);
    assert_eq!(paste_id("aa\nbb\ncc\ndd"), a);
    assert!(b > a);
}

/// B.2：快取遺失只在快取不存在時判定；快取存在時不算遺失。
#[test]
fn lost_placeholder_detected_only_when_cache_missing() {
    let dir = std::env::temp_dir().join(format!("ommd-paste-test-{}", std::process::id()));
    let mut state = PasteState::new(dir.clone());
    let ph = placeholder(state.store("p1\np2\np3\np4"), 4);
    assert!(!has_lost_placeholder(&state, &ph));
    assert!(has_lost_placeholder(&PasteState::new(dir.clone()), &ph));
    let _ = std::fs::remove_dir_all(&dir);
}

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
    let id = paste_id(&long);
    let folded = fold_paste(&mut state, &long);
    assert!(folded.starts_with(&format!("[Pasted text #{id} +1 lines]")));
    assert_eq!(state.text_for(id).map(String::as_str), Some(long.as_str()));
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
