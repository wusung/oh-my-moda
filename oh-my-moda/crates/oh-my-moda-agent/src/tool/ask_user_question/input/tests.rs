//! input.rs 的單元測試。

use super::super::input::parse;
use serde_json::json;

fn base() -> serde_json::Value {
    json!({
        "questions": [{
            "question": "要用哪個資料庫？",
            "header": "資料庫",
            "options": [
                {"label": "Postgres", "description": "說明Postgres"},
                {"label": "SQLite", "description": "說明SQLite"}
            ],
            "multiSelect": false
        }]
    })
}

#[test]
fn single_question_passes() {
    let input = parse(&base()).unwrap();
    assert_eq!(input.questions.len(), 1);
    assert_eq!(input.questions[0].question, "要用哪個資料庫？");
    assert_eq!(input.questions[0].header, "資料庫");
    assert_eq!(input.questions[0].options.len(), 2);
    assert_eq!(input.questions[0].options[0].label, "Postgres");
    assert_eq!(input.questions[0].options[0].description, "說明Postgres");
    assert!(!input.questions[0].multi);
}

#[test]
fn multi_select_passes() {
    let mut args = base();
    args["questions"][0]["multiSelect"] = json!(true);
    args["questions"][0]["options"] = json!([
        {"label": "登入", "description": "說明登入"},
        {"label": "搜尋", "description": "說明搜尋"},
        {"label": "匯出", "description": "說明匯出"},
        {"label": "刪除", "description": "說明刪除"}
    ]);
    let input = parse(&args).unwrap();
    assert!(input.questions[0].multi);
    assert_eq!(input.questions[0].options.len(), 4);
}

#[test]
fn multi_select_omitted_defaults_false() {
    let mut args = base();
    args["questions"][0].as_object_mut().unwrap().remove("multiSelect");
    let input = parse(&args).unwrap();
    assert!(!input.questions[0].multi);
}

#[test]
fn four_questions_passes() {
    let args = json!({
        "questions": [
            {"question": "Q1?", "header": "H1", "options": [{"label": "A", "description": "d"}, {"label": "B", "description": "d"}]},
            {"question": "Q2?", "header": "H2", "options": [{"label": "A", "description": "d"}, {"label": "B", "description": "d"}]},
            {"question": "Q3?", "header": "H3", "options": [{"label": "A", "description": "d"}, {"label": "B", "description": "d"}]},
            {"question": "Q4?", "header": "H4", "options": [{"label": "A", "description": "d"}, {"label": "B", "description": "d"}]},
        ]
    });
    let input = parse(&args).unwrap();
    assert_eq!(input.questions.len(), 4);
}

#[test]
fn questions_missing() {
    assert_eq!(parse(&json!({})).unwrap_err(), "questions: required");
}

#[test]
fn questions_not_array() {
    assert_eq!(
        parse(&json!({"questions": "not array"})).unwrap_err(),
        "questions: expected array"
    );
}

#[test]
fn questions_empty() {
    assert_eq!(
        parse(&json!({"questions": []})).unwrap_err(),
        "questions: expected 1 to 4 items, got 0"
    );
}

#[test]
fn questions_five() {
    assert_eq!(
        parse(&json!({"questions": [1, 2, 3, 4, 5]})).unwrap_err(),
        "questions: expected 1 to 4 items, got 5"
    );
}

#[test]
fn question_not_string() {
    let mut args = base();
    args["questions"][0]["question"] = json!(123);
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].question: expected string"
    );
}

#[test]
fn question_blank() {
    let mut args = base();
    args["questions"][0]["question"] = json!("   ");
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].question: must not be blank"
    );
}

#[test]
fn question_blank_has_valid_counterpart() {
    let mut args = base();
    args["questions"][0]["question"] = json!("要用哪個資料庫？");
    assert!(parse(&args).is_ok());
}

#[test]
fn header_not_string() {
    let mut args = base();
    args["questions"][0]["header"] = json!(123);
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].header: expected string"
    );
}

#[test]
fn header_blank_accepted() {
    let mut args = base();
    args["questions"][0]["header"] = json!("   ");
    let input = parse(&args).unwrap();
    assert_eq!(input.questions[0].header, "   ");
}

#[test]
fn options_too_few_uses_bad1() {
    let mut args = base();
    args["questions"][0]["options"] = json!([{"label": "A", "description": "d"}]);
    assert_eq!(parse(&args).unwrap_err(), bad1_text());
}

