use super::*;

const SINGLE: Question = Question { options: 3, multi: false };
const MULTI: Question = Question { options: 3, multi: true };
const OTHER: usize = 3;
const SUBMIT: usize = 4;

fn card(questions: &[Question]) -> Card {
    Card::new(questions.to_vec())
}

fn typed(card: &mut Card, text: &str) -> Outcome {
    text.chars().map(|c| card.press(Key::Char(c))).last().unwrap()
}

fn press(card: &mut Card, keys: &[Key]) -> Outcome {
    keys.iter().map(|k| card.press(k.clone())).last().unwrap()
}

fn answer(options: &[usize], text: Option<&str>) -> Chosen {
    Chosen { options: options.to_vec(), text: text.map(str::to_string) }
}

#[test]
fn up_and_down_wrap_around() {
    for (question, last) in [(SINGLE, OTHER), (MULTI, SUBMIT)] {
        let mut c = card(&[question]);
        press(&mut c, &[Key::Up]);
        assert_eq!(c.entries[0].cursor, last);
        press(&mut c, &[Key::Down]);
        assert_eq!(c.entries[0].cursor, 0);
    }
}

#[test]
fn single_enter_or_digit_picks_and_submits() {
    let mut c = card(&[SINGLE]);
    assert_eq!(press(&mut c, &[Key::Down, Key::Enter]), Outcome::Submit);
    assert_eq!(c.chosen(0), answer(&[1], None));
    let mut c = card(&[SINGLE]);
    assert_eq!(typed(&mut c, "3"), Outcome::Submit);
    assert_eq!(c.chosen(0), answer(&[2], None));
}

#[test]
fn single_other_digit_only_moves_there() {
    let mut c = card(&[SINGLE]);
    assert_eq!(typed(&mut c, "4"), Outcome::Continue);
    assert_eq!((c.entries[0].cursor, c.entries[0].text.as_str()), (OTHER, ""));
    // 已在自填列時，數字是文字。
    typed(&mut c, "42");
    assert_eq!(c.entries[0].text, "42");
}

#[test]
fn single_other_needs_text() {
    let mut c = card(&[SINGLE]);
    typed(&mut c, "4 ");
    assert_eq!(press(&mut c, &[Key::Enter]), Outcome::Continue);
    assert_eq!(c.chosen(0), answer(&[], None));
    typed(&mut c, "自填 ");
    assert_eq!(press(&mut c, &[Key::Enter]), Outcome::Submit);
    assert_eq!(c.chosen(0), answer(&[], Some("自填")));
}

#[test]
fn single_answers_replace_each_other() {
    let mut c = card(&[SINGLE, SINGLE]);
    typed(&mut c, "x");
    press(&mut c, &[Key::Enter]);
    c.tab = 0;
    press(&mut c, &[Key::Up, Key::Enter]);
    assert_eq!(c.chosen(0), answer(&[2], None));
    c.tab = 0;
    typed(&mut c, "y");
    // 還沒按 Enter，答案不變。
    assert_eq!(c.chosen(0), answer(&[2], None));
    press(&mut c, &[Key::Enter]);
    assert_eq!(c.chosen(0), answer(&[], Some("y")));
}

#[test]
fn multi_digits_toggle_without_moving() {
    let mut c = card(&[MULTI]);
    assert_eq!(typed(&mut c, "134"), Outcome::Continue);
    assert_eq!(c.entries[0].picked, [true, false, true, true]);
    assert_eq!(c.entries[0].cursor, 0);
    typed(&mut c, "14");
    assert_eq!(c.entries[0].picked, [false, false, true, false]);
}

#[test]
fn multi_space_and_enter_toggle_the_current_option() {
    for key in [Key::Char(' '), Key::Enter] {
        let mut c = card(&[MULTI]);
        assert_eq!(press(&mut c, &[Key::Down, key.clone()]), Outcome::Continue);
        assert_eq!(c.entries[0].picked, [false, true, false, false]);
        press(&mut c, &[key]);
        assert_eq!(c.entries[0].picked, [false; 4]);
    }
}

#[test]
fn multi_other_then_submit() {
    let mut c = card(&[MULTI]);
    typed(&mut c, "2自 填");
    assert_eq!((c.entries[0].cursor, c.entries[0].picked[OTHER]), (OTHER, true));
    assert_eq!(press(&mut c, &[Key::Enter]), Outcome::Continue);
    assert_eq!(c.entries[0].cursor, SUBMIT);
    assert_eq!(press(&mut c, &[Key::Enter]), Outcome::Submit);
    assert_eq!(c.chosen(0), answer(&[1], Some("自 填")));
}

#[test]
fn multi_unchecked_or_blank_other_is_not_an_answer() {
    let mut c = card(&[MULTI]);
    typed(&mut c, "x");
    press(&mut c, &[Key::Up]);
    typed(&mut c, "4");
    assert_eq!(c.chosen(0), answer(&[], None));
    typed(&mut c, "4");
    assert_eq!(c.chosen(0), answer(&[], Some("x")));
    let mut c = card(&[MULTI]);
    typed(&mut c, "4");
    assert_eq!(c.chosen(0), answer(&[], None));
}

