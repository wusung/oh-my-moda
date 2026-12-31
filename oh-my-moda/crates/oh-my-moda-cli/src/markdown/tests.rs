use super::*;
use std::time::Duration;

mod aligned;
mod details;
mod hostile;

const RUNALL: &str = include_str!("../../tests/fixtures/d213_runall.md");
/// 條文沒寫的元素與容易切錯的位置；分段一致性也用這一份。
const EXTRA: &str = include_str!("../../tests/fixtures/d213_extra.md");

fn plain(md: &str, width: usize) -> Vec<String> {
    render(md, width, ColorDepth::None)
}

fn colored(md: &str) -> String {
    render(md, 100, ColorDepth::TrueColor).join("\n")
}

fn check(cases: &[(&str, &[&str])]) {
    for (md, want) in cases {
        assert_eq!(plain(md, 100), *want, "{md:?}");
    }
}

/// 沒寫在條文的元素照 Claude Code 2.1.357 的實測。
#[test]
fn inline_elements() {
    check(&[
        ("一\n二  \n三\\\n四", &["一", "  二", "  三", "  四"]),
        (r"\*星\* \_底\_ \`碼\` \# \\ \n", &[r"*星* _底_ `碼` # \ \n"]),
        ("<b>粗</b> <br> &amp; <a href=\"*x*\">", &["<b>粗</b> <br> &amp; <a href=\"*x*\">"]),
        ("<https://a.example/x> <me@a.example> a < b > c", &["https://a.example/x me@a.example a < b > c"]),
        ("![替代](https://i.example/p.png) ![](q.png)", &["替代 (https://i.example/p.png) q.png"]),
        ("[https://a.example](https://a.example) [題](t.md \"標\")", &["https://a.example 題 (t.md) (\"標\")"]),
        ("[空]() [參照][r] [x] []()", &["空 () [參照][r] [x] []()"]),
        ("[a](https://p.example/a(b)c) [b](<s t>) [未關](u", &["a (https://p.example/a(b)c) b (s t) [未關](u"]),
        ("[![徽](x.svg)](l)", &["徽 (x.svg) (l)"]),
        ("`` a`b `` `a  b` `未關", &["a`b a  b `未關"]),
        ("2 * 3 * 4 a_b_c **未關閉", &["2 * 3 * 4 a_b_c **未關閉"]),
        ("** 空 ** **** *** __ __a__b ~~刪~~", &["** 空 ** **** *** __ __a__b ~~刪~~"]),
        ("https://c.example/a_b_c_/*x* *y*", &["https://c.example/a_b_c_/*x* y"]),
    ]);
}

#[test]
fn inline_styles() {
    let (b, i, bi) = ("\x1b[1m", "\x1b[3m", "\x1b[1;3m");
    let (code, end) = ("\x1b[38;2;177;185;249m", "\x1b[0m");
    for (md, want) in [
        ("**粗體。**後面", format!("{b}粗體。{end}後面")),
        ("前**「引號」**後", format!("前{b}「引號」{end}後")),
        ("***粗斜*** x", format!("{bi}粗斜{end} x")),
        ("**粗 *內* 粗**", format!("{b}粗 {end}{bi}內{end}{b} 粗{end}")),
        ("**a*", format!("*{i}a{end}")),
        ("`碼`", format!("{code}碼{end}")),
        ("[**粗**](u)", format!("{b}粗{end} (u)")),
        ("*[a*](u)", "*a* (u)".to_string()),
        ("**看 https://a.example/x**", format!("{b}看 https://a.example/x{end}")),
        ("**跨\n行**", format!("{b}跨{end}\n  {b}行{end}")),
    ] {
        assert_eq!(colored(md), want, "{md:?}");
    }
}

