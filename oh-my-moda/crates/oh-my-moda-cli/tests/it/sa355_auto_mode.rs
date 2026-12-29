//! SA-355（REQ-316 FR-316-10、裁決 7）：Bash 核准選單的「切換 auto 模式」。
//!
//! 選後這一次執行，下一個 Bash 交由權限分類器（stub 收到分類請求）；狀態列顯示 auto。
//! 對照組選 `Yes` 時下一個 Bash 仍詢問。`disableAutoMode` 設定時沒有這一項。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{bash, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

const SIZE: (u16, u16) = (100, 40);
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const AUTO_LABEL: &str = "Yes, and switch to auto mode";

fn has(s: &Screen, text: &str) -> bool {
    s.lines().iter().any(|l| l.contains(text))
}

/// 主對話以外，stub 收到過權限分類器的請求。
fn classified(stub: &Stub) -> bool {
    (1..=stub.received()).any(|n| stub.request(n).to_string().contains(CLASSIFIER_MARK))
}

fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| has(s, "❯ 1.") && has(s, "esc to cancel"));
}

fn install_mytool(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join("mytool");
    std::fs::write(&path, "#!/bin/sh\necho \"$@\" >> runs.txt\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn runs(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("runs.txt")).map(|s| s.lines().count()).unwrap_or(0)
}

fn start(setup: impl FnOnce(&Sandbox), replies: Vec<Reply>) -> (Sandbox, Term, Arc<Stub>) {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    setup(&sb);
    let (stub, stub_port) = Stub::start(replies);
    let term = Term::start(&sb, stub_port, SIZE, &[]);
    (sb, term, stub)
}

/// 主對話：回合 1 的 bash 與結束文字；回合 2 的 bash（之後的分類請求由 `classifier` 回答）與結束文字。
fn replies(classifier: bool) -> Vec<Reply> {
    let mut out = vec![
        Reply::Json(vec![bash("b0", "./mytool x a")]),
        Reply::Json(vec![text("done0")]),
        Reply::Json(vec![bash("b1", "./mytool x b")]),
    ];
    if classifier {
        out.push(Reply::Json(vec![text("allow")]));
    }
    out.push(Reply::Json(vec![text("done1")]));
    out
}

/// 選第 3 項（切換 auto）：這一次執行；下一個 Bash 由分類器判斷，不出現選單；狀態列顯示 auto。
#[test]
fn auto_option_runs_this_one_and_hands_the_next_bash_to_the_classifier() {
    let (sb, mut term, stub) = start(|_| {}, replies(true));
    let dir = sb.path("proj");
    term.send("go\r");
    wait_menu(&term);
    assert!(has(&term.screen(), AUTO_LABEL), "第 3 項應為切換 auto");
    term.send("3");
    term.wait_done(1);
    assert_eq!(runs(&dir), 1, "選後這一次應執行");
    term.send("again\r");
    term.wait_done(2);
    assert_eq!(runs(&dir), 2, "下一個 Bash 由分類器放行並執行");
    assert!(!has(&term.screen(), "❯ 1."), "auto 模式下不得出現選單");
    assert!(has(&term.screen(), "auto mode on"), "狀態列應顯示 auto");
    let classified = classified(&stub);
    assert!(classified, "stub 應收到分類器請求");
}

/// 對照組：選 `Yes` 時，下一個 Bash 仍詢問，沒有分類請求。
#[test]
fn yes_keeps_asking_on_the_next_bash() {
    let (sb, mut term, stub) = start(|_| {}, replies(false));
    let dir = sb.path("proj");
    term.send("go\r");
    wait_menu(&term);
    term.send("1");
    term.wait_done(1);
    assert_eq!(runs(&dir), 1);
    term.send("again\r");
    wait_menu(&term);
    assert_eq!(runs(&dir), 1, "對照組：下一個 Bash 在核准前不得執行");
    term.send("1");
    term.wait_done(2);
    assert_eq!(runs(&dir), 2);
    let classified = classified(&stub);
    assert!(!classified, "對照組：選 Yes 不得進入分類器");
}

/// `disableAutoMode` 設定時，選單沒有切換 auto 這一項；其他選項不受影響。
#[test]
fn disable_auto_mode_removes_the_auto_option() {
    let (_sb, mut term, _stub) = start(
        |sb| sb.settings(json!({"disableAutoMode": "disable"})),
        vec![Reply::Json(vec![bash("b0", "./mytool x a")]), Reply::Json(vec![text("done0")])],
    );
    term.send("go\r");
    wait_menu(&term);
    assert!(!has(&term.screen(), "switch to auto mode"), "disableAutoMode 時不得提供 auto");
    assert!(has(&term.screen(), "don't ask again for: ./mytool x *"), "對照組：其他第 2 項仍提供");
}
