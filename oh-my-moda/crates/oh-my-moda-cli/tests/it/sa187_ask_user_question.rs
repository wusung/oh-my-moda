//! SA-187（REQ-187）：`AskUserQuestion` 在 PTY 上的作答、中斷與提供範圍。
//! 作答內容以模型 stub 收到的工具結果判定；固定底部區與逐行輸出兩種畫面都測。
#![cfg(target_os = "linux")]

use crate::d182_support::tool_names;
use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

const UP: &str = "\x1b[A";
const DOWN: &str = "\x1b[B";
const RIGHT: &str = "\x1b[C";
const LEFT: &str = "\x1b[D";
/// 每次畫出提問都會出現的提示。
const HINT: &str = "esc to cancel";

fn question(text: &str, multi: bool, options: &[&str]) -> Value {
    let options: Vec<Value> = options.iter().map(|label| json!({"label": label, "description": format!("說明{label}")})).collect();
    json!({"question": text, "header": format!("標題{text}"), "multiSelect": multi, "options": options})
}

fn ask(id: &str, questions: &[Value]) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": id, "name": "AskUserQuestion", "input": {"questions": questions}})])
}

fn database() -> Value {
    question("資料庫？", false, &["Postgres", "SQLite"])
}

fn features() -> Value {
    question("功能？", true, &["登入", "匯出"])
}

/// 送出一則訊息，模型依序回覆 `replies`。
fn turn(sb: &Sandbox, size: Size, args: &[&str], replies: Vec<Reply>) -> (Tui, Arc<Stub>) {
    let (stub, port) = Stub::start(replies);
    let mut tui = Tui::start(sb, port, size, args);
    tui.send("go\r");
    (tui, stub)
}

/// 工具結果的文字與是否為錯誤。
fn answer(body: &Value, id: &str) -> (String, bool) {
    let (_, block) = blocks(body).into_iter().find(|(_, b)| b["tool_use_id"] == id).expect("工具結果");
    let content = &block["content"];
    let text = content.as_str().or_else(|| content[0]["text"].as_str()).expect("文字");
    (text.to_string(), block["is_error"] == true)
}

fn answered(pairs: &str) -> String {
    format!("Your questions have been answered: {pairs}. You can now continue with these answers in mind.")
}

/// 顯示 `questions`，依序送出 `keys`，檢查模型收到的結果。
#[track_caller]
fn check(questions: &[Value], keys: &[&str], expected: &str) {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = turn(&sb, size, &[], vec![ask("t1", questions)]);
        tui.wait_count(HINT, 1);
        keys.iter().for_each(|key| tui.send(key));
        let request = stub.request(2);
        assert_eq!(answer(&request, "t1"), (expected.to_string(), false), "{size:?} {keys:?}：\n{}", tui.screen());
        assert_complete(&request);
    }
}

