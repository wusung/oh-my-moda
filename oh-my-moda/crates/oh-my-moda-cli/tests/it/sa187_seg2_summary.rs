//! SA-187 第 2 段：作答後在畫面留下摘要，取代工具標頭與原始結果。固定底部區與逐行輸出都測。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};

const HINT: &str = "esc to cancel";
const RIGHT: &str = "\x1b[C";

fn question(text: &str, options: &[&str]) -> Value {
    let options: Vec<Value> = options.iter().map(|label| json!({"label": label, "description": "說明"})).collect();
    json!({"question": text, "header": "標題", "multiSelect": false, "options": options})
}

fn database() -> Value {
    question("資料庫？", &["Postgres", "SQLite"])
}

fn language() -> Value {
    question("語言\n版本？", &["Rust", "Go"])
}

fn call(name: &str, input: Value) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": "t1", "name": name, "input": input})])
}

/// 提問後依序送出 `keys`，回傳結束後的輸出（含捲出畫面的部分）。
fn run(size: Size, questions: &[Value], keys: &[&str], done: &str) -> String {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![call("AskUserQuestion", json!({"questions": questions})), Reply::Json(vec![text("FINISHED")])]);
    let mut tui = Tui::start(&sb, port, size, &[]);
    tui.send("go\r");
    tui.wait_count(HINT, 1);
    keys.iter().for_each(|key| tui.send(key));
    tui.wait_count(done, 1);
    drop(stub);
    tui.raw().split(HINT).last().unwrap().to_string()
}

/// 作答後的畫面沒有工具標頭與送給模型的原始文字。
fn assert_no_header_or_raw_result(shown: &str) {
    for absent in ["AskUserQuestion", "Your questions have been answered", "The user did not answer"] {
        assert!(!shown.contains(absent), "{absent}：{shown:?}");
    }
}

#[test]
fn sa187_seg2_answers_are_listed_one_per_question() {
    for size in [BAR, None] {
        let shown = run(size, &[database()], &["2"], "FINISHED");
        assert!(shown.contains("Answered Claude's questions:") && shown.contains("· 資料庫？ → SQLite"), "{shown:?}");
        assert_no_header_or_raw_result(&shown);
        let both = run(size, &[database(), language()], &["1", "2", "1"], "FINISHED");
        assert!(both.contains("· 資料庫？ → Postgres") && both.contains("· 語言 版本？ → Go"), "{both:?}");
        assert_eq!(both.matches("Answered Claude's questions:").count(), 1, "{both:?}");
    }
}

/// 沒作答的題目不列；全部沒作答就送出則不印摘要。
#[test]
fn sa187_seg2_unanswered_questions_are_left_out() {
    for size in [BAR, None] {
        let part = run(size, &[database(), language()], &[RIGHT, "1", "1"], "FINISHED");
        assert!(part.contains("· 語言 版本？ → Rust") && !part.contains("資料庫？ →"), "{part:?}");
        let none = run(size, &[database(), language()], &[RIGHT, RIGHT, "1"], "FINISHED");
        assert!(!none.contains("Claude's questions"), "{none:?}");
        assert_no_header_or_raw_result(&none);
    }
}

#[test]
fn sa187_seg2_cancelling_lists_the_questions_and_options() {
    for size in [BAR, None] {
        for (questions, keys) in [
            (vec![database()], vec![ESC]),
            (vec![database()], vec![CTRL_C]),
            (vec![database(), language()], vec![RIGHT, RIGHT, "2"]),
        ] {
            let shown = run(size, &questions, &keys, "Interrupted");
            assert!(shown.contains("Declined to answer Claude's questions:"), "{keys:?}：{shown:?}");
            assert!(shown.contains("· 資料庫？ (Postgres / SQLite)"), "{keys:?}：{shown:?}");
            assert!(!shown.contains("Answered Claude") && !shown.contains("AskUserQuestion"), "{shown:?}");
        }
    }
}

/// 對照：一般工具仍有標頭與結果；參數錯誤的提問照一般工具顯示。
#[test]
fn sa187_seg2_other_calls_keep_the_header() {
    for (name, input, header) in [
        ("bash", json!({"command": "echo CONTROL-OUTPUT"}), "Bash"),
        ("AskUserQuestion", json!({"questions": []}), "AskUserQuestion"),
    ] {
        let sb = Sandbox::new();
        sb.settings(json!({"permissions": {"allow": ["Bash"]}}));
        let (_stub, port) = Stub::start(vec![call(name, input), Reply::Json(vec![text("FINISHED")])]);
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        tui.send("go\r");
        tui.wait_count("FINISHED", 1);
        let shown = tui.raw();
        assert!(shown.contains(header) && !shown.contains("Claude's questions"), "{shown:?}");
    }
}
