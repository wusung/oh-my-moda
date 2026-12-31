use super::super::input::parse;
use super::*;
use oh_my_moda_ui::question_card::{Key, Question};
use serde_json::{json, Value};

const WIDE: (usize, usize) = (100, 40);

fn db() -> Value {
    json!({"question": "要用哪個資料庫？", "header": "資料庫", "options": [
        {"label": "Postgres", "description": "說明Postgres"}, {"label": "SQLite", "description": "說明SQLite"}]})
}

fn features() -> Value {
    json!({"question": "要開哪些功能？", "header": "功能", "multiSelect": true, "options": [
        {"label": "登入", "description": "說明登入"}, {"label": "匯出", "description": ""}]})
}

fn show(questions: &[Value], keys: &[Key], (width, height): (usize, usize)) -> Vec<String> {
    let input = parse(&json!({ "questions": questions })).unwrap();
    let asked = input.questions.iter().map(|q| Question { options: q.options.len(), multi: q.multi });
    let mut card = Card::new(asked.collect());
    keys.iter().for_each(|k| drop(card.press(k.clone())));
    rows(&input, &card, width, height)
}

fn plain(rows: &[String]) -> Vec<String> {
    rows.iter().map(|r| r.replace("\x1b[7m", "").replace("\x1b[27m", "")).collect()
}

fn typed(text: &str) -> Vec<Key> {
    text.chars().map(Key::Char).collect()
}

#[test]
fn one_single_choice_question() {
    assert_eq!(show(&[db()], &[Key::Down], WIDE), [
        "  Ask · 資料庫",
        "  要用哪個資料庫？",
        "    1. Postgres",
        "       說明Postgres",
        "  ❯ 2. SQLite",
        "       說明SQLite",
        "    3. Type something else",
        "  ↑/↓ to navigate · enter to select · esc to cancel",
    ]);
}

#[test]
fn one_multiple_choice_question() {
    assert_eq!(show(&[features()], &[Key::Char('1'), Key::Up], WIDE), [
        "  Ask · 功能",
        "  要開哪些功能？",
        "    1. [✔] 登入",
        "           說明登入",
        "    2. [ ] 匯出",
        "    3. [ ] Type something else",
        "  ❯    Submit",
        "  ↑/↓ to navigate · enter to confirm · esc to cancel",
    ]);
    let hint = |keys: &[Key]| show(&[features()], keys, WIDE).pop().unwrap();
    assert_eq!(hint(&[]), "  ↑/↓ to navigate · space to toggle · esc to cancel");
}

#[test]
fn several_questions_have_tabs() {
    let rows = show(&[db(), features()], &[Key::Char('2')], WIDE);
    assert_eq!(rows[0], "  Ask  資料庫 ✔   \x1b[7m功能\x1b[27m   Submit");
    assert_eq!(rows[rows.len() - 2], "       Next");
    assert_eq!(rows[rows.len() - 1], "  ↑/↓ to navigate · ←/→ to switch · space to toggle · esc to cancel");
    // 回到已答的題目：選定的項目有記號。
    let rows = show(&[db(), features()], &[Key::Char('2'), Key::Left], WIDE);
    assert_eq!(rows[4], "  ❯ 2. SQLite ✔");
}

#[test]
fn review_page_lists_the_answers() {
    assert_eq!(show(&[db(), features()], &[Key::Char('2'), Key::Right, Key::Down], WIDE), [
        "  Ask  資料庫 ✔   功能   \x1b[7mSubmit\x1b[27m",
        "  資料庫:  SQLite",
        "  功能:    Not answered",
        "    1. Submit answers",
        "  ❯ 2. Cancel",
        "  ↑/↓ to navigate · ←/→ to switch · enter to select · esc to cancel",
    ]);
    let keys = [vec![Key::Right, Key::Char('1')], typed("自填"), vec![Key::Enter, Key::Enter]].concat();
    assert_eq!(show(&[db(), features()], &keys, WIDE)[2], "  功能:    登入, 自填");
}

