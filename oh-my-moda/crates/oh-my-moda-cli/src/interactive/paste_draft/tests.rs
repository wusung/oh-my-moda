use super::*;

/// 草稿只被下一行取出一次，並與該行合併（AC-201-01：Enter 之前不提交，Enter 後合併提交）。
#[test]
fn held_draft_joins_the_next_line_once() {
    assert!(resume("\n").is_none());
    hold("see [Pasted text #1 +5 lines]".to_string());
    hold("!".to_string());
    assert_eq!(resume("\n").as_deref(), Some("see [Pasted text #1 +5 lines]!\n"));
    assert!(resume("x\n").is_none());
}
