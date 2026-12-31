//! D-224（FR-315-06「與 CC 對齊的細節」）。期待值取自 Claude Code 2.1.357 的實測。

use super::*;
use unicode_segmentation::UnicodeSegmentation;

/// 第二層用字母、第三層用羅馬數字、更深用數字；清單項目也算一層，每層縮排等於符號的寬度。
#[test]
fn nested_numbers() {
    check(&[
        (
            "1. 一\n   1. 二\n      1. 三\n      2. 三乙\n   2. 二乙\n2. 一乙",
            &["1. 一", "     a. 二", "        i. 三", "        ii. 三乙", "     b. 二乙", "  2. 一乙"],
        ),
        (
            "- 甲\n  1. 乙\n     1. 丙\n        1. 丁\n           1. 戊",
            &["- 甲", "    a. 乙", "       i. 丙", "          1. 丁", "             1. 戊"],
        ),
        ("1. 甲\n   - 乙\n     1. 丙\n        - 丁", &["1. 甲", "     - 乙", "       i. 丙", "          - 丁"]),
        ("1. 甲\n\n   3) 乙\n   4) 丙\n      7. 丁\n      8. 戊", &[
            "1. 甲", "", "     c. 乙", "     d. 丙", "        vii. 丁", "        viii. 戊",
        ]),
        ("10. 十\n    1. 子\n    續", &["10. 十", "      a. 子", "         續"]),
        // 引用內重新計算層數；0 與過大的號碼用數字。
        ("- a\n\n  > 1. b\n  >    1. c", &["- a", "", "  ▎ 1. b", "  ▎    a. c"]),
        ("0. a\n   0. b\n      0. c", &["0. a", "     0. b", "        0. c"]),
        ("1. a\n   1. b\n      5000. c", &["1. a", "     a. b", "        5000. c"]),
        ("1. a\n   26. b\n   27. c\n   703. d", &["1. a", "     z. b", "     aa. c", "     ab. d"]),
        ("1. a\n   123456789. b", &["1. a", "     jjddja. b"]),
        ("1. a\n   1. b\n      3999. c", &["1. a", "     a. b", "        mmmcmxcix. c"]),
    ]);
    assert_eq!(plain("1. 一\n   1. 二\n      1. 中文內容測試", 20), ["1. 一", "     a. 二", "        i. 中文內容", "           測試"]);
}

/// 清單後緊接引用不空列；有空白行才空一列。
#[test]
fn quote_after_a_list() {
    check(&[
        ("1. b\n> 引", &["1. b", "  ▎ 引"]),
        ("- b\n  > 引\n  > 二", &["- b", "  ▎ 引", "  ▎ 二"]),
        ("- b\n\n> 引", &["- b", "", "  ▎ 引"]),
        ("段\n> 引", &["段", "", "  ▎ 引"]),
        ("> 引\n\n- b", &["▎ 引", "", "  - b"]),
    ]);
}

#[test]
fn narrow_columns_are_three_cells_wide() {
    check(&[(
        "| 甲 | b |\n|---|---|\n| c | 丁 |",
        &["┌─────┬─────┐", "  │ 甲  │  b  │", "  ├─────┼─────┤", "  │ c   │ 丁  │", "  └─────┴─────┘"],
    )]);
}

/// `www.` 補 `http://`；程式碼、連結文字與網址的一部分不補。
#[test]
fn www_addresses() {
    check(&[
        ("www.example.com", &["http://www.example.com"]),
        ("(www.x.com) www.x.com. www.x.com/a_b_c/*x*", &["(http://www.x.com) http://www.x.com. http://www.x.com/a_b_c/*x*"]),
        ("中www.x.com中文 **www.x.com** <www.x.com>", &["中http://www.x.com中文 http://www.x.com <http://www.x.com>"]),
        ("`www.x.com` [www.y.com](u) ![www.y.com](p)", &["www.x.com www.y.com (u) www.y.com (p)"]),
        ("www. www..com www.中文.com www._x WWW.X.COM", &["www. www..com www.中文.com www._x WWW.X.COM"]),
        ("ftp://www.x.com a@www.x.com https://www.x.com", &["ftp://www.x.com a@www.x.com https://www.x.com"]),
        ("https://a.example/(www.x.com https://例.tw/www.x.com", &["https://a.example/(www.x.com https://例.tw/www.x.com"]),
        ("[www.未關 www.x.com", &["[www.未關 http://www.x.com"]),
    ]);
}

/// `&nbsp;`（含數字寫法）是空白，其他實體原樣。
#[test]
fn non_breaking_space_entities() {
    check(&[
        ("a&nbsp;b &#160;| &#xA0;|", &["a b  |  |"]),
        ("&amp;nbsp; &lt; &copy; &emsp; &NBSP; &nbsp x &#161;", &["&amp;nbsp; &lt; &copy; &emsp; &NBSP; &nbsp x &#161;"]),
        (r"\&nbsp; `x&nbsp;y` [t&nbsp;u](a&nbsp;b)", &["&nbsp; x&nbsp;y t&nbsp;u (a&nbsp;b)"]),
        ("https://e.x/&nbsp;z www.x.com&nbsp;", &["https://e.x/&nbsp;z http://www.x.com"]),
        ("- &nbsp;項\n\n&nbsp;&nbsp;首", &["-  項", "", "    首"]),
        ("```\nx&nbsp;y\n```", &["x&nbsp;y"]),
    ]);
}

