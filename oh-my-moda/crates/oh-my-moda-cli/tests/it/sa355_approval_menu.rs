//! SA-355（REQ-316 B 階段）：固定底部區的核准選單。
//!
//! 在 PTY 上執行真正的 ommd；以標記檔判斷命令有沒有執行，以模擬終端判定畫面。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::{flat, is_divider, Term};
use crate::d217_support::stub::*;
use crate::d217_support::{Sandbox, ESC};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use crate::d217_support;
use crate::d214_support;

const SIZE: (u16, u16) = (100, 30);
const PROCEED: &str = " Do you want to proceed?";
const MENU: [&str; 4] = [PROCEED, " ❯ 1. Yes", "   2. No", " tab to amend · esc to cancel"];
const DRAFTING: &str = " Send or clear your message to answer";

fn touch(marker: &str) -> Value {
    bash(marker, &format!("touch {marker}"))
}

/// 上分隔線之上的 `n` 列。
fn above_divider(screen: &Screen, n: usize) -> Vec<String> {
    let lines = screen.lines();
    let end = lines.iter().position(|l| is_divider(l)).unwrap_or(0);
    lines[end.saturating_sub(n)..end].to_vec()
}

fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| above_divider(s, 4) == MENU);
}

fn wait_row(term: &Term, row: &str) {
    term.wait(row, |s| above_divider(s, 4).iter().any(|l| l == row));
}

/// 送出 `go`，停在第一個選單。
fn asked(sb: &Sandbox, size: (u16, u16), calls: Vec<Value>) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(vec![Reply::Json(calls)]);
    let mut term = Term::start(sb, port, size, &[]);
    term.send("go\r");
    wait_menu(&term);
    (term, stub)
}

/// 按一個鍵；上下鍵等游標移動後才返回，下一個鍵不會同時送達（同時送達算草稿，FR-316-19）。
fn press(term: &mut Term, key: &str) {
    let cursor = |s: &Screen| above_divider(s, 4).iter().position(|l| l.starts_with(" ❯ "));
    let before = cursor(&term.screen());
    term.send(key);
    if ["\x1b[A", "\x1b[B", "\x0e", "\x10"].contains(&key) {
        term.wait("游標移動", |s| cursor(s).is_some_and(|at| Some(at) != before));
    }
}

/// 選單仍在、命令沒有執行、沒有新的請求。
fn still_asking(term: &Term, sb: &Sandbox, stub: &Stub, case: &str) {
    std::thread::sleep(Duration::from_millis(300));
    let rows = above_divider(&term.screen(), 4);
    assert_eq!(rows[0], PROCEED, "{case}：{rows:?}");
    assert!(!sb.ran("ran") && stub.received() == 1, "{case}");
}

#[test]
fn menu_replaces_the_progress_row_and_leaves_no_residue() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    let lines = term.screen().lines();
    let title = lines.iter().position(|l| l == "Bash command").expect("標題");
    assert_eq!(lines[title + 1], "    touch ran");
    assert!(!lines.iter().any(|l| l.contains("[y/n]")), "{lines:?}");
    term.send("\r");
    assert!(!result(&stub.request(2), "ran").contains("denied"));
    assert!(sb.ran("ran"));
    term.wait_done(1);
    let all = term.screen().all();
    assert!(!all.iter().any(|l| MENU.contains(&l.as_str())), "{}", all.join("\n"));
}

#[test]
fn keys_that_approve() {
    for keys in ["\r", "1", "\x1b[A\x1b[A\r", "\x1b[B\x1b[B\r", "\x0e\x10\r"] {
        let sb = Sandbox::new();
        let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
        // 每個按鍵分開送達。
        for key in split_keys(keys) {
            press(&mut term, key);
        }
        stub.request(2);
        assert!(sb.ran("ran"), "{keys:?}");
    }
}

fn split_keys(keys: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = keys;
    while !rest.is_empty() {
        let (key, tail) = rest.split_at(if rest.starts_with(ESC) { 3 } else { 1 });
        out.push(key);
        rest = tail;
    }
    out
}

/// FR-316-23：`No` 與 Esc 相同，中斷回合，其餘呼叫不執行。
#[test]
fn no_and_escape_interrupt_the_turn() {
    for keys in [&["2"][..], &["\x1b[B", "\r"], &[ESC]] {
        let sb = Sandbox::new();
        let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran"), touch("other")]);
        for key in keys {
            press(&mut term, key);
        }
        term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
        std::thread::sleep(Duration::from_millis(500));
        assert!(!sb.ran("ran") && !sb.ran("other"), "{keys:?}");
        assert_eq!(stub.received(), 1, "{keys:?}");
        assert!(!term.screen().lines().iter().any(|l| l == PROCEED), "{keys:?}：選單已移除");
        term.send("next\r");
        assert_complete(&stub.request(2));
    }
}

