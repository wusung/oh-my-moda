use super::*;
use crate::question_card::keys::Key;

fn single(qs: &[(&str, bool)]) -> Card {
    let questions = qs.iter().map(|(_, multi)| Question { options: 3, multi: *multi }).collect();
    Card::new(questions)
}

#[test]
fn single_number_chooses_and_submits() {
    let mut card = single(&[("db", false)]);
    assert_eq!(card.press(Key::Char('2')), Outcome::Continue); // 非自填列 Char 不選
    assert_eq!(card.press(Key::Digit(2)), Outcome::Submit);
    let c = card.chosen(0);
    assert_eq!(c.options, vec![1]);
    assert_eq!(c.text, None);
}

#[test]
fn single_enter_chooses_cursor_item() {
    let mut card = single(&[("db", false)]);
    card.press(Key::Down); // cursor -> 1 (SQLite)
    assert_eq!(card.press(Key::Enter), Outcome::Submit);
    assert_eq!(card.chosen(0).options, vec![1]);
}

#[test]
fn single_digit_out_of_range_ignored() {
    let mut card = single(&[("db", false)]);
    assert_eq!(card.press(Key::Digit(9)), Outcome::Continue);
    assert_eq!(card.chosen(0).options, Vec::<usize>::new());
}

#[test]
fn single_custom_fill_then_enter_submits() {
    let mut card = single(&[("db", false)]);
    card.press(Key::Digit(4)); // 移到自填列 (第4列)
    for c in "Postgres".chars() {
        card.press(Key::Char(c));
    }
    assert_eq!(card.press(Key::Enter), Outcome::Submit);
    assert_eq!(card.chosen(0).text, Some("Postgres".to_string()));
}

#[test]
fn single_custom_fill_empty_enter_noop() {
    let mut card = single(&[("db", false)]);
    card.press(Key::Digit(4));
    assert_eq!(card.press(Key::Enter), Outcome::Continue);
    assert_eq!(card.chosen(0).text, None);
}

#[test]
fn single_custom_fill_backspace_clears() {
    let mut card = single(&[("db", false)]);
    card.press(Key::Digit(4));
    card.press(Key::Char('a'));
    card.press(Key::Backspace);
    assert_eq!(card.chosen(0).text, None);
}

#[test]
fn multi_digit_toggles_cursor_stays() {
    let mut card = single(&[("feat", true)]);
    card.press(Key::Digit(1));
    assert!(card.entries[0].picked[0]);
    assert_eq!(card.entries[0].cursor, 0);
    card.press(Key::Digit(1));
    assert!(!card.entries[0].picked[0]);
}

#[test]
fn multi_space_toggles_cursor_item() {
    let mut card = single(&[("feat", true)]);
    card.press(Key::Down); // cursor 1
    assert_eq!(card.press(Key::Char(' ')), Outcome::Continue);
    assert!(card.entries[0].picked[1]);
}

#[test]
fn multi_enter_toggles_cursor_item() {
    let mut card = single(&[("feat", true)]);
    assert_eq!(card.press(Key::Enter), Outcome::Continue);
    assert!(card.entries[0].picked[0]);
}

#[test]
fn multi_custom_fill_marks_fill_and_toggles() {
    let mut card = single(&[("feat", true)]);
    card.press(Key::Char('x'));
    assert!(card.entries[0].picked[3]); // 自填列被勾選
    assert_eq!(card.entries[0].cursor, 3);
    assert_eq!(card.entries[0].text, "x");
}

#[test]
fn multi_submit_then_finishes() {
    let mut card = single(&[("feat", true)]);
    card.press(Key::Digit(1));
    card.press(Key::Digit(4)); // 移到自填列
    card.press(Key::Enter); // 移到 Submit 列
    card.press(Key::Enter); // 完成
    assert_eq!(card.press(Key::Enter), Outcome::Submit);
    let c = card.chosen(0);
    assert_eq!(c.options, vec![0]);
    assert_eq!(c.text, None);
}

#[test]
fn two_questions_second_after_first() {
    let mut card = Card::new(vec![
        Question { options: 3, multi: false },
        Question { options: 3, multi: true },
    ]);
    assert_eq!(card.press(Key::Digit(2)), Outcome::Continue);
    assert_eq!(card.tab, 1);
    assert_eq!(card.press(Key::Digit(3)), Outcome::Continue);
    assert!(card.entries[1].picked[2]);
}

#[test]
fn review_page_one_and_two() {
    let mut card = Card::new(vec![
        Question { options: 3, multi: false },
        Question { options: 3, multi: false },
    ]);
    card.press(Key::Digit(1)); // q0 完成 -> q1
    assert_eq!(card.tab, 1);
    card.press(Key::Digit(1)); // q1 完成 -> 審閱頁
    assert!(card.on_review());
    assert_eq!(card.press(Key::Digit(1)), Outcome::Submit);
}

#[test]
fn review_page_cancel() {
    let mut card = Card::new(vec![
        Question { options: 3, multi: false },
        Question { options: 3, multi: false },
    ]);
    card.press(Key::Digit(1));
    card.press(Key::Digit(1));
    assert!(card.on_review());
    assert_eq!(card.press(Key::Digit(2)), Outcome::Cancel);
}

#[test]
fn review_page_enter_submits() {
    let mut card = Card::new(vec![
        Question { options: 3, multi: false },
        Question { options: 3, multi: false },
    ]);
    card.press(Key::Digit(1));
    card.press(Key::Digit(1));
    assert_eq!(card.press(Key::Enter), Outcome::Submit);
}

#[test]
fn esc_cancels_anywhere() {
    let mut card = single(&[("db", false)]);
    assert_eq!(card.press(Key::Cancel), Outcome::Cancel);
}

#[test]
fn review_left_returns_to_last_question() {
    let mut card = Card::new(vec![
        Question { options: 3, multi: false },
        Question { options: 3, multi: false },
    ]);
    card.press(Key::Digit(1));
    card.press(Key::Digit(1));
    assert!(card.on_review());
    card.press(Key::Left);
    assert_eq!(card.tab, 1);
    assert!(!card.on_review());
}

#[test]
fn single_multi_right_goes_to_submit() {
    let mut card = single(&[("feat", true)]);
    card.press(Key::Right);
    assert_eq!(card.entries[0].cursor, 4); // options+1 = 4 (Submit 列)
}

#[test]
fn single_multi_right_does_not_apply_to_single() {
    let mut card = single(&[("db", false)]);
    let before = card.entries[0].cursor;
    card.press(Key::Right);
    assert_eq!(card.entries[0].cursor, before);
}