/// 長列在空白處折行，超過整列的字才切開；續列與程式碼區塊同樣縮排。
#[test]
fn long_code_lines_wrap() {
    let code = |line: &str, width| plain(&format!("```\n{line}\n```"), width);
    assert_eq!(code("aa bb cc dd", 10), ["aa bb cc", "  dd"]);
    assert_eq!(code("    aa bb cc", 12), ["    aa bb ", "  cc"]);
    assert_eq!(code("ab 0123456789", 10), ["ab 01234", "  56789"]);
    assert_eq!(code("abcdef 01234567", 10), ["abcdef ", "  01234567"]);
    assert_eq!(code("中文內容測試 x", 10), ["中文內容", "  測試 x"]);
    assert_eq!(code("a\tb", 40), ["a       b"]);
    assert_eq!(code("中\tb", 40), ["中      b"]);
    assert_eq!(plain("> ```\n> aa bb cc dd\n> ```", 12), ["▎ aa bb cc", "  ▎ dd"]);
    assert_eq!(plain("- 甲\n  ```\n  aa bb cc dd\n  ```", 10), ["- 甲", "  aa bb cc", "  dd"]);
    let colored = render("```\naa bb cc dd\n```", 10, ColorDepth::Ansi16);
    assert_eq!(colored, ["\x1b[94maa bb cc\x1b[0m", "  \x1b[94mdd\x1b[0m"]);
}

/// 折行不切開組合字元、不超過寬度，也不遺失內容；窄到放不下時仍能結束。
#[test]
fn wrapped_rows_keep_every_grapheme() {
    let family = "👨\u{200d}👩\u{200d}👧\u{200d}👦";
    let unit = format!("ab{family}中⭐\u{fe0f}e\u{301}1\u{fe0f}\u{20e3}🇹🇼👍🏽");
    let source = unit.repeat(20);
    let whole: Vec<&str> = source.graphemes(true).collect();
    for md in [format!("```\n{source}\n```"), source.clone(), format!("- {source}"), format!("> {source}")] {
        for width in [0, 1, 5, 12, 13, 40, 41, 100] {
            let rows = plain(&md, width);
            let texts: Vec<&str> = rows.iter().map(|r| r.trim_start_matches([' ', '-', '▎'])).collect();
            let kept: Vec<&str> = texts.iter().flat_map(|r| r.graphemes(true)).collect();
            assert_eq!(kept, whole, "{width} 欄：{rows:#?}");
            let widest = rows.iter().map(|r| wrap::width(r)).max().unwrap();
            assert!(width < 12 || widest <= width, "{width} 欄，最寬 {widest}：{rows:#?}");
        }
    }
}

/// 本身兩格寬的 emoji 加 U+FE0F 仍是兩格。
#[test]
fn emoji_variation_selectors_keep_the_borders_aligned() {
    check(&[(
        "| 甲 | 乙 |\n|---|---|\n| ⭐\u{fe0f} | x |\n| ⚡\u{fe0f}⚡\u{fe0f} | y |\n| ⚠\u{fe0f} | z |\n| 1\u{fe0f}\u{20e3} | k |\n| 中\u{fe0f} | m |\n| a\u{fe0f} | n |",
        &[
            "┌──────┬─────┐",
            "  │  甲  │ 乙  │",
            "  ├──────┼─────┤",
            "  │ ⭐\u{fe0f}   │ x   │",
            "  ├──────┼─────┤",
            "  │ ⚡\u{fe0f}⚡\u{fe0f} │ y   │",
            "  ├──────┼─────┤",
            "  │ ⚠\u{fe0f}   │ z   │",
            "  ├──────┼─────┤",
            "  │ 1\u{fe0f}\u{20e3}   │ k   │",
            "  ├──────┼─────┤",
            "  │ 中\u{fe0f}   │ m   │",
            "  ├──────┼─────┤",
            "  │ a\u{fe0f}    │ n   │",
            "  └──────┴─────┘",
        ],
    )]);
}

/// 全形空白是內容，不是 markdown 的縮排。
#[test]
fn ideographic_spaces_are_kept() {
    check(&[
        ("\u{3000}\u{3000}全形\n\u{3000}第二行", &["\u{3000}\u{3000}全形", "  \u{3000}第二行"]),
        ("- \u{3000}項\n\n> \u{3000}引", &["- \u{3000}項", "", "  ▎ \u{3000}引"]),
        ("\u{3000}# 不是標題\n\n\u{3000}- 不是清單", &["\u{3000}# 不是標題", "", "  \u{3000}- 不是清單"]),
        ("```\nx\n\u{3000}```\ny", &["x", "  \u{3000}```", "  y"]),
    ]);
}

/// 符號後的 Tab 依所在的欄位計算：`-` 後的內容從第 4 欄開始。
#[test]
fn a_tab_after_the_list_marker() {
    check(&[
        ("-\ta\n\n    段落", &["- a", "", "    段落"]),
        ("-\ta\n\n\t段落\n\t- 子", &["- a", "", "    段落", "    - 子"]),
        ("- \ta\n\n    段落", &["- a", "", "    段落"]),
        ("1.\ta\n\n    段落", &["1. a", "", "     段落"]),
        ("10.\ta\n\n    段落", &["10. a", "", "      段落"]),
        ("  -\ta\n\n    段落", &["- a", "", "    段落"]),
        ("> -\ta\n>\n>     段落", &["▎ - a", "  ▎", "  ▎     段落"]),
        // 內容以縮排的程式碼開始。
        ("-\t\te", &["-", "    e"]),
    ]);
}
