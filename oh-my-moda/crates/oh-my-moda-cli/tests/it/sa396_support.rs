//! SA-396 端到端測試共用：輸入列內容與送到端點的文字。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::stub::Stub;
use crate::d214_support::{is_divider, Term};
use serde_json::Value;

pub const LEFT: &str = "\x1b[D";
pub const UP: &str = "\x1b[A";
pub const DOWN: &str = "\x1b[B";

/// 兩條分隔線之間的輸入列，去掉提示符或縮排的兩欄。
pub fn input(screen: &Screen) -> Vec<String> {
    let lines = screen.lines();
    let dividers: Vec<usize> = (0..lines.len()).filter(|&i| is_divider(&lines[i])).collect();
    let [.., top, bottom] = dividers[..] else { return Vec::new() };
    lines[top + 1..bottom].iter().map(|l| l.chars().skip(2).collect::<String>().trim_end().to_string()).collect()
}

pub fn wait_input(term: &Term, rows: &[&str]) {
    term.wait(&format!("輸入列 {rows:?}"), |s| input(s) == rows);
}

/// 等第 `n` 個回合完成且回到閒置：輸入列上方的進度列是空的。`d214_support::idle` 看第一條分隔線，
/// 窄終端上折行的歡迎框會被當成分隔線。
pub fn wait_done(term: &Term, n: usize) {
    term.wait(&format!("第 {n} 個回合完成"), |s| {
        let lines = s.lines();
        let dividers: Vec<usize> = (0..lines.len()).filter(|&i| is_divider(&lines[i])).collect();
        let idle = matches!(dividers[..], [.., top, _] if top > 0 && lines[top - 1].is_empty());
        s.all().iter().filter(|l| l.contains(" · done ")).count() >= n && idle
    });
}

/// 第 `n` 個請求最後一個文字區塊。
pub fn sent(term: &Term, stub: &Stub, n: usize) -> String {
    term.wait(&format!("第 {n} 個請求"), |_| stub.requests().len() >= n);
    last_text(&stub.requests()[n - 1])
}

fn last_text(body: &Value) -> String {
    let content = &body["messages"].as_array().and_then(|m| m.last()).expect("訊息")["content"];
    match content {
        Value::String(text) => text.clone(),
        blocks => {
            let blocks = blocks.as_array().expect("content");
            blocks.iter().rev().find_map(|b| b["text"].as_str()).unwrap_or_default().to_string()
        }
    }
}
