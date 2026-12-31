//! SA-030（REQ-030）第 1 部分：`--append-system-prompt-file`、重複旗標與附加順序。

use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::Value;
use std::process::{Output, Stdio};

const FILE: &str = "FILE-APPEND-MARK\n";

fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/ap.txt"), FILE).unwrap();
    std::fs::write(sb.path("proj/other.txt"), "OTHER-FILE-MARK").unwrap();
    sb
}

fn run(sb: &Sandbox, port: u16, args: &[&str]) -> Output {
    sb.command(port, &[&["-p", "go"], args].concat()).stdin(Stdio::null()).output().unwrap()
}

fn system(request: &Value) -> String {
    match &request["system"] {
        Value::String(text) => text.clone(),
        Value::Array(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect(),
        other => panic!("沒有 system：{other}"),
    }
}

/// 以 `-p` 執行一次，回傳送出的 system prompt；預設內容必須還在。
#[track_caller]
fn sent(args: &[&str]) -> String {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, args);
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    let text = system(&stub.request(1));
    assert!(text.contains("You are ommd"), "{args:?}: {text}");
    text
}

#[test]
fn file_content_is_appended_as_is() {
    let text = sent(&["--append-system-prompt-file", "ap.txt"]);
    assert!(text.ends_with(&format!("\n\n{FILE}")), "{text}");
    assert!(!sent(&[]).contains("FILE-APPEND-MARK"));
}

#[test]
fn file_comes_before_text_in_either_order() {
    let (file, text) = (["--append-system-prompt-file", "ap.txt"], ["--append-system-prompt", "TEXT-MARK"]);
    for args in [[text, file].concat(), [file, text].concat()] {
        let system = sent(&args);
        assert!(system.ends_with("\n\nFILE-APPEND-MARK\n\nTEXT-MARK"), "{args:?}: {system}");
    }
}

#[test]
fn the_last_of_repeated_flags_wins() {
    let text = sent(&["--append-system-prompt", "FIRST-MARK", "--append-system-prompt", "SECOND-MARK"]);
    assert!(text.ends_with("\n\nSECOND-MARK") && !text.contains("FIRST-MARK"), "{text}");
    let text = sent(&["--append-system-prompt-file", "other.txt", "--append-system-prompt-file", "ap.txt"]);
    assert!(text.ends_with(&format!("\n\n{FILE}")) && !text.contains("OTHER-FILE-MARK"), "{text}");
}

#[test]
fn an_empty_file_adds_nothing() {
    let sb = sandbox();
    std::fs::write(sb.path("proj/empty.txt"), "").unwrap();
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &["--append-system-prompt-file", "empty.txt", "--append-system-prompt", "TEXT-MARK"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = system(&stub.request(1));
    assert!(text.ends_with("\n\nTEXT-MARK") && !text.ends_with("\n\n\n\nTEXT-MARK"), "{text}");
}

/// 檔案不存在或讀不到：不送請求，也不建立會話。
#[test]
fn a_missing_file_stops_before_any_request() {
    for path in ["gone.txt", "/nonexistent/ap.txt", "."] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, &["--append-system-prompt-file", path]);
        assert_eq!(out.status.code(), Some(1), "{path}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(stderr.trim_end(), format!("Error: Append system prompt file not found: {path}"));
        assert_eq!(stub.received(), 0, "{path}");
        assert!(!sb.path("sessions").exists(), "{path}");
        // 對照：同一個環境指定存在的檔案時會送出請求並建立會話。
        assert!(run(&sb, port, &["--append-system-prompt-file", "ap.txt"]).status.success(), "{path}");
        assert!(stub.received() > 0 && sb.path("sessions").exists(), "{path}");
    }
}

#[test]
fn interactive_sessions_use_the_file_too() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &["--append-system-prompt", "TTY-MARK", "--append-system-prompt-file", "ap.txt"]);
    tui.send("go\r");
    let text = system(&stub.request(1));
    assert!(text.ends_with("\n\nFILE-APPEND-MARK\n\nTTY-MARK"), "{text}");
}
