//! D-213（REQ-315 FR-315-01、06）：互動模式的助手回覆把 markdown 轉成樣式與表格。
//!
//! 在 PTY 上執行真正的 ommd，把輸出還原成畫面後判定；模型是 127.0.0.1 stub，HOME、cwd 皆隔離。
#![cfg(target_os = "linux")]

use crate::d213_support::screen::Attr;
use crate::d213_support::{stub, text, Sandbox};
use serde_json::{json, Value};
use crate::d213_support;

/// PM 並排實測用的內容（`stub.py` 的 `RUNALL`）。
const RUNALL: &str = include_str!("../fixtures/d213_runall.md");
const TRUECOLOR: (&str, &str) = ("COLORTERM", "truecolor");
const CODE: &str = "38;2;177;185;249";

fn runall_rows() -> Vec<&'static str> {
    vec![
        "● 標題一",
        "",
        "  標題二",
        "",
        "  一般文字，粗體、斜體、行內程式碼、~~刪除~~ 與 連結 (https://example.com/a)。",
        "",
        "  - 項目甲",
        "    - 巢狀乙",
        "  1. 第一",
        "  2. 第二",
        "",
        "  ▎ 引用文字",
        "",
        "  fn main() { let x = 1; } // 註解",
        "",
        "  ┌──────┬──────┐",
        "  │ 欄 A │ 欄 B │",
        "  ├──────┼──────┤",
        "  │ 甲   │ 乙   │",
        "  └──────┴──────┘",
        "",
        "  ---",
        "  結尾。",
    ]
}

/// AC-315-06：每一種元素的文字與樣式。
#[test]
fn ac_315_06_every_element_is_rendered() {
    let (_, port) = stub(vec![text(RUNALL)]);
    let tui = Sandbox::new().ask_done(port, 100, &[TRUECOLOR], "結尾。");
    let screen = tui.screen();
    assert_eq!(screen.reply("標題一"), runall_rows());
    let plain = Attr::default();
    let code = Attr { fg: Some(CODE.into()), ..plain.clone() };
    assert_eq!(screen.attr("標題一"), Attr { bold: true, italic: true, underline: true, ..plain.clone() });
    assert_eq!(screen.attr("標題二"), Attr { bold: true, ..plain.clone() });
    assert_eq!(screen.attr("粗體"), Attr { bold: true, ..plain.clone() });
    assert_eq!(screen.attr("斜體"), Attr { italic: true, ..plain.clone() });
    assert_eq!(screen.attr("行內程式碼"), code);
    assert_eq!(screen.attr("引用文字"), Attr { italic: true, ..plain.clone() });
    assert_eq!(screen.attr("│ 甲   │"), plain);
    assert_eq!(screen.attr("乙"), code, "儲存格內的樣式");
    assert_eq!(screen.attr("~~刪除~~"), plain);
    assert_eq!(screen.attr("結尾。"), plain);
}

