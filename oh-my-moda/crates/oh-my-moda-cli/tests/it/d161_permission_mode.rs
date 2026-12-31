//! D-161：互動模式的 `/permission-mode` 接受 Claude Code 的模式名稱。以下一個命令的實際行為判定，模型是本機 stub。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{bash, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::json;

const SIZE: (u16, u16) = (100, 40);

/// 每個回合執行一次 `touch <檔名>`。
fn launch(sb: &Sandbox, files: &[&str]) -> Term {
    let turn = |file: &&str| [Reply::Json(vec![bash(file, &format!("touch {file}"))]), Reply::Json(vec![text("END")])];
    let (_, port) = Stub::start(files.iter().flat_map(turn).collect());
    Term::start(sb, port, SIZE, &[])
}

fn slash(term: &mut Term, command: &str, reply: &str) {
    term.send(&format!("{command}\r"));
    term.wait(reply, |s| s.lines().iter().any(|l| l.contains(reply)));
}

/// 第 `turn` 個回合會詢問；以 Ctrl+D 拒絕後沒有執行。
fn asks(term: &mut Term, sb: &Sandbox, file: &str, turn: usize) {
    term.send("go\r");
    term.wait("核准選單", |s| s.lines().iter().any(|l| l == " ❯ 1. Yes"));
    assert!(!sb.path("proj").join(file).exists(), "{file}：詢問時還沒執行");
    term.send("\x04");
    term.wait_done(turn);
    assert!(!sb.path("proj").join(file).exists(), "{file}：拒絕後不執行");
}

#[test]
fn accept_edits_and_default_take_effect() {
    let sb = Sandbox::new();
    let mut term = launch(&sb, &["m1", "m2"]);
    slash(&mut term, "/permission-mode acceptEdits", "Permission mode set to: AcceptEdits");
    term.send("go\r");
    term.wait_done(1); // 有詢問就不會結束
    assert!(sb.path("proj/m1").exists());
    slash(&mut term, "/permission-mode default", "Permission mode set to: Manual");
    asks(&mut term, &sb, "m2", 2);
}

#[test]
fn rejected_names_keep_the_mode() {
    for (name, reply) in [
        ("nosuch", "invalid permission mode"),
        ("bypassPermissions", "cannot be changed in-session"),
        ("dontAsk", "cannot be changed in-session"),
    ] {
        let sb = Sandbox::new();
        let mut term = launch(&sb, &["m"]);
        slash(&mut term, &format!("/permission-mode {name}"), reply);
        asks(&mut term, &sb, "m", 1);
    }
}

#[test]
fn auto_is_refused_while_disabled() {
    let sb = Sandbox::new();
    sb.settings(json!({"disableAutoMode": "disable"}));
    let mut term = launch(&sb, &["m"]);
    slash(&mut term, "/permission-mode auto", "is disabled by the auto-mode gate");
    slash(&mut term, "/permission-mode", "Current permission mode: Manual");
    asks(&mut term, &sb, "m", 1);
}
