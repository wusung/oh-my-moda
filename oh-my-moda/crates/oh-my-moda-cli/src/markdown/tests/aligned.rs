//! D-232（FR-315-06「與 CC 對齊的細節」）。期待值取自 Claude Code 2.1.357 在 100 欄與 40 欄的實測；
//! 「符號後接 Tab」的縮排依 CommonMark。

use super::*;

#[test]
fn leading_spaces_are_kept() {
    check(&[
        ("   三格行首\n\n甲\n   乙續行", &["   三格行首", "", "  甲", "     乙續行"]),
        ("- 項\n     深續行", &["- 項", "       深續行"]),
        (">   引三格\n>    引續", &["▎   引三格", "  ▎    引續"]),
        ("甲\n\n  **粗** 尾", &["甲", "", "    粗 尾"]),
        ("1. a\n\n   b\n     c", &["1. a", "", "     b", "       c"]),
        // 標題不保留；底線標題照原文。
        ("  # 標題\n\n  甲\n===", &["標題", "", "    甲"]),
    ]);
}

/// Tab 停在 8 的倍數，從該行內容的開頭算起，樣式符號不算。
#[test]
fn tabs_stop_at_multiples_of_eight() {
    check(&[
        ("a\tb\n\n中\tb\n\n12345678\tb", &["a       b", "", "  中      b", "", "  12345678        b"]),
        ("- a\tb\n\n**ab**\tc\n\n> a\tb", &["- a       b", "", "  ab      c", "", "  ▎ a       b"]),
        ("甲\n\tb", &["甲", "          b"]),
        ("甲\t乙丙\t丁 `a\tb`\tc", &["甲      乙丙    丁 a    b       c"]),
        ("[a](http://x.com\t\"t\")", &["a (http://x.com) (\"t\")"]),
        ("# 標\ta\n\n<div>\ta\n\tb\n</div>", &["標      a", "", "  <div>   a", "          b", "  </div>"]),
        (
            "| a\tb | c |\n|---|---|\n| d\te | f |",
            &[
                "┌───────────┬─────┐",
                "  │ a       b │  c  │",
                "  ├───────────┼─────┤",
                "  │ d       e │ f   │",
                "  └───────────┴─────┘",
            ],
        ),
    ]);
}

/// 文字就是網址（可省略 `http://`、`https://`）時只顯示網址；圖片與其他協定不省略。
#[test]
fn links_whose_text_is_the_address() {
    check(&[
        ("[x.com](http://x.com) [x.com](https://x.com) [x.com/a](http://x.com/a)", &["http://x.com https://x.com http://x.com/a"]),
        ("[www.x.com](http://www.x.com) [http://x.com](http://x.com) [x](http://x)", &["http://www.x.com http://x.com http://x"]),
        ("[a@b.cc](mailto:a@b.cc) [x_a_.com](http://x_a_.com)", &["a@b.cc http://x_a_.com"]),
        ("[x.com/](http://x.com) [http://x.com](http://x.com/)", &["x.com/ (http://x.com) http://x.com (http://x.com/)"]),
        ("[X.com](http://x.com) [x.com](ftp://x.com) [文字](http://x.com)", &["X.com (http://x.com) x.com (ftp://x.com) 文字 (http://x.com)"]),
        ("[x.com](HTTP://x.com) [x.com](http://x.com \"標\")", &["x.com (HTTP://x.com) http://x.com (\"標\")"]),
        ("![y.com](http://y.com) ![http://z.com](http://z.com)", &["y.com (http://y.com) http://z.com (http://z.com)"]),
    ]);
    // 文字的樣式不套用在網址上，外層的樣式保留。
    let accent = |md| render(md, 100, ColorDepth::Ansi16);
    assert_eq!(accent("[**x.com**](http://x.com) [`v.com`](http://v.com)"), ["http://x.com http://v.com"]);
    assert_eq!(accent("**[w.com](http://w.com)**"), accent("**http://w.com**"));
}

/// 項目內有引用時，下一個項目前不空列（有空白行也一樣）。
#[test]
fn items_after_a_quote() {
    check(&[
        ("- a\n  > q\n- b", &["- a", "  ▎ q", "  - b"]),
        ("- a\n  > q\n\n- b", &["- a", "  ▎ q", "  - b"]),
        ("1. a\n   > q\n2. b\n   > r\n3. c", &["1. a", "  ▎ q", "  2. b", "  ▎ r", "  3. c"]),
        ("- a\n  - b\n    > q\n- c", &["- a", "    - b", "  ▎ q", "  - c"]),
        ("- a\n  > q\n  > - z\n- b\n\n段", &["- a", "  ▎ q", "  ▎ - z", "  - b", "", "  段"]),
        ("- a\n\n  > q\n\n- b", &["- a", "", "  ▎ q", "  - b"]),
        // 對照：不是同一個清單的內容仍空一列。
        ("- a\n  > q\n\n段", &["- a", "  ▎ q", "", "  段"]),
    ]);
}