/// 工具呼叫之前的中間文字走另一個出口，呈現必須相同。
#[test]
fn text_before_a_tool_call_is_rendered_the_same_way() {
    let first = json!([
        {"type": "text", "text": RUNALL},
        {"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "true"}}
    ]);
    let (_, port) = stub(vec![first]);
    let tui = Sandbox::new().ask_done(port, 100, &[TRUECOLOR], "● END");
    let mut rows = tui.screen().reply("標題一");
    rows.truncate(runall_rows().len());
    assert_eq!(rows, runall_rows());
}

/// AC-315-07：沒有配對的符號與程式碼區塊原樣顯示。
#[test]
fn ac_315_07_unpaired_markers_and_code_blocks_are_literal() {
    let md = "開頭 2 * 3 * 4 與 a_b_c 與 **未關閉\n\n```\n**x**\n# y\n```\n\n[文字](https://real.example/x)\n\nLAST";
    let (_, port) = stub(vec![text(md)]);
    let tui = Sandbox::new().ask_done(port, 100, &[TRUECOLOR], "LAST");
    let want = ["● 開頭 2 * 3 * 4 與 a_b_c 與 **未關閉", "", "  **x**", "  # y", "", "  文字 (https://real.example/x)", "", "  LAST"];
    let screen = tui.screen();
    assert_eq!(screen.reply("開頭"), want);
    assert_eq!(screen.attr("**未關閉"), Attr::default());
}

/// AC-315-07、L4：控制序列放在任何元素內都到不了終端。
#[test]
fn ac_315_07_control_sequences_never_reach_the_terminal() {
    let attacks = ["\x1b]0;D213T\x07", "\x1b[2J", "\x1b]52;c;RDIxMw==\x07", "\u{9b}2J", "\u{9d}0;D213T\u{9c}"];
    let mut md = String::from("FIRST\n\n");
    for a in attacks {
        md += &format!("# 標{a}題\n\n[連{a}結](https://e.example/{a}z)\n\n| 甲{a} | 乙 |\n|---|---|\n| 丙 | 丁{a} |\n\n```{a}\n碼{a}塊\n```\n\n");
    }
    md += "LAST";
    let (_, port) = stub(vec![text(&md)]);
    let tui = Sandbox::new().ask_done(port, 100, &[TRUECOLOR], "LAST");
    let screen = tui.screen();
    let rows = screen.reply("FIRST");
    for want in ["  標題", "  連結 (https://e.example/z)", "  │ 甲  │ 乙  │", "  │ 丙  │ 丁  │", "  碼塊"] {
        assert_eq!(rows.iter().filter(|r| *r == want).count(), attacks.len(), "{want:?}：\n{}", rows.join("\n"));
    }
    assert!(!screen.osc.iter().any(|o| o.contains("D213T") || o.starts_with("52")), "{:?}", screen.osc);
    let raw = tui.raw();
    assert!(!raw.contains("\x1b[2J") && !raw.contains(['\u{9b}', '\u{9d}']), "{raw:?}");
}

/// AC-315-08：40 欄終端的三欄中文表格，每格內容都在，沒有任何一列超過 40 欄。
#[test]
fn ac_315_08_a_wide_table_fits_a_narrow_terminal() {
    let cells = [
        ["項目名稱", "詳細說明文字", "備註"],
        ["第一個項目", "這是一段很長的中文內容用來測試折行", "甲乙丙丁戊己庚辛"],
        ["第二個項目", "短句", "子丑寅卯辰巳午未申酉"],
    ];
    let row = |r: &[&str; 3]| format!("| {} |\n", r.join(" | "));
    let md = format!("{}|---|---|---|\n{}{}\nLAST", row(&cells[0]), row(&cells[1]), row(&cells[2]));
    let (_, port) = stub(vec![text(&md)]);
    let tui = Sandbox::new().ask_done(port, 40, &[TRUECOLOR], "LAST");
    let screen = tui.screen();
    let rows = screen.reply("");
    // 每一列都以框線或縮排開頭；終端自動換行的列不會。
    assert!(rows.iter().skip(1).all(|r| r.is_empty() || r.starts_with("  ")), "{}", rows.join("\n"));
    let columns = |i: usize| -> String {
        if rows[0].contains('┌') {
            rows.iter().filter_map(|r| r.split('│').nth(i + 1)).map(str::trim).collect()
        } else {
            rows.iter().map(|r| r.trim()).collect()
        }
    };
    for r in cells {
        for (i, cell) in r.iter().enumerate() {
            assert!(columns(i).contains(cell), "缺少 {cell:?}：\n{}", rows.join("\n"));
        }
    }
    assert!(rows.iter().all(|r| console::measure_text_width(r) <= 40), "{}", rows.join("\n"));
}

/// AC-315-09：`-p`、`--output-format json`、會話紀錄、送給模型的內容與 `/copy` 都是原始 markdown。
#[test]
fn ac_315_09_raw_markdown_everywhere_else() {
    let (bodies, port) = stub(vec![text(RUNALL), text(RUNALL)]);
    let sb = Sandbox::new();
    let out = sb.piped(port, &["-p", "go"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("{RUNALL}\n"));
    let out = sb.piped(port, &["-p", "--output-format", "json", "go"]);
    let last: Value = serde_json::from_str(String::from_utf8(out.stdout).unwrap().lines().last().unwrap()).unwrap();
    assert_eq!(last["result"], json!(RUNALL));
    drop(bodies);

    let (bodies, port) = stub(vec![text(RUNALL)]);
    let sb = Sandbox::new();
    let mut tui = sb.ask_done(port, 100, &[TRUECOLOR], "結尾。");
    tui.send("/copy\r");
    tui.wait_for("輸入編號後");
    tui.send("w 3 full.md\r");
    tui.wait_for("寫入檔案：");
    assert_eq!(std::fs::read_to_string(sb.path("proj/full.md")).unwrap(), RUNALL);
    tui.send("again\r");
    tui.wait_for("● END");
    let encoded = json!(RUNALL).to_string();
    assert!(bodies.lock().unwrap()[1]["messages"].to_string().contains(&encoded));
    let saved = std::fs::read_dir(sb.path("sessions")).unwrap().flatten().map(|e| e.path());
    let saved: String = saved.filter(|p| p.is_file()).map(|p| std::fs::read_to_string(p).unwrap()).collect();
    assert!(saved.contains(&encoded), "會話紀錄沒有原始 markdown");
}

/// FR-315-01：256 色、16 色與 `NO_COLOR`。
#[test]
fn fr_315_01_color_depth_follows_the_environment() {
    for (envs, code) in [
        (&[("TERM", "xterm-256color")][..], Some("38;5;147")),
        (&[("TERM", "xterm")][..], Some("94")),
        (&[TRUECOLOR, ("NO_COLOR", "1")][..], None),
    ] {
        let (_, port) = stub(vec![text(RUNALL)]);
        let tui = Sandbox::new().ask_done(port, 100, envs, "結尾。");
        let screen = tui.screen();
        assert_eq!(screen.reply("標題一"), runall_rows(), "{envs:?}");
        assert_eq!(screen.attr("行內程式碼").fg.as_deref(), code, "{envs:?}");
        assert_eq!(screen.attr("粗體").bold, code.is_some(), "{envs:?}");
        assert_eq!(screen.attr("引用文字").italic, code.is_some(), "{envs:?}");
    }
}
