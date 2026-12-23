//! D-200（REQ-315 FR-315-01～05）：使用者訊息、輸入列、分隔線、進度列、完成列、中斷列與模式列的樣式。
//!
//! 在 PTY 上執行真正的 ommd，把輸出還原成畫面後逐格判定；模型是 127.0.0.1 stub，HOME、cwd 皆隔離。
#![cfg(target_os = "linux")]

mod d213_support;

use d213_support::screen::{Attr, Screen};
use d213_support::{stub, text, Sandbox, Tui};
use serde_json::{json, Value};
use std::time::Duration;

const TRUECOLOR: (&str, &str) = ("COLORTERM", "truecolor");
const MUTED: &str = "38;2;168;168;168";
const DIVIDER: &str = "38;2;136;136;136";
const TEXT: &str = "38;2;255;255;255";
const ACCENT: &str = "38;2;215;119;87";
const GRAY_ROW: &str = "48;2;50;50;50";
const MODE_ROW: &str = "(shift+tab to cycle)";

fn fg(color: &str) -> Attr {
    Attr { fg: Some(color.to_string()), ..Attr::default() }
}

fn sleep_call(seconds: u32) -> Value {
    json!([{"type": "tool_use", "id": "t-sleep", "name": "bash", "input": {"command": format!("sleep {seconds}")}}])
}

/// 送出 `keys` 並等到畫面出現 `end`；先等前一回合的輸入列就緒。
fn send(tui: &mut Tui, keys: &str, end: &str) {
    std::thread::sleep(Duration::from_millis(300));
    tui.send(keys);
    tui.wait_for(end);
}

/// 檢查以 `❯ <start>` 開頭、共 `height` 列的使用者訊息，回傳去掉前綴與縮排的各列。
fn message(screen: &Screen, start: &str, height: usize, cols: usize) -> Vec<String> {
    let top = screen.find(&format!("❯ {start}"));
    let rows = screen.rows();
    for row in top..top + height {
        for col in 0..cols {
            assert_eq!(screen.at(row, col).bg.as_deref(), Some(GRAY_ROW), "{row},{col}：{}", rows.join("\n"));
        }
        assert_eq!(screen.at(row, 2).fg.as_deref(), Some(TEXT));
    }
    assert_eq!(screen.at(top, 0).fg.as_deref(), Some(MUTED));
    assert!(rows[top + 1..top + height].iter().all(|r| r.starts_with("  ")), "{}", rows.join("\n"));
    let after = top + height;
    assert_eq!(rows[after], "", "訊息與回覆之間空一列：{}", rows.join("\n"));
    assert!((0..cols).all(|col| screen.at(after, col) == Attr::default()), "空白列不得有底色");
    assert!(rows[after + 1].starts_with("● "), "只空一列：{}", rows.join("\n"));
    rows[top..after].iter().map(|r| r.trim_start_matches("❯ ").trim_start().to_string()).collect()
}

/// AC-315-01：一則、兩行、200 個中文字；縮成 60 欄後再送一則。
#[test]
fn ac_315_01_user_messages() {
    let sandbox = Sandbox::new();
    let replies = ["R-one", "R-two", "R-long", "R-narrow"].map(text).to_vec();
    let (bodies, port) = stub(replies);
    let mut tui = sandbox.start(port, 100, &[TRUECOLOR], "bypassPermissions");
    send(&mut tui, "hello\r", "● R-one");
    send(&mut tui, "\x1b[200~第一行\n第二行\x1b[201~\r", "● R-two");
    let long: String = ('\u{4e00}'..).take(200).collect();
    send(&mut tui, &format!("{long}\r"), "● R-long");
    let screen = tui.screen();
    assert_eq!(message(&screen, "hello", 1, 100), ["hello"]);
    assert_eq!(message(&screen, "第一行", 2, 100), ["第一行", "第二行"]);
    assert_eq!(message(&screen, "\u{4e00}", 5, 100).concat(), long);
    let reply = screen.find("● R-one");
    assert_eq!(screen.at(reply, 0), Attr::default(), "助手標記用預設前景色");
    tui.resize(60);
    send(&mut tui, &format!("narrow {}\r", "word ".repeat(20)), "● R-narrow");
    let rows = message(&tui.screen(), "narrow", 2, 60);
    assert_eq!(rows.join(" "), format!("narrow {}", "word ".repeat(20)).trim());
    let sent = bodies.lock().unwrap().last().unwrap()["messages"].to_string();
    assert!(sent.contains(&long) && sent.contains("第一行\\n第二行"), "送給模型的內容不變");
}

