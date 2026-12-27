//! D-252、D-211 測試用：判定畫面上是否恰好有一份完整的底部區。
#![allow(dead_code)]

use crate::d214_support::screen::Screen;
use crate::d214_support::stub::Stub;
use crate::d214_support::{is_divider, is_mode_row, Term};
use std::time::{Duration, Instant};

pub const SIZE: (u16, u16) = (100, 30);
/// 縮放後恢復的時限（驗收條件）。
pub const RECOVER: Duration = Duration::from_secs(1);
/// 有排隊訊息、輸入列是空的時候顯示的提示。
pub const HINT: &str = "Press up to edit queued messages";

/// 預期的底部區。
pub struct Want<'a> {
    pub queue: &'a [&'a str],
    pub input: &'a str,
    pub busy: bool,
}

impl<'a> Want<'a> {
    pub fn idle(input: &'a str) -> Self {
        Self { queue: &[], input, busy: false }
    }
}

/// 終端是否放得下底部區。
pub fn fits((cols, rows): (u16, u16)) -> bool {
    cols >= 20 && rows >= 10
}

/// 最後幾列是否為完整的底部區，寬度等於終端寬度；回傳它的第一列。
fn bar_top(lines: &[String], (cols, rows): (u16, u16), want: &Want) -> Result<usize, &'static str> {
    if lines.len() != rows as usize {
        return Err("終端大小不符");
    }
    let bar = lines.len() - 6;
    let divider = "─".repeat(cols as usize);
    if lines[bar + 1] != divider || lines[bar + 3] != divider {
        return Err("分隔線不符");
    }
    if lines[bar + 2] != format!("❯ {}", want.input).trim_end() {
        return Err("輸入列不符");
    }
    if !is_mode_row(&lines[bar + 5]) {
        return Err("模式列不符");
    }
    if lines[bar].is_empty() == want.busy {
        return Err("進度列不符");
    }
    if want.queue.is_empty() {
        return if lines[bar - 1].contains("⎿  Queued") { Err("排隊區應是空的") } else { Ok(bar) };
    }
    let top = bar - 1 - want.queue.len();
    if lines[bar - 1] != "  ⎿  Queued" || lines[top..bar - 1] != *want.queue { Err("排隊區不符") } else { Ok(top) }
}

fn check(screen: &Screen, size: (u16, u16), want: &Want) -> Result<(), &'static str> {
    let lines = screen.lines();
    let top = bar_top(&lines, size, want)?;
    // 縮窄時舊的分隔線會折成幾段較短的列，所以不只比對完整的一列。
    if lines[..top].iter().any(|l| is_divider(l) || is_mode_row(l) || l == "❯") {
        return Err("上方有底部區的殘影");
    }
    Ok(())
}

pub fn dump(term: &Term) -> String {
    term.screen().all().join("\n")
}