#[test]
fn typing_or_pasting_elsewhere_goes_to_other() {
    for question in [SINGLE, MULTI] {
        for key in [Key::Char('字'), Key::Paste("字".to_string())] {
            let mut c = card(&[question]);
            assert_eq!(press(&mut c, &[key]), Outcome::Continue);
            let entry = &c.entries[0];
            assert_eq!((entry.cursor, entry.text.as_str(), entry.picked[OTHER]), (OTHER, "字", question.multi));
        }
    }
}

#[test]
fn text_is_edited_at_the_caret() {
    let mut c = card(&[SINGLE]);
    typed(&mut c, "4甲乙丙");
    press(&mut c, &[Key::Left, Key::Char('1'), Key::Paste("貼上".to_string())]);
    assert_eq!(c.entries[0].text, "甲乙1貼上丙");
    press(&mut c, &[Key::Backspace, Key::Backspace, Key::Backspace, Key::Backspace]);
    assert_eq!((c.entries[0].text.as_str(), c.entries[0].caret), ("甲丙", 1));
    press(&mut c, &[Key::Left, Key::Left, Key::Backspace]);
    assert_eq!((c.entries[0].text.as_str(), c.entries[0].caret), ("甲丙", 0));
    press(&mut c, &[Key::Right, Key::Right, Key::Right]);
    assert_eq!(c.entries[0].caret, 2);
}

#[test]
fn backspace_outside_other_keeps_the_text() {
    let mut c = card(&[SINGLE]);
    typed(&mut c, "ab");
    press(&mut c, &[Key::Up, Key::Backspace]);
    assert_eq!(c.entries[0].text, "ab");
    press(&mut c, &[Key::Down, Key::Backspace]);
    assert_eq!(c.entries[0].text, "a");
}

#[test]
fn left_and_right_switch_tabs_and_stop_at_the_ends() {
    let mut c = card(&[SINGLE, MULTI]);
    press(&mut c, &[Key::Left]);
    assert_eq!(c.tab, 0);
    press(&mut c, &[Key::Right]);
    assert_eq!(c.tab, 1);
    press(&mut c, &[Key::Right, Key::Right]);
    assert_eq!((c.tab, c.on_review()), (2, true));
    press(&mut c, &[Key::Left]);
    assert_eq!(c.tab, 1);
}

#[test]
fn other_row_switches_tabs_only_while_empty() {
    let mut c = card(&[SINGLE, SINGLE]);
    typed(&mut c, "4");
    press(&mut c, &[Key::Right]);
    assert_eq!(c.tab, 1);
    let mut c = card(&[SINGLE, SINGLE]);
    typed(&mut c, "4x");
    press(&mut c, &[Key::Right]);
    assert_eq!(c.tab, 0);
}

#[test]
fn right_reaches_submit_only_for_a_lone_multi_question() {
    let mut c = card(&[MULTI]);
    press(&mut c, &[Key::Left]);
    assert_eq!(c.entries[0].cursor, 0);
    press(&mut c, &[Key::Right]);
    assert_eq!(c.entries[0].cursor, SUBMIT);
    let mut c = card(&[SINGLE]);
    press(&mut c, &[Key::Right]);
    assert_eq!((c.tab, c.entries[0].cursor), (0, 0));
}

#[test]
fn every_question_leads_to_the_review_page() {
    let mut c = card(&[SINGLE, MULTI]);
    assert_eq!(typed(&mut c, "2"), Outcome::Continue);
    assert_eq!(c.tab, 1);
    typed(&mut c, "1");
    // Next 列：最後一題之後是審閱頁，不直接送出。
    assert_eq!(press(&mut c, &[Key::Up, Key::Enter]), Outcome::Continue);
    assert!(c.on_review());
    assert_eq!(press(&mut c, &[Key::Enter]), Outcome::Submit);
    assert_eq!((c.chosen(0), c.chosen(1)), (answer(&[1], None), answer(&[0], None)));
}

#[test]
fn going_back_shows_and_changes_the_answer() {
    let mut c = card(&[SINGLE, SINGLE]);
    typed(&mut c, "2");
    press(&mut c, &[Key::Left]);
    assert_eq!((c.tab, c.entries[0].cursor), (0, 1));
    typed(&mut c, "1");
    assert_eq!((c.tab, c.chosen(0)), (1, answer(&[0], None)));
}

#[test]
fn review_page_submits_or_cancels() {
    for (keys, expected) in [
        (vec![Key::Char('1')], Outcome::Submit),
        (vec![Key::Char('2')], Outcome::Cancel),
        (vec![Key::Enter], Outcome::Submit),
        (vec![Key::Down, Key::Enter], Outcome::Cancel),
        (vec![Key::Up, Key::Enter], Outcome::Cancel),
        (vec![Key::Down, Key::Down, Key::Enter], Outcome::Submit),
        (vec![Key::Char('3')], Outcome::Continue),
    ] {
        let mut c = card(&[SINGLE, SINGLE]);
        press(&mut c, &[Key::Right, Key::Right]);
        assert_eq!(press(&mut c, &keys), expected, "{keys:?}");
    }
}

#[test]
fn cancel_works_everywhere_and_other_keys_do_nothing() {
    for tab in 0..3 {
        let mut c = card(&[SINGLE, MULTI]);
        c.tab = tab;
        let before = c.clone();
        assert_eq!(c.press(Key::Other), Outcome::Continue);
        assert_eq!(c, before);
        assert_eq!(c.press(Key::Cancel), Outcome::Cancel);
    }
}