#[test]
fn options_too_few_has_valid_counterpart() {
    let mut args = base();
    args["questions"][0]["options"] = json!([
        {"label": "A", "description": "d"},
        {"label": "B", "description": "d"}
    ]);
    assert!(parse(&args).is_ok());
}

#[test]
fn options_too_many() {
    let mut args = base();
    args["questions"][0]["options"] = json!([
        {"label": "A", "description": "d"},
        {"label": "B", "description": "d"},
        {"label": "C", "description": "d"},
        {"label": "D", "description": "d"},
        {"label": "E", "description": "d"}
    ]);
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].options: expected 2 to 4 items, got 5"
    );
}

#[test]
fn options_too_many_has_valid_counterpart() {
    let mut args = base();
    args["questions"][0]["options"] = json!([
        {"label": "A", "description": "d"},
        {"label": "B", "description": "d"},
        {"label": "C", "description": "d"},
        {"label": "D", "description": "d"}
    ]);
    assert!(parse(&args).is_ok());
}

#[test]
fn options_not_array() {
    let mut args = base();
    args["questions"][0]["options"] = json!("not array");
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].options: expected array"
    );
}

#[test]
fn option_label_not_string() {
    let mut args = base();
    args["questions"][0]["options"][0]["label"] = json!(123);
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].options[0].label: expected string"
    );
}

#[test]
fn option_label_blank() {
    let mut args = base();
    args["questions"][0]["options"][0]["label"] = json!("   ");
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].options[0].label: must not be blank"
    );
}

#[test]
fn option_label_blank_has_valid_counterpart() {
    let mut args = base();
    args["questions"][0]["options"][0]["label"] = json!("A");
    assert!(parse(&args).is_ok());
}

#[test]
fn option_description_not_string() {
    let mut args = base();
    args["questions"][0]["options"][0]["description"] = json!(123);
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].options[0].description: expected string"
    );
}

#[test]
fn option_description_blank_accepted() {
    let mut args = base();
    args["questions"][0]["options"][0]["description"] = json!("   ");
    let input = parse(&args).unwrap();
    assert_eq!(input.questions[0].options[0].description, "   ");
}

#[test]
fn multi_select_not_boolean() {
    let mut args = base();
    args["questions"][0]["multiSelect"] = json!("yes");
    assert_eq!(
        parse(&args).unwrap_err(),
        "questions[0].multiSelect: expected boolean"
    );
}

#[test]
fn multi_select_null_is_false() {
    let mut args = base();
    args["questions"][0]["multiSelect"] = json!(null);
    let input = parse(&args).unwrap();
    assert!(!input.questions[0].multi);
}

#[test]
fn multi_select_true() {
    let mut args = base();
    args["questions"][0]["multiSelect"] = json!(true);
    let input = parse(&args).unwrap();
    assert!(input.questions[0].multi);
}

#[test]
fn duplicate_questions() {
    let args = json!({
        "questions": [
            {"question": "Same?", "header": "H1", "options": [{"label": "A", "description": "d"}, {"label": "B", "description": "d"}]},
            {"question": "Same?", "header": "H2", "options": [{"label": "A", "description": "d"}, {"label": "B", "description": "d"}]}
        ]
    });
    assert_eq!(
        parse(&args).unwrap_err(),
        "Question texts must be unique, option labels must be unique within each question"
    );
}

#[test]
fn duplicate_labels() {
    let args = json!({
        "questions": [{
            "question": "Q?",
            "header": "H",
            "options": [
                {"label": "A", "description": "d1"},
                {"label": "A", "description": "d2"}
            ]
        }]
    });
    assert_eq!(
        parse(&args).unwrap_err(),
        "Question texts must be unique, option labels must be unique within each question"
    );
}

#[test]
fn duplicate_labels_has_valid_counterpart() {
    let args = json!({
        "questions": [{
            "question": "Q?",
            "header": "H",
            "options": [
                {"label": "A", "description": "d1"},
                {"label": "B", "description": "d2"}
            ]
        }]
    });
    assert!(parse(&args).is_ok());
}

fn bad1_text() -> String {
    "This call included a question with fewer than 2 options, so it was rejected and the person never saw it. A question with a single option has no decision in it. Do not retry this call and do not invent a filler second option. Instead, state the one path you were going to offer as the approach you are taking, then continue with the task. If this call also contained questions with 2 to 4 options (each with distinct labels), you may re-ask those questions alone in a new call. Ask a question only when the person has at least two genuinely distinct choices."
        .to_string()
}
