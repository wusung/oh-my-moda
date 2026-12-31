//! 模型送來的任何文字都不能讓轉換 panic，切段方式也不影響結果。

use super::*;
use std::panic::catch_unwind;

/// markdown 語法用到的 ASCII 符號。
const SYMBOLS: [&str; 16] = ["`", "\\", "*", "_", "[", "]", "(", ")", "<", ">", "!", "|", "#", "-", "\n", "\t"];

/// 與 [`SYMBOLS`] 混用的文字：中文、寬字元、組合字元、控制字元，以及較長的語法片段。
const TEXT: [&str; 40] = [
    "中", "文字", "。", "「", "\u{3000}", "Ａ", "👩\u{200d}👧", "⚠\u{fe0f}", "e\u{301}", "\u{200b}", "\u{2028}", "\0", "\x07",
    "\r", "\x1b", "\x1b[31m", "\x1b]0;", "\u{9b}", "\u{85}", " ", "    ", "a", "1.", "http://", "```", "|-|-|", "\n|", "===",
    "www.", "www.a", "&nbsp;", "&#160;", "&", ";", "\u{fe0f}", "⭐\u{fe0f}", "\n   1. ", "\n      1. ", "\n-\t", "\n```\n",
];

/// 轉換一次；panic 時指出是哪一份輸入。
fn rendered(md: &str, width: usize) -> Vec<String> {
    let rows = catch_unwind(|| render(md, width, ColorDepth::TrueColor)).unwrap_or_else(|_| panic!("panic：{md:?}，{width} 欄"));
    let tab = rows.iter().any(|row| row.contains('│') && row.contains('\t'));
    assert!(!tab, "表格內有 Tab：{md:?}，{width} 欄");
    rows
}

/// 逐位元組送入（切在多位元組字元中間）與一次送入相同。
fn survives(md: &str, width: usize) {
    assert_eq!(in_chunks(md.as_bytes().chunks(1), width), rendered(md, width), "{md:?}，{width} 欄");
}

/// 對長度 1～`longest` 的所有符號組合執行 `check`。
fn every_combination(longest: u32, check: impl Fn(&str)) {
    let mut md = String::new();
    for len in 1..=longest {
        for n in 0..SYMBOLS.len().pow(len) {
            md.clear();
            (0..len).for_each(|i| md.push_str(SYMBOLS[n / SYMBOLS.len().pow(i) % SYMBOLS.len()]));
            check(&md);
        }
    }
}

/// 跳脫的反引號後面還有反引號：剩下的部分長度與原本那一串不同。
#[test]
fn backticks_after_an_escaped_one() {
    check(&[
        (r"\``", &["``"]),
        (r"\```", &["```"]),
        (r"\````", &["````"]),
        // 後面另有反引號串：長度與剩餘的部分相同才配對。
        (r"\`` x ``", &["`` x ``"]),
        (r"\`` x `", &["`x"]),
        (r"\``` x ```", &["``` x ```"]),
        (r"\``` x ``", &["`x"]),
        (r"\```` x ````", &["```` x ````"]),
        (r"\```` x ```", &["`x"]),
        (r"\```` x `", &["```` x `"]),
        (r"# \```", &["```"]),
        (r"- \``", &["- ``"]),
        (r"> \````", &["▎ ````"]),
        ("| \\`` | \\``` x `` |\n|---|---|\n| \\```` | b |", &[
            "┌──────┬─────┐",
            "  │  ``  │ `x  │",
            "  ├──────┼─────┤",
            "  │ ```` │ b   │",
            "  └──────┴─────┘",
        ]),
    ]);
}

/// 被跳脫的反引號不是程式碼定界符：與 `\*`、`\_` 一致，原樣顯示。
#[test]
fn escaped_backticks_are_not_delimiters() {
    check(&[
        // triage 的症狀輸入：第一個反引號未跳脫、第二個跳脫。預期：`段落 ` 內 ` 段落`。
        (r"段落 ` 內 \` 段落", &["段落 ` 內 ` 段落"]),
        // 兩個都跳脫（現行即通過，作回歸守護）。預期：`段落 ` 內 ` 段落`。
        (r"段落 \` 內 \` 段落", &["段落 ` 內 ` 段落"]),
        // 預期：第一個 `\`` 顯示為 `` ` ``，剩下的單一 `` ` `` 找不到配對也顯示；第二個 `\`` 顯示為 `` ` ``。
        (r"段落 a \`` b \` c", &["段落 a `` b ` c"]),
        // 預期：`段落 ` 段落`。
        (r"段落 \` 段落", &["段落 ` 段落"]),
    ]);
    // 程式碼區塊內的反斜線維持字面文字。
    let block = plain("```\na\\`b\n```", 100).concat();
    assert!(block.contains("a\\`b"), "{block:?}");
}

/// 儲存格內的 Tab 與段落一樣換成空白，框線才會對齊。
#[test]
fn tabs_in_cells_keep_the_borders_aligned() {
    check(&[(
        "| a\tb | `c\td` |\n|---|---|\n| 甲\t乙 |\tx\t|",
        &[
            "┌────────────┬───────────┐",
            "  │ a       b  │ c       d │",
            "  ├────────────┼───────────┤",
            "  │ 甲      乙 │ x         │",
            "  └────────────┴───────────┘",
        ],
    )]);
    let listed = plain("| a\tb | c |\n|---|---|\n| supercalifragilistic | d\te |", 20);
    assert!(!listed.concat().contains('\t'), "{listed:?}");
}

#[test]
fn every_short_combination_of_symbols() {
    every_combination(4, |md| survives(md, 40));
}

/// 同樣的組合放在標題、清單、引用與儲存格內。
#[test]
fn every_short_combination_inside_blocks() {
    every_combination(3, |md| {
        survives(&format!("# {md}"), 40);
        survives(&format!("- {md}"), 40);
        survives(&format!("> {md}"), 40);
        survives(&format!("| a | {md} |\n|---|---|\n| {md} | b |"), 40);
    });
}

/// 巢狀編號、`www.`、`&nbsp;`、U+FE0F 與 U+3000 的所有短組合。
#[test]
fn every_short_combination_of_details() {
    const PARTS: [&str; 14] = [
        "1. ", "\n   1. ", "\n      9. ", "\n-\t", "\n> ", "\n", "www.a", "&nbsp;", "\u{fe0f}", "⭐", "\u{3000}", "a", "](", ")",
    ];
    for n in 0..PARTS.len().pow(4) {
        let md: String = (0..4).map(|i| PARTS[n / PARTS.len().pow(i) % PARTS.len()]).collect();
        survives(&md, 14);
    }
}

/// 固定種子的隨機短文字；寬度包含放不下任何內容的情況。
#[test]
fn random_text() {
    let mut seed = 0x0d21_3202_6234_1001u64;
    let mut next = |limit: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) as usize % limit
    };
    for _ in 0..15_000 {
        let count = 1 + next(24);
        let md: String = (0..count).map(|_| if next(3) > 0 { SYMBOLS[next(SYMBOLS.len())] } else { TEXT[next(TEXT.len())] }).collect();
        let width = [0, 1, 12, 20, 40, 100][next(6)];
        survives(&md, width);
        let mut cuts = [0, next(md.len() + 1), next(md.len() + 1), next(md.len() + 1), md.len()];
        cuts.sort_unstable();
        let chunks = cuts.windows(2).map(|w| &md.as_bytes()[w[0]..w[1]]);
        assert_eq!(in_chunks(chunks, width), rendered(&md, width), "{md:?}，{width} 欄，{cuts:?}");
    }
}