#[test]
fn block_elements() {
    check(&[
        ("標\n===\n次\n---", &["標", "", "  次"]),
        ("#沒空白\n\n#\n\n## 有 ##", &["#沒空白", "", "  #", "", "  有"]),
        ("> 一\n續\n>\n> > 內\n>\n> - 項", &["▎ 一", "  ▎ 續", "  ▎", "  ▎ ▎ 內", "  ▎", "  ▎ - 項"]),
        ("- [ ] 未\n- [x] 完", &["- [ ] 未", "  - [x] 完"]),
        ("* a\n\n* b\n\n+ c", &["- a", "  - b", "", "  - c"]),
        ("3. 三\n3. 四\n   續\n\n   段\n   - 子\n     - 孫", &["3. 三", "  4. 四", "     續", "", "     段", "     - 子", "       - 孫"]),
        ("- a\n-\n- b", &["- a", "  -", "  - b"]),
        ("- a\n\n  ```\n  碼\n    x\n  ```\n- b", &["- a", "", "  碼", "    x", "  - b"]),
        ("***\n\n* * *\n___", &["---", "", "  ---", "  ---"]),
        ("a\n\n    **x**\n\n    y\n\nb", &["a", "", "  **x**", "", "  y", "", "  b"]),
        ("```\n未關\n  # x", &["未關", "    # x"]),
        ("~~~py\n```\n~~~\n後", &["```", "  後"]),
        ("<div>\n*x*\n</div>\n\n*y*", &["<div>", "  *x*", "  </div>", "", "  y"]),
        ("一\n\n\n\n二\n\n", &["一", "", "  二"]),
        ("共\n2. 不是清單", &["共", "  2. 不是清單"]),
        ("```make\na:\n\tb\n```", &["a:", "          b"]),
        ("", &[]),
        ("\n\n", &[]),
    ]);
}

#[test]
fn tables() {
    check(&[
        (
            "| 左 | 中間 | 右邊 |\n|:---|:--:|---:|\n| a | b | c |",
            &["┌─────┬──────┬──────┐", "  │ 左  │ 中間 │ 右邊 │", "  ├─────┼──────┼──────┤", "  │ a   │  b   │    c │", "  └─────┴──────┴──────┘"],
        ),
        // 格數不足、過多，`\|` 是內容，表頭前後的文字。
        (
            "文\na | b\n--- | ---\n1\n`x\\|y` | 2 | 3",
            &[
                "文", "", "  ┌─────┬─────┬─────┐", "  │  a  │  b  │     │", "  ├─────┼─────┼─────┤", "  │ 1   │     │     │", "  ├─────┼─────┼─────┤",
                "  │ x|y │ 2   │ 3   │", "  └─────┴─────┴─────┘",
            ],
        ),
        ("| a | b |\n|---|\n", &["| a | b |", "  |---|"]),
        ("| a\\| | b\\|\n|---|---|", &["┌─────┬─────┐", "  │ a|  │ b|  │", "  ├─────┼─────┤", "  └─────┴─────┘"]),
        ("a|b\n-|-", &["┌─────┬─────┐", "  │  a  │  b  │", "  ├─────┼─────┤", "  └─────┴─────┘"]),
    ]);
    let narrow = plain("| 名稱 | 說明 |\n|---|---|\n| 甲 | supercalifragilistic |\n| 乙 | |", 22);
    assert_eq!(narrow, ["名稱: 甲", "  說明:", "  supercalifragilistic", "  ────────────────────", "  名稱: 乙", "  說明:"]);
}

/// L3：各種寬度下每一格都完整，沒有任何一列超過欄寬。
#[test]
fn tables_keep_every_cell_at_any_width() {
    let long = |seed: usize, len: usize| -> String {
        (0..len).map(|i| char::from_u32(0x4e00 + ((seed * 97 + i * 31) % 5000) as u32).unwrap()).collect()
    };
    for columns in [1, 3, 5, 9] {
        let cells: Vec<Vec<String>> = (0..4).map(|r| (0..columns).map(|c| long(r * 10 + c, 2 + (r * 7 + c * 5) % 23)).collect()).collect();
        let row = |r: &Vec<String>| format!("| {} |\n", r.join(" | "));
        let md = row(&cells[0]) + &format!("|{}\n", "---|".repeat(columns)) + &cells[1..].iter().map(row).collect::<String>();
        for width in [20, 40, 80, 100] {
            let rows = plain(&md, width);
            for (i, r) in rows.iter().enumerate() {
                let used = console::measure_text_width(r) + if i == 0 { 2 } else { 0 };
                assert!(used <= width, "{width} 欄，第 {i} 列寬 {used}：\n{}", rows.join("\n"));
            }
            let all = |column: usize| -> String {
                if rows[0].starts_with('┌') {
                    rows.iter().filter_map(|r| r.split('│').nth(column + 1)).map(str::trim).collect()
                } else {
                    rows.iter().map(|r| r.trim()).collect()
                }
            };
            for cell in &cells {
                for (c, text) in cell.iter().enumerate() {
                    assert!(all(c).contains(text.as_str()), "{width} 欄缺少 {text}：\n{}", rows.join("\n"));
                }
            }
        }
    }
}

