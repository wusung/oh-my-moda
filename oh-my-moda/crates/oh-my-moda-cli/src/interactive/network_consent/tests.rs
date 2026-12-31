//! 哪些按鍵算回答。只測不寫檔的回答；存檔由 agent 的單元測試與整合測試涵蓋。

use super::*;

fn asking(can_save: bool) -> Asking {
    let rules = SessionRules::default();
    let mut asking = Asking::new(rules, can_save);
    asking.shown = Some("a.test".to_string());
    asking
}

#[test]
fn only_ctrl_x_followed_by_a_known_key_answers() {
    for (reads, last) in [
        (vec![&b"\x18"[..], b"o"], Press::Allowed),
        (vec![&b"\x18o"[..]], Press::Allowed),
        (vec![&b"\x18"[..], b"d"], Press::Used),
        (vec![&b"o"[..]], Press::Pass),
        (vec![&b"\x18"[..], b"x"], Press::Pass),
        (vec![&b"\x18"[..], b"x", b"o"], Press::Pass),
        (vec![&b"\x18o\r"[..]], Press::Pass),
        (vec![&b"\x1b[200~\x18o\x1b[201~"[..]], Press::Pass),
        (vec![&b"\x18"[..], b"oops"], Press::Pass),
    ] {
        let mut asking = asking(true);
        let result = reads.iter().map(|bytes| asking.press(bytes)).last().unwrap();
        assert_eq!(result, last, "{reads:?}");
        let answered = matches!(reads.as_slice(), [b"\x18o"] | [b"\x18", b"o" | b"d"]);
        assert_eq!(asking.shown.is_none(), answered, "{reads:?}");
    }
}

#[test]
fn nothing_answers_while_the_question_is_not_fully_shown() {
    let mut asking = asking(true);
    asking.shown = None;
    assert_eq!(asking.press(b"\x18o"), Press::Pass);
}

#[test]
fn a_locked_sandbox_offers_no_permanent_answer() {
    let mut asking = asking(false);
    assert_eq!(asking.press(b"\x18y"), Press::Used);
    assert!(asking.shown.is_some(), "沒有回答");
    assert!(!keys(false).contains("always") && keys(true).contains("always"));
}
