//! D-423：貼上超過 64 KiB 不得無聲截斷；上限只套在使用者逐字輸入的一行。
//! D-424：貼上快取遺失的通知只印一行。
//!
//! 在 PTY 上執行真正的 ommd，以 stub 收到的請求判定。
#![cfg(target_os = "linux")]

use crate::d217_support;
use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::Value;
use std::time::Duration;

/// 單行上限（`render::PRETYPE_BUFFER_MAX`）。
const LIMIT: usize = 64 * 1024;

fn paste(text: &str) -> String {
    format!("\x1b[200~{text}\x1b[201~")
}

/// 請求最後一個文字區塊。
fn last_text(body: &Value) -> String {
    blocks(body).last().unwrap().1["text"].as_str().unwrap().to_string()
}

/// 失敗時只印長度與結尾，不印全文。
fn assert_text(got: &str, want: &str) {
    let tail = |s: &str| s.chars().skip(s.chars().count().saturating_sub(40)).collect::<String>();
    assert_eq!((got.len(), tail(got)), (want.len(), tail(want)));
    assert!(got == want, "長度與結尾相同但內容不同");
}

fn start(sb: &Sandbox, replies: Vec<Reply>, args: &[&str]) -> (Tui, std::sync::Arc<Stub>) {
    let (stub, port) = Stub::start(replies);
    (Tui::start(sb, port, BAR, args), stub)
}

/// 貼上後接打字再送出，模型收到的必須是全文。
fn paste_then_tail(content: &str) {
    let sb = Sandbox::new();
    let (mut tui, stub) = start(&sb, Vec::new(), &[]);
    tui.send(&paste(content));
    tui.wait_count("[Pasted text #", 1);
    tui.send("-tail\r");
    assert_text(&last_text(&stub.request(1)), &format!("{content}-tail"));
}

#[test]
fn d423_paste_under_limit_arrives_whole() {
    paste_then_tail(&"p".repeat(60_000));
}

#[test]
fn d423_paste_over_limit_arrives_whole() {
    paste_then_tail(&"p".repeat(70_000));
}

#[test]
fn d423_paste_of_one_mebibyte_arrives_whole() {
    paste_then_tail(&"m".repeat(1024 * 1024));
}

#[test]
fn d423_multibyte_char_across_limit_arrives_whole() {
    paste_then_tail(&format!("{}界{}", "a".repeat(LIMIT - 1), "b".repeat(100)));
}

/// 逐字輸入超過上限照舊截斷，警告要看得到。
#[test]
fn d423_typed_line_over_limit_is_truncated_with_visible_warning() {
    let sb = Sandbox::new();
    let (mut tui, stub) = start(&sb, Vec::new(), &[]);
    tui.send(&"t".repeat(70_000));
    tui.send("\r");
    assert_text(&last_text(&stub.request(1)), &"t".repeat(LIMIT));
    tui.wait_count("END", 1);
    tui.wait("畫面上的截斷警告", || tui.screen().contains("input line exceeded 65536 bytes; truncated"));
}

/// 回合中貼上超過佇列上限：退回輸入列並提示，回合結束後送出全文。
#[test]
fn d423_mid_turn_paste_over_limit_stays_in_input() {
    let sb = Sandbox::new();
    let replies = vec![Reply::Json(vec![bash("t1", "touch started; sleep 5")])];
    let (mut tui, stub) = start(&sb, replies, &["--permission-prompts", "auto"]);
    tui.send("go\r");
    tui.wait("命令開始執行", || sb.ran("started"));
    let content = "q".repeat(70_000);
    tui.send(&format!("{}\r", paste(&content)));
    tui.wait("佇列已滿的提示", || tui.screen().contains("Message queue is full"));
    stub.request(2);
    tui.wait_count("END", 1);
    std::thread::sleep(Duration::from_millis(500)); // 等提示框回到閒置
    assert_eq!(stub.received(), 2, "超過上限的訊息不得自行送出");
    tui.send("\r");
    assert_text(&last_text(&stub.request(3)), &content);
}

/// `/` 命令的參數含大量貼上，不截斷。
#[test]
fn d423_slash_command_with_large_paste_is_not_truncated() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.claude/commands")).unwrap();
    std::fs::write(sb.path("proj/.claude/commands/big.md"), "ARGS: $ARGUMENTS").unwrap();
    let (mut tui, stub) = start(&sb, Vec::new(), &[]);
    let content = "s".repeat(70_000);
    tui.send("/big ");
    tui.send(&paste(&content));
    tui.wait_count("[Pasted text #", 1);
    tui.send(" END-OF-ARGS\r");
    let body = stub.request(1).to_string();
    assert!(body.contains(&format!("{content} END-OF-ARGS")), "請求長度 {}", body.len());
}

/// `!` 開頭的訊息含大量貼上，不截斷。`!` 的執行功能尚未實作（SA-350），文字照送模型。
#[test]
fn d423_bang_text_with_large_paste_is_not_truncated() {
    let sb = Sandbox::new();
    let (mut tui, stub) = start(&sb, Vec::new(), &[]);
    tui.send("!: '");
    let content = "b".repeat(70_000);
    tui.send(&paste(&content));
    tui.wait_count("[Pasted text #", 1);
    tui.send("'; touch big_ran\r");
    assert_text(&last_text(&stub.request(1)), &format!("!: '{content}'; touch big_ran"));
}

/// D-424：快取遺失的一般文字照常送出，通知恰好一行。
#[test]
fn d424_lost_cache_notice_printed_once() {
    let sb = Sandbox::new();
    let (mut tui, stub) = start(&sb, Vec::new(), &[]);
    tui.send("hello [Pasted text #999 +2 lines]\r");
    assert_text(&last_text(&stub.request(1)), "hello");
    tui.wait_count("END", 1);
    assert_eq!(tui.count("paste cache lost"), 1, "{}", tui.screen());
}