#[test]
fn wrapping_follows_the_display_width() {
    assert_eq!(plain("word wrapping 中文內容", 16), ["word wrapping", "  中文內容"]);
    assert_eq!(plain("中文內容測試", 10), ["中文內容", "  測試"]);
    assert_eq!(plain("- 中文內容測試", 12), ["- 中文內容", "    測試"]);
    assert_eq!(plain("> 中文內容測試", 12), ["▎ 中文內容", "  ▎ 測試"]);
    assert_eq!(plain("abcdefghijkl", 10), ["abcdefgh", "  ijkl"]);
    // 組合 emoji 佔兩格，不切開；程式碼也折行。
    assert_eq!(plain("abcdefg 👩\u{200d}👩\u{200d}👧", 10), ["abcdefg", "  👩\u{200d}👩\u{200d}👧"]);
    assert_eq!(plain("```\n中文內容測試 x\n```", 10), ["中文內容", "  測試 x"]);
    // 折行後樣式延續，每列結尾重設。
    let rows = render("**中文內容測試**", 10, ColorDepth::Ansi16);
    assert_eq!(rows, ["\x1b[1m中文內容\x1b[0m", "  \x1b[1m測試\x1b[0m"]);
}

fn in_chunks<'a>(chunks: impl Iterator<Item = &'a [u8]>, width: usize) -> Vec<String> {
    let mut stream = MarkdownStream::new(width, ColorDepth::TrueColor);
    let mut rows = Vec::new();
    for chunk in chunks {
        rows.extend(stream.push_bytes(chunk));
    }
    rows.extend(stream.finish());
    rows
}

/// L2：每次 1 個位元組、1 個字，以及固定種子的 200 組隨機切段。
#[test]
fn any_split_gives_the_same_rows() {
    let attacks = "\n\n# 標\x1b]0;x\x07題\n\n| \x1b[31m甲 |\n|---|\n| \u{9b}2J乙 |\n";
    for md in [RUNALL.to_string(), EXTRA.to_string(), format!("{RUNALL}{attacks}")] {
        for width in [30, 100] {
            let whole = render(&md, width, ColorDepth::TrueColor);
            assert_eq!(in_chunks(md.as_bytes().chunks(1), width), whole);
            let mut buf = [0; 4];
            let mut stream = MarkdownStream::new(width, ColorDepth::TrueColor);
            let mut rows: Vec<String> = md.chars().flat_map(|c| stream.push(c.encode_utf8(&mut buf))).collect();
            rows.extend(stream.finish());
            assert_eq!(rows, whole);
            let mut seed = 0x2134_5678_9abc_def1u64;
            for round in 0..200 {
                let mut cuts = vec![0, md.len()];
                for _ in 0..round % 40 {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    cuts.push(seed as usize % md.len());
                }
                cuts.sort_unstable();
                assert_eq!(in_chunks(cuts.windows(2).map(|w| &md.as_bytes()[w[0]..w[1]]), width), whole, "{cuts:?}");
            }
        }
    }
}

/// 供 D-214 使用：已輸出的列加上「尚未輸出的原文」涵蓋收到的全部文字。
#[test]
fn pending_holds_what_is_not_shown_yet() {
    let mut stream = MarkdownStream::new(80, ColorDepth::None);
    assert!(stream.push("一段沒有換行的**長").is_empty());
    assert_eq!(stream.pending(), "一段沒有換行的**長");
    assert_eq!(stream.clone().finish(), ["一段沒有換行的**長"]);
    assert!(stream.push("文**\n第二行\n").is_empty());
    assert_eq!(stream.pending(), "一段沒有換行的**長文**\n第二行\n");
    assert_eq!(stream.push("\n"), ["一段沒有換行的長文", "  第二行"]);
    assert_eq!(stream.pending(), "");
    // 程式碼逐行輸出，清單逐項輸出。
    assert_eq!(stream.push("```\na\nb"), ["", "  a"]);
    assert_eq!(stream.pending(), "b");
    assert_eq!(stream.push("\n```\n- 甲\n- 乙\n"), ["  b", "  - 甲"]);
    assert_eq!(stream.pending(), "- 乙\n");
    assert_eq!(stream.push("\n說明\n| a |\n"), ["  - 乙"]);
    assert_eq!(stream.push("|---|\n"), ["", "  說明"]);
    assert_eq!(stream.pending(), "| a |\n|---|\n");
}

