use super::*;

#[test]
fn pick_empty_returns_none() {
    assert_eq!(pick(&[], true, 0), None);
    assert_eq!(pick(&[], false, 5), None);
}

#[test]
fn pick_first_returns_first() {
    let list = vec!["A".to_string(), "B".to_string(), "C".to_string()];
    assert_eq!(pick(&list, true, 0), Some("A"));
    assert_eq!(pick(&list, true, 999), Some("A"));
}

#[test]
fn pick_not_first_uses_random_mod_length() {
    let list = vec!["A".to_string(), "B".to_string(), "C".to_string()];
    assert_eq!(pick(&list, false, 0), Some("A"));
    assert_eq!(pick(&list, false, 1), Some("B"));
    assert_eq!(pick(&list, false, 2), Some("C"));
    assert_eq!(pick(&list, false, 3), Some("A")); // 3 % 3 = 0
    assert_eq!(pick(&list, false, 4), Some("B")); // 4 % 3 = 1
}
