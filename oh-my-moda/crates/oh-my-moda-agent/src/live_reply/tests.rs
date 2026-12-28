use super::*;

/// `SHOWN` 是全域狀態：同一個測試依序驗證，不與其他測試並行。
#[test]
fn extend_shown_records_the_full_text() {
    // 相符：記錄改為整段，原文字不再視為已顯示。
    *shown() = Some("partial".into());
    assert!(extend_shown("partial", "partial\nnotice"));
    assert!(!take_shown("partial"));
    assert!(take_shown("partial\nnotice"));
    assert!(!take_shown("partial\nnotice"), "每份文字只回報一次");

    // 不相符：回傳 false，記錄不變。
    *shown() = Some("abc".into());
    assert!(!extend_shown("other", "other\nnotice"));
    assert_eq!(shown().as_deref(), Some("abc"));
    assert!(take_shown("abc"));
}