/// 訊息不能偽裝成助手回覆或核准詢問，控制序列不顯示。
#[test]
fn messages_cannot_imitate_other_rows() {
    let sandbox = Sandbox::new();
    let (_, port) = stub(vec![text("R-real")]);
    let mut tui = sandbox.start(port, 100, &[TRUECOLOR], "bypassPermissions");
    send(&mut tui, "\x1b[200~x\n● fake\nAllow this action? [y/n]:\x1b[201~\r", "● R-real");
    assert_eq!(message(&tui.screen(), "x", 3, 100), ["x", "● fake", "Allow this action? [y/n]:"]);
}

/// 第一個輸出是工具標頭時，同樣空一列。
#[test]
fn blank_row_before_a_tool_header() {
    let sandbox = Sandbox::new();
    let (_, port) = stub(vec![sleep_call(0)]);
    let tui = sandbox.ask(port, 100, &[TRUECOLOR], "● END");
    assert_eq!(message(&tui.screen(), "go", 1, 100), ["go"]);
}

/// 底部區各列的位置：（進度列、上分隔線、輸入列、下分隔線、模式列）。
fn bar(screen: &Screen) -> [usize; 5] {
    let rows = screen.rows();
    let mode = rows.iter().rposition(|r| r.contains(MODE_ROW)).unwrap();
    let lower = rows[..mode].iter().rposition(|r| r.starts_with("───")).unwrap();
    let upper = rows[..lower].iter().rposition(|r| r.starts_with("───")).unwrap();
    [upper - 1, upper, upper + 1, lower, mode]
}

/// AC-315-02：閒置、有草稿、工作中，以及完成列。
#[test]
fn ac_315_02_input_dividers_and_progress() {
    let sandbox = Sandbox::new();
    let (_, port) = stub(vec![sleep_call(3)]);
    let mut tui = sandbox.start(port, 100, &[TRUECOLOR], "bypassPermissions");
    tui.wait_for(MODE_ROW);
    let check = |tui: &Tui, prompt: Attr| {
        let screen = tui.screen();
        let [progress, upper, input, lower, _] = bar(&screen);
        assert_eq!(screen.at(input, 0), prompt);
        assert_eq!(screen.at(input, 2), Attr::default(), "輸入的文字為預設色");
        for divider in [upper, lower] {
            assert!((0..100).all(|col| screen.at(divider, col) == fg(DIVIDER)));
        }
        assert!(!tui.raw().contains("\x1b[32m"), "不得有綠色");
        (screen, progress)
    };
    check(&tui, Attr::default());
    send(&mut tui, "draft", "❯ draft");
    check(&tui, Attr::default());
    send(&mut tui, "\r", "● Bash(sleep");
    send(&mut tui, "next", "❯ next");
    let (screen, progress) = check(&tui, fg(MUTED));
    let row = &screen.rows()[progress];
    let paren = row.chars().position(|c| c == '(').unwrap_or_else(|| panic!("{row}"));
    assert!((0..paren - 1).filter(|c| *c != 1).all(|col| screen.at(progress, col) == fg(ACCENT)), "{row}");
    assert!((paren..row.chars().count()).all(|col| screen.at(progress, col) == fg(MUTED)), "{row}");
    tui.wait_for(" · done ");
    let (screen, _) = check(&tui, Attr::default());
    let done = screen.rows().iter().rposition(|r| r.contains(" · done ")).unwrap();
    assert_eq!((screen.at(done, 0), screen.at(done, 4)), (fg(MUTED), fg(MUTED)));
}

/// FR-315-04 中斷列；排隊中的訊息（FR-308-02）為次要色，前綴相同。
#[test]
fn interrupted_and_queued_rows() {
    let sandbox = Sandbox::new();
    let (_, port) = stub(vec![sleep_call(20), text("R-a"), sleep_call(20)]);
    let mut tui = sandbox.ask(port, 100, &[TRUECOLOR], "● Bash(sleep");
    send(&mut tui, "queued one\r", "  ⎿  Queued");
    send(&mut tui, "queued two\r", "❯ queued two");
    let screen = tui.screen();
    for (row, col) in [("❯ queued one", 0), ("❯ queued two", 4), ("  ⎿  Queued", 2)] {
        let background = row.starts_with('❯').then(|| GRAY_ROW.to_string());
        assert_eq!(screen.at(screen.find(row), col), Attr { bg: background.clone(), ..fg(MUTED) }, "{row}");
        assert_eq!(screen.at(screen.find(row), 99).bg, background, "{row}");
    }
    send(&mut tui, "\x1b", "● R-a");
    let screen = tui.screen();
    let (one, two) = (screen.find("❯ queued one"), screen.find("❯ queued two"));
    assert_eq!(two, one + 2, "兩則之間空一列：{}", screen.rows().join("\n"));
    assert_eq!(screen.at(one + 1, 0), Attr::default());
    assert_eq!(message(&screen, "queued two", 1, 100), ["queued two"]);
    let interrupted = Attr { italic: true, ..fg(MUTED) };
    assert_eq!(screen.attr("Interrupted · by user (keyboard)"), interrupted);
}

