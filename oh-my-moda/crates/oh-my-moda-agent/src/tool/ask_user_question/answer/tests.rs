//! answer.rs 的單元測試。

use oh_my_moda_ui::question_card::{Card, Key, Question};
use serde_json::json;
use super::super::answer::text;
use super::super::input::parse;
use super::super::input::Input;

fn single() -> (super::super::input::Input, Card) {
    let input = parse(&json!({
        "questions": [{
            "question": "要用哪個資料庫？",
            "header": "資料庫",
            "options": [
                {"label": "Postgres", "description": "d"},
                {"label": "SQLite", "description": "d"}
            ],
            "multiSelect": false
        }]
    })).unwrap();
    let mut card = Card::new(vec![Question { options: 2, multi: false }]);
    card.press(Key::Down);
    card.press(Key::Enter);
    (input, card)
}

#[test]
fn all_options_single() {
    let (input, card) = single();
    assert_eq!(
        text(&input, &card),
        "Your questions have been answered: \"要用哪個資料庫？\"=\"SQLite\". You can now continue with these answers in mind."
    );
}

#[test]
fn all_options_multi() {
    let input = parse(&json!({
        "questions": [{
            "question": "要開哪些功能？",
            "header": "功能",
            "options": [
                {"label": "登入", "description": "d1"},
                {"label": "搜尋", "description": "d2"}
            ],
            "multiSelect": true
        }]
    })).unwrap();
    let mut card = Card::new(vec![Question { options: 2, multi: true }]);
    card.press(Key::Char('1')); // toggle 登入
    card.press(Key::Right);   // 多選：→ 移到 Submit 列
    card.press(Key::Enter);   // Submit 列：完成這一題
    assert_eq!(
        text(&input, &card),
        "Your questions have been answered: \"要開哪些功能？\"=\"登入\". You can now continue with these answers in mind."
    );
}

#[test]
fn multi_two_options() {
    let input = parse(&json!({
        "questions": [{
            "question": "要開哪些功能？",
            "header": "功能",
            "options": [
                {"label": "登入", "description": "d1"},
                {"label": "搜尋", "description": "d2"}
            ],
            "multiSelect": true
        }]
    })).unwrap();
    let mut card = Card::new(vec![Question { options: 2, multi: true }]);
    card.press(Key::Char('1')); // toggle 登入
    card.press(Key::Char('2')); // toggle 搜尋
    card.press(Key::Right);   // 移到 Submit 列
    card.press(Key::Enter);   // 完成這一題
    assert_eq!(
        text(&input, &card),
        "Your questions have been answered: \"要開哪些功能？\"=\"登入, 搜尋\". You can now continue with these answers in mind."
    );
}

#[test]
fn with_fill() {
    let input = parse(&json!({
        "questions": [{
            "question": "要用哪個資料庫？",
            "header": "資料庫",
            "options": [
                {"label": "Postgres", "description": "d"},
                {"label": "SQLite", "description": "d"}
            ],
            "multiSelect": false
        }]
    })).unwrap();
    let mut card = Card::new(vec![Question { options: 2, multi: false }]);
    card.press(Key::Char('a')); // 移到自填列並輸入
    card.press(Key::Enter);     // 文字非空白：完成這一題
    assert_eq!(
        text(&input, &card),
        "The user answered: \"要用哪個資料庫？\"=\"a\". Read the answers carefully — they may request clarification, changes, or that you not proceed — and follow what they actually say."
    );
}

#[test]
fn multi_with_fill() {
    let input = parse(&json!({
        "questions": [{
            "question": "要開哪些功能？",
            "header": "功能",
            "options": [
                {"label": "登入", "description": "d1"},
                {"label": "搜尋", "description": "d2"}
            ],
            "multiSelect": true
        }]
    })).unwrap();
    let mut card = Card::new(vec![Question { options: 2, multi: true }]);
    card.press(Key::Char('1')); // toggle 登入
    card.press(Key::Char('a')); // 非選項列：移到自填列並輸入，同時勾選自填
    card.press(Key::Right);   // 自填列有文字：移動文字游標，不換列
    card.press(Key::Enter);   // 自填列：移到 Submit 列
    card.press(Key::Enter);   // Submit 列：完成這一題
    assert_eq!(
        text(&input, &card),
        "The user answered: \"要開哪些功能？\"=\"登入, a\". Read the answers carefully — they may request clarification, changes, or that you not proceed — and follow what they actually say."
    );
}

#[test]
fn two_questions() {
    let input = parse(&json!({
        "questions": [
            {"question": "要用哪個資料庫？", "header": "資料庫", "options": [{"label": "Postgres", "description": "d"}, {"label": "SQLite", "description": "d"}, {"label": "MySQL", "description": "d"}], "multiSelect": false},
            {"question": "要開哪些功能？", "header": "功能", "options": [{"label": "登入", "description": "d"}, {"label": "搜尋", "description": "d"}], "multiSelect": true}
        ]
    })).unwrap();
    let mut card = Card::new(vec![
        Question { options: 3, multi: false },
        Question { options: 2, multi: true },
    ]);
    card.press(Key::Down); // 第 0 題游標到 SQLite
    card.press(Key::Enter); // 完成第 0 題，進審閱頁
    card.press(Key::Char('1')); // 第 1 題 toggle 登入
    card.press(Key::Right); // 移到 Submit 列
    card.press(Key::Enter); // 完成第 1 題，進審閱頁
    assert_eq!(
        text(&input, &card),
        "Your questions have been answered: \"要用哪個資料庫？\"=\"SQLite\", \"要開哪些功能？\"=\"登入\". You can now continue with these answers in mind."
    );
}

#[test]
fn none_answered() {
    let input = parse(&json!({
        "questions": [{
            "question": "要用哪個資料庫？",
            "header": "資料庫",
            "options": [
                {"label": "Postgres", "description": "d"},
                {"label": "SQLite", "description": "d"}
            ],
            "multiSelect": false
        }]
    })).unwrap();
    let card = Card::new(vec![Question { options: 2, multi: false }]);
    assert_eq!(
        text(&input, &card),
        "The user did not answer the questions."
    );
}
