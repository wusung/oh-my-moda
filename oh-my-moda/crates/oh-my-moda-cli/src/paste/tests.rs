use super::*;

/// 隔離的 paste cache（暫存目錄，不寫入真實 HOME）。
fn isolated_state(tag: &str) -> PasteState {
    PasteState::new(std::env::temp_dir().join(format!("ommd-paste-{tag}-{}", std::process::id())))
}

/// NFR-201-03：編號單調遞增、每次配發都不同（同內容也各自一個）。
#[test]
fn paste_numbers_are_unique_and_increase() {
    let a = next_paste_n();
    let b = next_paste_n();
    assert!(b > a);
    let same = "aa\nbb\ncc\ndd";
    assert_ne!(canonical(&format!("{BRACKETED_PASTE_START}{same}{BRACKETED_PASTE_END}")), canonical(&format!("{BRACKETED_PASTE_START}{same}{BRACKETED_PASTE_END}")));
}

/// 規範化只配發一次：已攜帶編號的標記再次規範化時不變（重播不得重新配號）。
#[test]
fn canonical_is_idempotent_and_numbers_each_paste() {
    let raw = format!("{BRACKETED_PASTE_START}x{BRACKETED_PASTE_END}{BRACKETED_PASTE_START}y{BRACKETED_PASTE_END}");
    let once = canonical(&raw);
    assert_eq!(once.matches("\x1b[200;").count(), 2, "{once:?}");
    assert_eq!(canonical(&once), once);
    let ids: Vec<usize> = once.match_indices("\x1b[200;").map(|(at, _)| {
        let rest = &once[at + TAGGED_START_PREFIX.len()..];
        rest[..rest.find('~').unwrap()].parse().unwrap()
    }).collect();
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn find_paste_start_reads_tagged_number_and_assigns_plain() {
    let tagged = format!("ab{}x", tagged_start(42));
    assert_eq!(find_paste_start(&tagged), Some((2, tagged_start(42).len(), 42)));
    let (pos, len, id) = find_paste_start(BRACKETED_PASTE_START).unwrap();
    assert_eq!((pos, len), (0, BRACKETED_PASTE_START.len()));
    assert!(id >= 1);
}

/// B.2：快取遺失只在快取不存在時判定；快取存在時不算遺失。
#[test]
fn lost_placeholder_detected_only_when_cache_missing() {
    let mut state = isolated_state("lost");
    let ph = placeholder(state.store(7, "p1\np2\np3\np4"), 4);
    assert!(!has_lost_placeholder(&state, &ph));
    assert!(has_lost_placeholder(&isolated_state("lost2"), &ph));
    let _ = std::fs::remove_dir_all(std::env::temp_dir().join(format!("ommd-paste-lost-{}", std::process::id())));
}

#[test]
fn placeholder_format_and_roundtrip() {
    let text = "line1\nline2\nline3";
    let ph = placeholder(7, text.lines().count());
    assert_eq!(ph, "[Pasted text #7 +3 lines]");
}

#[test]
fn fold_oversized_stores_under_given_id_and_placeholders() {
    let mut state = isolated_state("fold");
    let long = "x".repeat(900);
    let folded = fold_paste(&mut state, 5, &long);
    assert_eq!(folded, "[Pasted text #5 +1 lines]");
    assert_eq!(state.text_for(5).map(String::as_str), Some(long.as_str()));
}

#[test]
fn fold_under_threshold_keeps_original() {
    let mut state = isolated_state("short");
    assert_eq!(fold_paste(&mut state, 9, "hello"), "hello");
    assert!(state.text_for(9).is_none());
}

#[test]
fn expand_placeholders_restores_full_text() {
    let mut state = isolated_state("expand");
    let full = "alpha\nbeta\n";
    let id = state.store(3, full);
    let ph = placeholder(id, full.lines().count());
    let input = format!("before {} after", ph);
    let out = expand_placeholders(&state, &input);
    assert_eq!(out, format!("before {} after", full));
    assert!(!out.contains("[Pasted text"));
}

#[test]
fn expand_placeholder_cache_lost_removed_and_notified() {
    let state = isolated_state("gone");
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