/// 巢狀過深的符號與不成對的括號原樣顯示，內容不遺失。
#[test]
fn deep_nesting_keeps_the_text() {
    let quote = plain(&format!("{}字", ">".repeat(40)), 100).concat();
    assert_eq!(quote.matches(['▎', '>']).count(), 40);
    assert!(quote.ends_with('字'));
    assert_eq!(plain("[[[[字", 100), ["[[[[字"]);
}

/// 這個執行緒用掉的 CPU 時間；不受同時執行的其他工作影響。
fn cpu_time() -> Duration {
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime 只寫入 `now`。
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut now) }, 0);
    Duration::new(now.tv_sec as u64, now.tv_nsec as u32)
}

/// 2 秒是出版建置的要求；沒有最佳化的測試建置慢 10 倍以上，上限放寬為 15 秒，
/// 仍足以擋下時間與長度平方成正比的寫法。
const TIME_LIMIT: Duration = Duration::from_secs(if cfg!(debug_assertions) { 15 } else { 2 });

/// L5：1 MB 的回覆與大量巢狀符號都在時限內完成，不會 stack overflow。
#[test]
fn large_and_hostile_input_is_fast() {
    let mb = |unit: &str| unit.repeat((1 << 20) / unit.len() + 1);
    let cases = [
        ("一般內容", mb(&format!("{RUNALL}\n\n"))),
        ("單行長文", mb("中文 word ")),
        ("引用", ">".repeat(5000) + "x"),
        ("引用（空白）", "> ".repeat(5000) + "x"),
        ("括號", "[".repeat(5000) + "x"),
        ("成對括號", "[".repeat(5000) + &"](u)".repeat(5000)),
        ("巢狀圖片", "![".repeat(100_000) + &"](u)".repeat(100_000)),
        ("星號", mb("*a_ ")),
        ("星號串", mb("*a**b***c_")),
        ("反引號", (1..1400).map(|n| "`".repeat(n) + " ").collect()),
        ("連結網址", mb("](a")),
        ("連結", mb("[a](b \"c")),
        ("角括號", mb("<a")),
        ("網址", mb("http://a(www.a(")),
        ("沒有通訊協定的網址", mb("www.a ")),
        ("空白實體", mb("&nbsp;")),
        ("網址後的實體", "http://a".to_string() + &mb("&b;")),
        ("連結內的空白實體", "![".repeat(1000) + &mb("&nbsp;") + &"](u)".repeat(1000)),
        ("程式碼長列", format!("```\n{}\n{}", mb("中⭐\u{fe0f}\t"), mb("a "))),
        ("清單", mb("- ") + "x"),
        ("清單項目", mb("- a\n")),
        ("表格列", "|a|b|\n|-|-|\n".to_string() + &"|x\n".repeat(20_000)),
        ("表格欄", format!("{0}\n{1}\n{0}\n{2}", "|a".repeat(10_000), "|-".repeat(10_000), "|x\n".repeat(10_000))),
    ];
    let mut slow = Vec::new();
    for (name, md) in cases {
        let start = cpu_time();
        let rows = render(&md, 100, ColorDepth::TrueColor);
        let took = cpu_time() - start;
        println!("{name}：{} bytes，{} 列，{took:?}", md.len(), rows.len());
        slow.extend((took >= TIME_LIMIT).then_some((name, took)));
    }
    assert!(slow.is_empty(), "{slow:?}");
}

/// 暫時區：短的內容與實際結果相同；過長時只轉換最後一段，表格等收完才顯示。
#[test]
fn preview_is_bounded() {
    let mut stream = MarkdownStream::new(40, ColorDepth::None);
    assert!(stream.push("甲 **乙** 丙").is_empty());
    assert_eq!(stream.preview(1024), ["甲 乙 丙"]);
    for i in 0..2000 {
        stream.push(&format!("字{i} "));
    }
    let (preview, full) = (stream.preview(1024), stream.clone().finish());
    assert!(preview.len() < 60 && full.len() > 200, "{} {}", preview.len(), full.len());
    let text = |rows: &[String]| rows.concat().replace(' ', "");
    assert!(text(&full).ends_with(&text(&preview)), "{preview:?}");

    let mut table = MarkdownStream::new(40, ColorDepth::None);
    table.push("| a | b |\n|---|---|\n");
    table.push(&"| 1 | 2 |\n".repeat(200));
    assert!(table.preview(1024).is_empty());
    assert!(table.finish().len() > 200);
}