/// 由 0 開始的巢狀清單全部用數字，不影響內外層的清單。
#[test]
fn nested_lists_from_zero_use_digits() {
    check(&[
        ("1. x\n   0. b\n   1. c\n   2. d\n2. y", &["1. x", "     0. b", "     1. c", "     2. d", "  2. y"]),
        ("1. x\n   1. a\n      0. b\n      1. c\n   2. d", &["1. x", "     a. a", "        0. b", "        1. c", "     b. d"]),
        ("1. x\n   0. b\n      1. d\n      2. e\n   1. c", &["1. x", "     0. b", "        i. d", "        ii. e", "     1. c"]),
    ]);
}

#[test]
fn signed_entities_are_literal() {
    check(&[("a&#+160;b a&#x+a0;b a&#160;b a&#xa0;b", &["a&#+160;b a&#x+a0;b a b a b"])]);
}

/// 符號後的 Tab 依原文的欄位計算，含外層符號佔用的欄位。
#[test]
fn tabs_after_nested_markers() {
    check(&[
        ("> -\ta\n>\n>   b", &["▎ - a", "  ▎", "  ▎   b"]),
        ("- -\ta\n\n    b", &["- - a", "", "      b"]),
        // 對照：縮排不足的行不屬於項目，行首的空白照樣顯示。
        ("> -\ta\n>\n>  b", &["▎ - a", "  ▎", "  ▎  b"]),
    ]);
}

#[test]
fn full_width_spaces_around_cells_are_dropped() {
    check(&[(
        "|\u{3000}甲|乙\u{3000}|\n|---|---|\n|\u{3000}丙| 丁 |",
        &["┌─────┬─────┐", "  │ 甲  │ 乙  │", "  ├─────┼─────┤", "  │ 丙  │ 丁  │", "  └─────┴─────┘"],
    )]);
}

/// 只在空白處換列，中文也是；超過整列的才切開，而且從目前這一列開始填。
#[test]
fn text_wraps_at_spaces() {
    let cases: [(&str, &[&str]); 11] = [
        (
            "慢慢輸出 的文字慢慢輸出 的文字慢慢輸出 的文字慢慢輸出 的文字慢慢輸出",
            &["慢慢輸出 的文字慢慢輸出 的文字慢慢輸出", "  的文字慢慢輸出 的文字慢慢輸出"],
        ),
        (
            "沒有空白的長段中文照常逐字折行沒有空白的長段中文照常逐字折行",
            &["沒有空白的長段中文照常逐字折行沒有空白", "  的長段中文照常逐字折行"],
        ),
        (
            "ab 這是一段中間只有前面有空白的長段中文這是一段中間只有前面有空白的長段中文",
            &["ab 這是一段中間只有前面有空白的長段中", "  文這是一段中間只有前面有空白的長段中文"],
        ),
        (
            "- 清單項目 內的長段文字有空白 所以應該在空白處折行 而不是在字詞中間折開 這樣讀起來",
            &["- 清單項目 內的長段文字有空白", "    所以應該在空白處折行", "    而不是在字詞中間折開 這樣讀起來"],
        ),
        (
            "中文English混排 沒有空白的地方word接著中文 再來一段longword中文字",
            &["中文English混排", "  沒有空白的地方word接著中文", "  再來一段longword中文字"],
        ),
        (
            "aa https://example.com/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa bb",
            &["aa https://example.com/aaaaaaaaaaaaaaa", "  aaaaaaaaaaaaaaaaaaaaaaaa bb"],
        ),
        ("短字 https://example.com/aaaaaaaaaaaaaa bb", &["短字", "  https://example.com/aaaaaaaaaaaaaa bb"]),
        ("123456789 123456789 123456789 12345678 abc", &["123456789 123456789 123456789 12345678", "  abc"]),
        ("123456789 123456789 123456789 12345    abcdef", &["123456789 123456789 123456789 12345", "  abcdef"]),
        ("123456789 123456789 123456789 1234\tabcdef 123", &["123456789 123456789 123456789 1234", "   abcdef 123"]),
        ("123456789 123456789 123456789 **abc中文中文** 尾", &["123456789 123456789 123456789", "  abc中文中文 尾"]),
    ];
    for (md, want) in cases {
        assert_eq!(plain(md, 40), want, "{md:?}");
    }
}
