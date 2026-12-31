//! 單元測試：`betas::parse`（REQ-022；SA-022）。

use super::parse;

#[test]
fn comma_and_space_split_with_dedup() {
    let (names, invalid) = parse(["a,b c", "b,,d"]);
    assert_eq!(
        names,
        vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string()]
    );
    assert!(invalid.is_empty());
}

#[test]
fn invalid_names_are_skipped() {
    let (names, invalid) = parse(["ok-1", "bad!!", "壞", "a:b"]);
    assert_eq!(names, vec!["ok-1".to_string()]);
    assert_eq!(
        invalid,
        vec!["bad!!".to_string(), "壞".to_string(), "a:b".to_string()]
    );
}

#[test]
fn empty_sources_yield_empty() {
    let (names, invalid) = parse(["", ", , "]);
    assert!(names.is_empty());
    assert!(invalid.is_empty());
}

#[test]
fn newline_splits_values() {
    let (names, invalid) = parse(["a\nb", "c"]);
    assert_eq!(
        names,
        vec!["a".to_string(), "b".to_string(), "c".to_string()]
    );
    assert!(names.iter().all(|n| !n.contains('\n')));
    assert!(invalid.is_empty());
}