#[test]
fn own_text_shows_the_caret() {
    let other = |keys: &[Key]| {
        let rows = show(&[db()], keys, WIDE);
        (rows[rows.len() - 2].clone(), rows[rows.len() - 1].clone())
    };
    let submit = "  ↑/↓ to navigate · enter to submit · esc to cancel".to_string();
    assert_eq!(other(&typed("3")), ("  ❯ 3. \x1b[7mT\x1b[27mype something else".into(), submit.clone()));
    let mut keys = typed("3自填ab");
    assert_eq!(other(&keys), ("  ❯ 3. 自填ab\x1b[7m \x1b[27m".into(), submit.clone()));
    keys.extend([Key::Left, Key::Left, Key::Left]);
    assert_eq!(other(&keys), ("  ❯ 3. 自\x1b[7m填\x1b[27mab ".into(), submit));
    // 離開自填列後文字還在，沒有游標。
    keys.push(Key::Up);
    assert_eq!(other(&keys).0, "    3. 自填ab");
}

#[test]
fn the_caret_is_found_on_a_folded_row() {
    let rows = show(&[db()], &typed("3abcdefghijklmnopqrstuvwxyz"), (20, 40));
    let other: Vec<&String> = rows.iter().rev().skip(1).take(3).collect();
    assert_eq!(other, ["       tuvwxyz\x1b[7m \x1b[27m", "       jklmnopqrs", "  ❯ 3. abcdefghi"]);
}

/// 模型的文字不能送出控制碼，也不能多出看似選項或提示的列。
#[test]
fn text_from_the_model_is_contained() {
    let hostile = json!({"question": "真的？\n  ❯ 1. Yes\x1b[31m", "header": "標\n題\x1b]0;x\x07", "options": [
        {"label": "a\n  2. b", "description": "c\n\x1b[2Jd"}, {"label": "e\u{202e}f", "description": "g"}]});
    let rows = show(&[hostile], &[], WIDE);
    assert_eq!(rows[..7], [
        "  Ask · 標 題\\x1b]0;x\\x07",
        "  │ 真的？",
        "  │   ❯ 1. Yes\\x1b[31m",
        "  ❯ 1. a   2. b",
        "       c \\x1b[2Jd",
        "    2. e\\u{202e}f",
        "       g",
    ]);
}

#[test]
fn no_row_is_wider_than_the_terminal() {
    let long = "很長的中文說明 with words 😀".repeat(6);
    let question = |multi: bool| json!({"question": long, "header": long, "multiSelect": multi, "options": [
        {"label": long, "description": long}, {"label": "b", "description": "c"}]});
    let mut second = question(true);
    second["question"] = json!(format!("{long}2"));
    let keys = [vec![Key::Char('1')], typed(&long), vec![Key::Enter, Key::Enter]].concat();
    for width in [20, 40, 80] {
        for taken in 0..=keys.len() {
            for asked in [vec![question(false)], vec![question(true)], vec![question(false), second.clone()]] {
                for row in plain(&show(&asked, &keys[..taken], (width, 400))) {
                    assert!(columns(&row) <= width, "{width}: {row:?}");
                }
            }
        }
    }
}

#[test]
fn a_short_terminal_keeps_the_cursor_title_and_hint() {
    let full = show(&[features()], &[], WIDE);
    for (downs, cursor) in ["  ❯ 1. ", "  ❯ 2. ", "  ❯ 3. ", "  ❯    Submit"].iter().enumerate() {
        let keys = vec![Key::Down; downs];
        let rows = show(&[features()], &keys, (100, 10));
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0], full[0]);
        assert!(rows.iter().any(|r| r.starts_with(cursor)), "{downs}: {rows:?}");
        assert!(rows[5].starts_with("  ↑/↓ to navigate"));
    }
    // 對照：放得下時全部顯示。
    assert_eq!(show(&[features()], &[], (100, 16)), full);
    assert_eq!(full.len(), 8);
}
