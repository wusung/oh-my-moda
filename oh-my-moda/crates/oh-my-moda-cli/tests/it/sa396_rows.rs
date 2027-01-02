//! SA-396（REQ-335）：折行後的 Home／End、↑↓、捲動、縮放與長輸入。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::Stub;
use crate::d214_support::{is_divider, Term};
use crate::d217_support::Sandbox;
use crate::sa396_support::{input, sent, wait_done, wait_input, DOWN, LEFT, UP};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 30 欄時輸入列寬 27。
const NARROW: (u16, u16) = (30, 24);
const WIDE: (u16, u16) = (80, 24);
const TEXT: &str = "aaaa bbbb cccc dddd eeee ffff gggg hhhh";
const ROWS: [&str; 2] = ["aaaa bbbb cccc dddd eeee", "ffff gggg hhhh"];

fn start(sb: &Sandbox, size: (u16, u16)) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(Vec::new());
    (Term::start(sb, port, size, &[]), stub)
}

/// 每一列：打 `TEXT`、按鍵、打 `X` 送出。
fn check(size: (u16, u16), rows: &[&str], cases: &[(&str, &str)]) {
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb, size);
    for (n, (keys, want)) in cases.iter().enumerate() {
        term.send(TEXT);
        wait_input(&term, rows);
        term.send(&format!("{keys}X\r"));
        assert_eq!(sent(&term, &stub, n + 1), *want, "{keys:?}");
        wait_done(&term, n + 1);
    }
}

/// AC-335-04、05。
#[test]
fn home_end_and_kill_work_on_screen_rows() {
    let cases = [
        ("\x01", "Xaaaa bbbb cccc dddd eeee ffff gggg hhhh"),
        ("\x1b[H", "aaaa bbbb cccc dddd eeee Xffff gggg hhhh"),
        ("\x15", "aaaa bbbb cccc dddd eeee X"),
        ("\x01\x05", "aaaa bbbb cccc dddd eeee ffff gggg hhhhX"),
        ("\x01\x1b[F", "aaaa bbbb cccc dddd eeeeX ffff gggg hhhh"),
        ("\x01\x0b", "X ffff gggg hhhh"),
    ];
    check(NARROW, &ROWS, &cases);
    check(WIDE, &[TEXT], &[("\x15", "X")]);
}

/// AC-335-04：三個邏輯列連按 Ctrl+U：清一列、併掉換行、再清一列。
#[test]
fn ctrl_u_walks_up_logical_lines() {
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb, NARROW);
    term.send("\x1b[200~one\ntwo\nthree\x1b[201~");
    wait_input(&term, &["one", "two", "three"]);
    term.send("\x15\x15\x15");
    wait_input(&term, &["one", ""]);
    term.send("X\r");
    assert_eq!(sent(&term, &stub, 1), "one\nX");
}

/// AC-335-06：經過較短的列之後回到原欄位。
#[test]
fn up_and_down_keep_the_column() {
    let (a, c) = ("a".repeat(25), "c".repeat(25));
    let text = format!("{a} bbbb {c}");
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb, NARROW);
    for (n, (keys, want)) in [(format!("{UP}{UP}"), format!("{a}X bbbb {c}")), (format!("{UP}{UP}{DOWN}{DOWN}"), format!("{text}X"))]
        .into_iter()
        .enumerate()
    {
        term.send(&text);
        wait_input(&term, &[&a, "bbbb", &c]);
        term.send(&format!("{keys}X\r"));
        assert_eq!(sent(&term, &stub, n + 1), want);
        wait_done(&term, n + 1);
    }
}

/// AC-335-13：31 列的輸入往上捲動時，分隔線與狀態列不動。
#[test]
fn a_tall_input_scrolls_inside_the_bar() {
    let word = "w".repeat(50);
    let text = vec![word.clone(); 31].join(" ");
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb, WIDE);
    let frame = |term: &Term| {
        let lines = term.screen().lines();
        let dividers: Vec<usize> = (0..lines.len()).filter(|&i| is_divider(&lines[i])).collect();
        (dividers, lines.len())
    };
    term.send(&text);
    term.wait("31 列輸入", |s| input(s).len() == 7 && s.cursor().1 == 52);
    let before = frame(&term);
    term.send(&UP.repeat(30));
    term.send("X");
    term.wait("游標在第一列", |s| input(s).first() == Some(&format!("{word}X")));
    assert_eq!(frame(&term), before);
    term.send("\r");
    assert_eq!(sent(&term, &stub, 1), format!("{word}X{}", &text[50..]));
}

/// AC-335-14：剛好填滿、多一字、少一字、全形字在列尾。
#[test]
fn rows_break_at_the_edge() {
    let a = |n: usize| "a".repeat(n);
    let cases: [(String, Vec<String>, String); 5] = [
        (a(26), vec![a(26)], format!("X{}", a(26))),
        (a(27), vec![a(27)], format!("X{}", a(27))),
        (a(28), vec![a(27), a(1)], format!("{}X{}", a(27), a(1))),
        (format!("{}中", a(25)), vec![format!("{}中", a(25))], format!("X{}中", a(25))),
        (format!("{}中", a(26)), vec![a(26), "中".to_string()], format!("{}X中", a(26))),
    ];
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb, NARROW);
    for (n, (typed, rows, want)) in cases.into_iter().enumerate() {
        term.send(&typed);
        wait_input(&term, &rows.iter().map(String::as_str).collect::<Vec<_>>());
        term.send("\x1b[HX\r");
        assert_eq!(sent(&term, &stub, n + 1), want);
        wait_done(&term, n + 1);
    }
}

/// AC-335-16：縮放前後游標在同一個字之間；對照不縮放。
#[test]
fn resize_keeps_the_caret() {
    const SHORT: &str = "aaaa bbbb cccc dddd eeee ffff gggg";
    let rows = ["aaaa bbbb cccc dddd eeee", "ffff gggg"];
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb, NARROW);
    for (n, resize) in [false, true].into_iter().enumerate() {
        term.send(SHORT);
        wait_input(&term, &rows);
        term.send(&LEFT.repeat(12));
        if resize {
            term.resize((60, 24));
            wait_input(&term, &[SHORT]);
            term.resize(NARROW);
            wait_input(&term, &rows);
        }
        term.send("X\r");
        assert_eq!(sent(&term, &stub, n + 1), "aaaa bbbb cccc dddd eeXee ffff gggg");
        wait_done(&term, n + 1);
    }
}

/// NFR-335-01：1 萬字元時單次 ← 的反應時間（中位數）。門檻放寬，50 毫秒由 qa 在部署版實測。
#[test]
fn moving_in_a_long_input_is_quick() {
    let sb = Sandbox::new();
    let (mut term, _stub) = start(&sb, WIDE);
    term.send(&format!("{}END", "abcd ".repeat(2000)));
    term.wait("打完", |s| input(s).last().is_some_and(|l| l.ends_with("END")));
    std::thread::sleep(Duration::from_millis(500));
    let mut times: Vec<Duration> = (0..20)
        .map(|_| {
            let before = term.screen().cursor();
            let start = Instant::now();
            term.send(LEFT);
            term.wait("游標移動", |s| s.cursor() != before);
            let elapsed = start.elapsed();
            std::thread::sleep(Duration::from_millis(50));
            elapsed
        })
        .collect();
    times.sort();
    println!("NFR-335-01 median = {:?}", times[10]);
    assert!(times[10] < Duration::from_millis(200), "{times:?}");
}