/// AC-315-03：各模式的名稱與其後文字。
#[test]
fn ac_315_03_mode_colors() {
    let (_, port) = stub(vec![]);
    for (mode, name, color) in [
        ("bypassPermissions", "⏵⏵ bypass permissions on", "38;2;255;107;128"),
        ("acceptEdits", "⏵⏵ accept edits on", "38;2;175;135;255"),
        ("plan", "⏸ plan mode on", "38;2;72;150;140"),
        ("auto", "⏵⏵ auto mode on", "38;2;255;193;7"),
        ("dontAsk", "⏵⏵ don't ask on", "38;2;255;107;128"),
        ("default", "⏵⏵", MUTED),
    ] {
        let tui = Sandbox::new().start(port, 100, &[TRUECOLOR], mode);
        tui.wait_for(MODE_ROW);
        let screen = tui.screen();
        assert_eq!(screen.attr(name), fg(color), "{mode}");
        assert_eq!(screen.attr("(shift+tab to cycle) esc to interrupt 0 agents"), fg(MUTED), "{mode}");
    }
}

/// 走過訊息、工作中、中斷與完成後的完整輸出。
fn tour(envs: &[(&str, &str)]) -> (Tui, Sandbox) {
    let sandbox = Sandbox::new();
    let (_, port) = stub(vec![text("R-a"), sleep_call(20)]);
    let mut tui = sandbox.ask(port, 100, envs, "● R-a");
    send(&mut tui, "second\r", "● Bash(sleep");
    send(&mut tui, "\x1b", "Interrupted");
    (tui, sandbox)
}

/// AC-315-04：256 色、16 色與 `NO_COLOR`。
#[test]
fn ac_315_04_degraded_colors() {
    let (tui, _sandbox) = tour(&[]);
    let raw = tui.raw();
    assert!(!raw.contains("38;2") && !raw.contains("48;2"), "256 色不得有 24 位元色");
    let screen = tui.screen();
    let row = screen.find("❯ second");
    assert!((0..100).all(|col| screen.at(row, col).bg.as_deref() == Some("48;5;236")));
    assert_eq!((screen.at(row, 0).fg.as_deref(), screen.at(row, 2).fg.as_deref()), (Some("38;5;248"), Some("38;5;231")));
    assert_eq!(screen.attr("⏵⏵ bypass permissions on"), fg("38;5;211"));

    let (tui, _sandbox) = tour(&[("TERM", "xterm")]);
    let raw = tui.raw();
    assert!(!raw.contains("38;5") && !raw.contains("48;") && !raw.contains("38;2"), "16 色");
    let screen = tui.screen();
    assert_eq!(screen.at(screen.find("❯ second"), 0), fg("90"));

    let (tui, _sandbox) = tour(&[TRUECOLOR, ("NO_COLOR", "1")]);
    let screen = tui.screen();
    let styled = (0..90).flat_map(|r| (0..100).map(move |c| (r, c))).find(|(r, c)| screen.at(*r, *c) != Attr::default());
    assert_eq!(styled, None, "{}", screen.rows().join("\n"));
    assert!(screen.rows().contains(&"❯ second".to_string()) && screen.rows().contains(&"● R-a".to_string()));
}

/// 最窄的底部區（20 欄）與放不下底部區的 18 欄：不 panic，內容都在。
#[test]
fn narrow_terminals() {
    for cols in [20, 18] {
        let sandbox = Sandbox::new();
        let (_, port) = stub(vec![text("R-a")]);
        let mut tui = sandbox.start(port, cols, &[TRUECOLOR], "bypassPermissions");
        send(&mut tui, "中文👩\u{200d}💻abc 測試一二三四五六七\r", "● R-a");
        if cols == 20 {
            assert_eq!(message(&tui.screen(), "中文", 2, 20).concat().replace(' ', ""), "中文👩\u{200d}💻abc測試一二三四五六七");
        }
        send(&mut tui, "again\r", "● END");
    }
}
