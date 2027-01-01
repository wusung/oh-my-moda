//! D-420：`SessionStart` hook 超過 10,000 字元的內容要存檔，送給模型的是路徑與前 2,000 字元。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::wait_for;
use crate::d217_support::stub::{result, Reply, Stub};
use crate::d217_support::Sandbox;
use crate::sa346_prompt_interactive::start;
use crate::sa346_prompt_support::*;
use serde_json::{json, Value};
use std::path::PathBuf;

const SAVED: &str = "Full content saved to: ";
const GO: &[&str] = &["-p", PROMPT];

/// 共 `n` 個字元；開頭與結尾可辨認。
fn content(n: usize) -> String {
    format!("HEAD-{}-TAIL", "x".repeat(n - 10))
}

fn additional(text: &str) -> String {
    json!({"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}}).to_string()
}

fn saved_path(text: &str) -> PathBuf {
    let rest = text.split(SAVED).nth(1).unwrap_or_else(|| panic!("沒有存檔路徑：{text:.300}"));
    PathBuf::from(rest.lines().next().unwrap())
}

/// 唯一的 `SessionStart` 內容是路徑與前 2,000 字元，檔案內容完整；回傳檔案路徑。
fn assert_saved(request: &Value, full: &str) -> PathBuf {
    let texts = start_texts(request);
    assert_eq!(texts.len(), 1, "{texts:?}");
    let preview: String = full.chars().take(2000).collect();
    assert!(texts[0].contains(&preview) && !texts[0].contains("-TAIL"), "{:.300}", texts[0]);
    let path = saved_path(&texts[0]);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), full);
    path
}

/// 以 `-p` 執行一次，`SessionStart` hook 印出 `stdout`。
fn once(stdout: &str) -> (Sandbox, Value) {
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[hook(&sb, "one", stdout, 0)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!((out.code, stub.received()), (Some(0), 1), "{}", out.stderr);
    (sb, stub.request(1))
}

#[test]
fn long_output_is_saved_and_short_output_is_sent_as_is() {
    for wrap in [str::to_string as fn(&str) -> String, additional] {
        let full = content(10_001);
        let (_sb, request) = once(&wrap(&full));
        assert_saved(&request, &full);

        let short = content(10_000);
        let (_sb, request) = once(&wrap(&short));
        let texts = start_texts(&request);
        assert!(texts.len() == 1 && texts[0].contains(&short) && !texts[0].contains(SAVED), "{:.300}", texts[0]);
    }
}

/// 互動模式；`/clear` 之後的檔案在新會話的目錄。
#[test]
fn interactive_and_clear_save_into_the_current_session() {
    let sb = Sandbox::new();
    let full = content(10_001);
    sb.settings(on_start("*", &[hook(&sb, "one", &full, 0)]));
    let (stub, mut term) = start(&sb);
    wait_for("hook 執行", || inputs(&sb).len() == 1);
    term.send("first\r");
    let first = assert_saved(&stub.request(1), &full);
    term.wait("回覆", |s| s.all().iter().any(|l| l.contains("END")));
    term.send("/clear\r");
    wait_for("hook 再次執行", || inputs(&sb).len() == 2);
    term.send("second\r");
    let second = assert_saved(&stub.request(2), &full);
    for (path, input) in [(&first, &inputs(&sb)[0]), (&second, &inputs(&sb)[1])] {
        let session = input["session_id"].as_str().unwrap();
        assert!(path.parent().unwrap().ends_with(format!("{session}/tool-results")), "{path:?} {session}");
    }
    assert_ne!(first.parent(), second.parent());
}

/// 模型可以直接讀取存檔；對照：專案外的其他檔案會被擋。
#[test]
fn the_model_reads_the_saved_file_without_a_prompt() {
    let sb = Sandbox::new();
    let full = content(10_001);
    sb.settings(on_start("startup", &[hook(&sb, "one", &full, 0)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    let saved = assert_saved(&stub.request(1), &full);
    let outside = sb.path("outside.txt");
    std::fs::write(&outside, "OUTSIDE-TEXT").unwrap();

    // 第二輪接續第一輪的會話，兩次呼叫的 id 要不同。
    for (id, path, needle, readable) in [("r1", saved, "-TAIL", true), ("r2", outside, "OUTSIDE-TEXT", false)] {
        let call = json!({"type": "tool_use", "id": id, "name": "read", "input": {"path": path}});
        let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
        let out = run(&sb, port, &["-c", "-p", "again"]);
        assert_eq!(out.code, Some(0), "{}", out.stderr);
        let got = result(&stub.request(2), id);
        assert_eq!(got.contains(needle), readable, "{path:?}：{got:.300}");
    }
}