fn within(term: &Term, size: (u16, u16), ok: impl Fn(&Screen) -> Result<(), &'static str>) {
    let start = Instant::now();
    loop {
        let result = ok(&term.screen()); // 先放開畫面的鎖，失敗訊息還要再取一次
        let Err(why) = result else { return };
        assert!(start.elapsed() < RECOVER, "1 秒內沒有恢復為 {size:?}：{why}；畫面：\n{}", term.screen().lines().join("\n"));
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// 在輸出的空檔改變大小。終端把一段重繪處理到一半（例如 `ESC 7` 與 `ESC 8` 之間）時縮放，存回的游標
/// 位置會錯，程式無從得知；工作中每 100 ms 左右重繪一次，機器忙碌時會碰到。
pub fn resize(term: &mut Term, size: (u16, u16)) {
    let (mut seen, mut since) = (term.raw().len(), Instant::now());
    while since.elapsed() < Duration::from_millis(15) {
        std::thread::sleep(Duration::from_millis(1));
        let now = term.raw().len();
        if now != seen {
            (seen, since) = (now, Instant::now());
        }
    }
    term.resize(size);
}

/// 縮到放不下，並等 ommd 移除底部區（取消捲動區域）。不看畫面：終端縮小的當下就會刪掉最後幾列。
pub fn shrink(term: &mut Term, size: (u16, u16)) {
    assert!(!fits(size));
    let before = term.raw().len();
    resize(term, size);
    term.wait("底部區移除", |_| term.raw()[before..].windows(3).any(|w| w == b"\x1b[r"));
}

/// 1 秒內畫面恰好有一份完整的底部區。
pub fn recovers(term: &Term, size: (u16, u16), want: &Want) {
    within(term, size, |s| check(s, size, want));
}

/// 1 秒內恢復有草稿時的核准選單（REQ-316 FR-316-26）：選項與提示緊貼上分隔線，草稿仍在輸入列，且只有一份。
pub fn menu_recovers(term: &Term, (cols, rows): (u16, u16), draft: &str) {
    const NOTE: &str = " Send or clear your message to answer";
    within(term, (cols, rows), |s| {
        let lines = s.lines();
        let Some(note) = lines.iter().position(|l| l == NOTE) else { return Err("沒有選單") };
        let divider = "─".repeat(cols as usize);
        if lines.len() != rows as usize || note < 3 || lines.get(note + 1) != Some(&divider) || lines.get(note + 3) != Some(&divider) {
            return Err("選單不在輸入列上方");
        }
        if lines[note + 2] != format!("❯ {draft}") {
            return Err("草稿不符");
        }
        if !lines[..note].iter().any(|l| l.starts_with("   1. Yes")) || !lines[note - 1].trim_start().contains(". No") {
            return Err("選項不完整");
        }
        if s.all().iter().filter(|l| *l == NOTE).count() != 1 {
            return Err("選單有殘影");
        }
        Ok(())
    });
}

impl Term {
    /// 1 秒內底部區完整；上方可以有逐行模式期間送出的舊提示框。
    pub fn wait_bar_only(&self, size: (u16, u16), want: &Want) {
        within(self, size, |s| bar_top(&s.lines(), size, want).map(|_| ()));
    }
}

/// 捲動紀錄與畫面合計只有一份底部區。
pub fn assert_no_residue(term: &Term) {
    let all = term.screen().all();
    let count = |ok: fn(&str) -> bool| all.iter().filter(|l| ok(l)).count();
    assert_eq!((count(is_divider), count(is_mode_row)), (2, 1), "殘影：\n{}", all.join("\n"));
}

/// 等游標停在輸入列再送出：回合剛結束到提示框出現之間，終端會回顯。
pub fn submit(term: &mut Term, message: &str) {
    term.wait("提示框", |s| {
        let (lines, (row, _)) = (s.lines(), s.cursor());
        lines[row].starts_with('❯') && row > 0 && is_divider(&lines[row - 1])
    });
    term.send(&format!("{message}\r"));
}

/// 最後一個請求中所有使用者訊息，依序。
pub fn sent(stub: &Stub) -> Vec<String> {
    let requests = stub.requests();
    let messages = requests.last().unwrap()["messages"].as_array().unwrap().clone();
    let text = |b: &serde_json::Value| b["text"].as_str().map(str::to_string);
    let blocks = |m: &serde_json::Value| match &m["content"] {
        serde_json::Value::Array(blocks) => blocks.iter().filter_map(text).collect(),
        other => vec![other.as_str().unwrap_or_default().to_string()],
    };
    messages.iter().filter(|m| m["role"] == "user").flat_map(blocks).collect()
}

/// 每個案例一個執行緒；任何一個失敗，測試就失敗。
pub fn each<T: Send>(cases: impl IntoIterator<Item = T>, run: impl Fn(T) + Sync) {
    let run = &run;
    std::thread::scope(|scope| cases.into_iter().for_each(|case| drop(scope.spawn(move || run(case)))));
}