#[test]
fn unrelated_keys_do_not_answer() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    for key in ["y", "n", "9", " ", "\x1b[C"] {
        term.send(key);
        still_asking(&term, &sb, &stub, key);
        assert_eq!(above_divider(&term.screen(), 4), MENU, "{key:?}");
    }
}

/// FR-316-19、20：貼上的內容進輸入列；有草稿時按鍵都屬於草稿，清空後才能回答。
#[test]
fn pastes_and_drafts_never_answer() {
    for typed in ["1\r", "\x1b[200~1\x1b[201~"] {
        let sb = Sandbox::new();
        let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
        if typed.ends_with('\r') {
            // 一次送達的「1、Enter」是訊息，不是回答；送出後輸入列是空的。
            term.send(typed);
            still_asking(&term, &sb, &stub, typed);
            continue;
        }
        term.send(typed);
        wait_row(&term, DRAFTING);
        term.send("2");
        still_asking(&term, &sb, &stub, typed);
        term.send("\x7f");
        term.send("\x7f");
        wait_row(&term, " tab to amend · esc to cancel");
        std::thread::sleep(Duration::from_millis(600));
        term.send("1");
        stub.request(2);
        assert!(sb.ran("ran"));
    }
}

/// D-149：詢問之前打的字留在輸入列，不回答選單。
#[test]
fn text_typed_before_the_menu_stays_a_draft() {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"allow": ["Bash(sleep 1)"]}}));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("wait", "sleep 1"), touch("ran")])]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    stub.request(1);
    term.send("1");
    wait_row(&term, DRAFTING);
    still_asking(&term, &sb, &stub, "先輸入的 1");
    term.send(ESC);
    term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    assert!(!sb.ran("ran"));
    assert!(term.screen().lines().iter().any(|l| l == "❯ 1"), "草稿保留");
}

/// 最矮的終端仍看得到問題、全部選項與提示；縮放後選單重畫。
#[test]
fn menu_survives_small_sizes_and_resizing() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, (40, 10), vec![touch("ran")]);
    for size in [(100, 30), (50, 12), (40, 10), (120, 40)] {
        term.resize(size);
        wait_menu(&term);
    }
    term.send("\r");
    stub.request(2);
    assert!(sb.ran("ran"));
}

/// FR-316-27：縮到放不下底部區時改用文字詢問，仍需重新回答。
#[test]
fn falls_back_to_the_text_prompt() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    term.resize((18, 8));
    term.wait("文字詢問", |s| s.all().concat().contains("[y/n]"));
    assert!(!sb.ran("ran"));
    term.send("y\r");
    stub.request(2);
    assert!(sb.ran("ran"));
}

/// FR-316-11、K15：命中 `ask` 規則時顯示規則與來源，只有 `Yes`、`No`。
#[test]
fn ask_rules_show_the_rule_and_its_file() {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"ask": ["Bash(touch *)"]}}));
    let (term, _stub) = asked(&sb, SIZE, vec![touch("ran")]);
    let shown = flat(&term.screen().lines());
    assert!(shown.contains("命中ask規則\"Bash(touch*)\"（來源：") && shown.contains("settings.json）"), "{shown}");
}

/// M3：各工具的標題與問題。
#[test]
fn file_changes_name_the_file() {
    let sb = Sandbox::new();
    let path = sb.path("proj/n.txt");
    let call = json!({"type": "tool_use", "id": "w", "name": "write", "input": {"path": path, "content": "hi\n"}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    // 寫入新檔的選單有第 2 項（SA-355 B2a），四列視窗不足以包含問題，改以整個畫面判斷。
    term.wait("問題", |s| s.lines().iter().any(|l| l == " Do you want to create n.txt?"));
    term.wait("游標", |s| s.lines().iter().any(|l| l == " ❯ 1. Yes")); // 游標出現才接受回答（D-300）
    assert!(term.screen().lines().iter().any(|l| l == "Create file"));
    assert!(!path.exists());
    term.send("1");
    stub.request(2);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "hi\n");
}

/// AC-316-06 的選單版：Ctrl+C 中斷、Ctrl+D 只拒絕這一次。
#[test]
fn control_keys_in_the_menu() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    term.send("\x04");
    assert!(result(&stub.request(2), "ran").contains("denied"));
    assert!(!sb.ran("ran"));
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    term.send("\x03");
    term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!sb.ran("ran") && stub.received() == 1);
}