#[test]
fn one_single_choice_question() {
    check(&[database()], &["2"], &answered(r#""資料庫？"="SQLite""#));
    check(&[database()], &[DOWN, UP, "\r"], &answered(r#""資料庫？"="Postgres""#));
}

/// 單選加多選，經審閱頁送出；回到前一題可以改答案。
#[test]
fn several_questions_are_reviewed_before_submitting() {
    let both = [database(), features()];
    check(&both, &["1", "1", "2", RIGHT, "1"], &answered(r#""資料庫？"="Postgres", "功能？"="登入, 匯出""#));
    check(&both, &["1", "1", LEFT, "2", RIGHT, "\r"], &answered(r#""資料庫？"="SQLite", "功能？"="登入""#));
    check(&both, &[RIGHT, RIGHT, "1"], "The user did not answer the questions.");
}

#[test]
fn own_words_are_sent_as_typed() {
    let expected = "The user answered: \"資料庫？\"=\"都不要，改用 檔案\". Read the answers carefully — they may request clarification, changes, or that you not proceed — and follow what they actually say.";
    check(&[database()], &["3", "都不要，改用 檔案", "\r"], expected);
    check(&[database()], &["\x1b[200~都不要，改用 檔案\x1b[201~", "\r"], expected);
}

/// 一次按鍵就中斷，不送出下一個請求；之後的回合正常。
#[test]
fn cancelling_interrupts_the_turn() {
    for (questions, keys) in [
        (vec![database()], vec![ESC]),
        (vec![database()], vec![CTRL_C]),
        (vec![database(), features()], vec![RIGHT, RIGHT, "2"]),
    ] {
        for size in [BAR, None] {
            let sb = Sandbox::new();
            let (mut tui, stub) = turn(&sb, size, &[], vec![ask("t1", &questions)]);
            tui.wait_count(HINT, 1);
            keys.iter().for_each(|key| tui.send(key));
            tui.wait_interrupted(1);
            std::thread::sleep(Duration::from_millis(500));
            assert_eq!(stub.received(), 1, "{size:?} {keys:?}：\n{}", tui.screen());
            tui.send("next\r");
            let next = stub.request(2);
            assert_eq!(count_text(&next, "next"), 1, "{next:#}");
            assert_complete(&next);
        }
    }
}

/// 連續提問：每次都從頭作答，前一次的選擇不留下。
#[test]
fn questions_can_be_asked_repeatedly() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let asked: Vec<Value> = ["一？", "二？", "三？"].iter().map(|q| question(q, false, &["甲", "乙"])).collect();
        let replies = asked.iter().enumerate().map(|(i, q)| ask(&format!("t{i}"), std::slice::from_ref(q))).collect();
        let (mut tui, stub) = turn(&sb, size, &[], replies);
        for (i, (keys, expected)) in [("2", r#""一？"="乙""#), ("\r", r#""二？"="甲""#), ("2", r#""三？"="乙""#)].into_iter().enumerate() {
            tui.wait_count(&format!("標題{}", ["一？", "二？", "三？"][i]), 1);
            tui.wait("提問", || tui.screen().contains(HINT));
            tui.send(keys);
            assert_eq!(answer(&stub.request(i + 2), &format!("t{i}")).0, answered(expected), "{size:?}：\n{}", tui.screen());
        }
    }
}

/// 參數錯誤時不顯示提問。對照：`one_single_choice_question`。
#[test]
fn invalid_questions_are_not_shown() {
    let sb = Sandbox::new();
    let (tui, stub) = turn(&sb, BAR, &[], vec![ask("t1", &[question("資料庫？", false, &["Postgres"])])]);
    let (text, is_error) = answer(&stub.request(2), "t1");
    assert!(is_error && text.contains("This call included a question with fewer than 2 options"), "{text}");
    assert_eq!(tui.count(HINT), 0, "{}", tui.screen());
}

/// Manual 模式直接提問，不先詢問權限；deny 規則仍然有效。
#[test]
fn permissions() {
    for denied in [false, true] {
        let sb = Sandbox::new();
        sb.settings(json!({"permissions": {"deny": if denied { vec!["AskUserQuestion"] } else { vec![] }}}));
        let (mut tui, stub) = turn(&sb, BAR, &["--permission-mode", "default"], vec![ask("t1", &[database()])]);
        if !denied {
            tui.wait_count(HINT, 1);
            assert!(!tui.screen().contains("1. Yes"), "{}", tui.screen());
            tui.send("1");
        }
        let (text, is_error) = answer(&stub.request(2), "t1");
        assert_eq!((text == answered(r#""資料庫？"="Postgres""#), is_error), (!denied, denied), "{text}");
        assert_eq!(tui.count(HINT) == 0, denied, "{}", tui.screen());
    }
}

/// `PreToolUse` 的 matcher 認得這個名稱。對照：別的名稱不執行。
#[test]
fn hooks_match_the_tool_name() {
    for (matcher, runs) in [("AskUserQuestion", true), ("Bash", false)] {
        let sb = Sandbox::new();
        let hook = json!({"type": "command", "command": format!("cat > '{}'", sb.path("proj/seen").display())});
        sb.settings(json!({"hooks": {"PreToolUse": [{"matcher": matcher, "hooks": [hook]}]}}));
        let (mut tui, stub) = turn(&sb, BAR, &[], vec![ask("t1", &[database()])]);
        tui.wait_count(HINT, 1);
        tui.send("1");
        stub.request(2);
        assert_eq!(sb.ran("seen"), runs, "{matcher}");
        if runs {
            let seen: Value = serde_json::from_slice(&std::fs::read(sb.path("proj/seen")).unwrap()).unwrap();
            assert_eq!((&seen["tool_name"], &seen["tool_input"]["questions"][0]["question"]), (&json!("AskUserQuestion"), &json!("資料庫？")));
        }
    }
}

/// `-p` 不提供這個工具，模型硬呼叫時收到錯誤。對照：互動模式有提供。
#[test]
fn print_mode_does_not_offer_it() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![ask("t1", &[database()])]);
    assert!(sb.print(port, &["-p", "go"], &[]));
    assert!(!tool_names(&stub.request(1)).contains(&"AskUserQuestion".to_string()));
    let (text, is_error) = answer(&stub.request(2), "t1");
    assert!(is_error && text.contains("No such tool available: AskUserQuestion"), "{text}");

    let (_tui, stub) = turn(&sb, BAR, &[], vec![]);
    assert!(tool_names(&stub.request(1)).contains(&"AskUserQuestion".to_string()));
}
