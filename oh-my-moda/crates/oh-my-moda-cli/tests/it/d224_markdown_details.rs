//! D-224（REQ-315 AC-315-16）：編號清單、程式碼折行、引用、窄表格、`www.` 與 `&nbsp;` 的呈現與 Claude Code 相同。
#![cfg(target_os = "linux")]

use crate::d213_support::{stub, text, Sandbox, Tui};
use std::time::{Duration, Instant};
use crate::d213_support;

/// 200 字元、沒有空白的一行程式碼。
fn long_code() -> String {
    (0..50).map(|i| format!("{i:03}-")).collect()
}

fn reply() -> String {
    format!(
        "1. 一\n   1. 二\n      1. 三\n      2. 三乙\n   2. 二乙\n2. 一乙\n\n```\n{}\n```\n\n- 清單\n> 引用\n\n\
         | 甲 | b |\n|---|---|\n| c | 丁 |\n\nwww.example.com\n\na&nbsp;b",
        long_code()
    )
}

/// 100 欄與 40 欄：Claude Code 2.1.357 的文字與縮排。
#[test]
fn ac_315_16_matches_claude_code() {
    for cols in [100u16, 40] {
        let (_, port) = stub(vec![text(&reply())]);
        let tui = Sandbox::new().ask(port, cols, &[("COLORTERM", "truecolor")], "a b");
        let screen = tui.screen();
        let code = long_code();
        let rows = code.as_bytes().chunks(cols as usize - 2).map(|c| format!("  {}", std::str::from_utf8(c).unwrap()));
        let head = ["● 1. 一", "     a. 二", "        i. 三", "        ii. 三乙", "     b. 二乙", "  2. 一乙", ""];
        let tail = [
            "", "  - 清單", "  ▎ 引用", "", "  ┌─────┬─────┐", "  │ 甲  │  b  │", "  ├─────┼─────┤", "  │ c   │ 丁  │",
            "  └─────┴─────┘", "", "  http://www.example.com", "", "  a b",
        ];
        let want: Vec<String> = head.map(String::from).into_iter().chain(rows).chain(tail.map(String::from)).collect();
        assert_eq!(screen.reply("1. 一"), want, "{cols} 欄");
        assert_eq!(screen.attr("049-").fg.as_deref(), Some("38;2;177;185;249"), "續列的顏色");
    }
}

/// 等到 `needle` 在輸出中累計出現 `count` 次。前一次的文字還留在畫面上，只看畫面會把它當成新的；
/// 選單出現前送出的答案會被當成一般輸入，不會成為選單的答案。
fn wait_for_count(tui: &Tui, needle: &str, count: usize) {
    let start = Instant::now();
    while tui.raw().matches(needle).count() < count {
        let screen = || tui.screen().rows().join("\n");
        assert!(start.elapsed() < Duration::from_secs(30), "等不到第 {count} 次 {needle:?}；畫面：\n{}", screen());
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// 畫面折行後，`/copy` 的回覆與程式碼仍與原文逐位元組相同。
#[test]
fn ac_315_16_copy_keeps_the_source() {
    let (_, port) = stub(vec![text(&reply())]);
    let sb = Sandbox::new();
    let mut tui = sb.ask(port, 40, &[], "a b");
    for (i, (command, file)) in [("w 1", "code.txt"), ("w 3", "full.md")].into_iter().enumerate() {
        tui.send("/copy\r");
        wait_for_count(&tui, "輸入編號後", i + 1);
        tui.send(&format!("{command} {file}\r"));
        wait_for_count(&tui, "寫入檔案：", i + 1);
    }
    let read = |file: &str| std::fs::read_to_string(sb.path("proj").join(file)).unwrap();
    assert_eq!(read("code.txt").trim_end_matches('\n'), long_code());
    assert_eq!(read("full.md"), reply());
}
