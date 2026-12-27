//! D-211（REQ-207 FR-207-14）：完成幾個回合後閒置，終端放大都在 1 秒內恢復底部區。
//!
//! 滿 3 個回合後，逐行提示列改由焦點監看等待輸入（REQ-092），與前兩個回合不是同一個等待迴圈。
//! D-252 的 CI 失敗也是這個順序：提示框以逐行樣式印出之後，終端才放大。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::Stub;
use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use crate::d252_support::*;
use crate::d217_support;
use crate::d252_support;
use crate::d214_support;

const SMALL: (u16, u16) = (80, 9);

/// 逐行模式送出一則並等到下一個提示框。
fn turn_in_line_mode(term: &mut Term, n: usize) {
    term.send(&format!("m{n}\r"));
    term.wait(&format!("第 {n} 個回合後的提示框"), |s| {
        let done = s.all().iter().filter(|l| l.contains(" · done ")).count();
        done == n && s.lines()[s.cursor().0] == "❯"
    });
}

/// 只看提示框以下：先前送出的逐行提示框留在上方。
fn recovers_below(term: &Term, size: (u16, u16), input: &str) {
    term.wait_bar_only(size, &Want::idle(input));
    let lines = term.screen().lines();
    let rest = &lines[..lines.len() - 6];
    let last_done = rest.iter().rposition(|l| l.contains(" · done ")).map_or(0, |i| i + 1);
    let left = rest[last_done..].iter().any(|l| d214_support::is_divider(l) || l.starts_with('❯'));
    assert!(!left, "逐行提示框沒有收回：\n{}", dump(term));
}

/// 終端一直太小，完成 `turns` 個回合後放大。3、4 回合在修正前必定失敗。
#[test]
fn growing_after_turns_in_line_mode() {
    each([1usize, 3, 4].into_iter().flat_map(|n| [(n, ""), (n, "dr草稿")]), |(turns, draft)| {
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(Vec::new());
        let mut term = Term::start(&sb, port, SMALL, &[]);
        (1..=turns).for_each(|n| turn_in_line_mode(&mut term, n));
        term.send(draft);
        // 提示框剛印出時打的字會回顯兩次（核心與行編輯各一次），所以只比對開頭。
        term.wait("草稿", |s| s.lines()[s.cursor().0].starts_with(format!("❯ {draft}").trim_end()));
        term.resize(SIZE);
        recovers_below(&term, SIZE, draft);
        submit(&mut term, "x");
        term.wait_done(turns + 1);
        assert_eq!(sent(&stub).last().unwrap(), &format!("{draft}x"));
    });
}

/// 底部區正常時完成 `turns` 個回合，閒置中縮到放不下，打幾個字後再放大。
#[test]
fn shrinking_and_growing_after_turns() {
    each([1usize, 3, 4].into_iter().flat_map(|n| [(n, ""), (n, "more")]), |(turns, more)| {
        let sb = Sandbox::new();
        let (_stub, port) = Stub::start(Vec::new());
        let mut term = Term::start(&sb, port, SIZE, &[]);
        for n in 1..=turns {
            submit(&mut term, &format!("m{n}"));
            term.wait_done(n);
        }
        term.send("dr");
        recovers(&term, SIZE, &Want::idle("dr"));
        shrink(&mut term, SMALL);
        let row = |t: &str| format!("❯ dr{t}");
        // 剛縮小時游標仍在舊的輸入列，上一列是折行後的分隔線，比終端窄。
        term.wait("逐行提示框", |s| {
            let (lines, at) = (s.lines(), s.cursor().0);
            lines[at] == row("") && at > 0 && lines[at - 1] == "─".repeat(SMALL.0 as usize)
        });
        std::thread::sleep(std::time::Duration::from_millis(100)); // 印出後才開啟回顯
        term.send(more);
        term.wait("回顯", |s| s.lines()[s.cursor().0] == row(more));
        term.resize(SIZE);
        recovers(&term, SIZE, &Want::idle(&format!("dr{more}")));
        assert_no_residue(&term);
    });
}

/// 剛顯示 `/usage`、已開始打字時放大。
#[test]
fn growing_after_usage_with_a_draft() {
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(Vec::new());
    let mut term = Term::start(&sb, port, SMALL, &[]);
    term.send("/usage\r");
    term.wait("用量畫面後的提示框", |s| s.all().iter().any(|l| l.contains("Esc 或其他輸入")) && s.lines()[s.cursor().0] == "❯");
    term.send("draft");
    term.wait("草稿", |s| s.lines()[s.cursor().0].starts_with("❯ draft"));
    term.resize(SIZE);
    term.wait_bar_only(SIZE, &Want::idle("draft"));
}
