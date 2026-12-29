//! D-161：`/permission-mode` 接受 Claude Code 的模式名稱。
//!
//! 用 `touch <marker>` 作為判定命令；模型是 stub，第一個請求回 `bash(touch <marker>)`。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{bash, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::json;

const SIZE: (u16, u16) = (100, 40);

fn touch(marker: &str) -> serde_json::Value {
    bash("t1", &format!("touch '{marker}'"))
}

fn marker_path(sb: &Sandbox, marker: &str) -> std::path::PathBuf {
    sb.path("proj").join(marker)
}

fn marker_exists(sb: &Sandbox, marker: &str) -> bool {
    marker_path(sb, marker).exists()
}

fn screen_has(screen: &Screen, text: &str) -> bool {
    screen.lines().iter().any(|l| l.contains(text))
}

fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| {
        let lines = s.lines();
        lines.iter().any(|l| l.contains("❯ 1.")) && lines.iter().any(|l| l.contains("esc to cancel"))
    })
}

fn no_menu(term: &Term) {
    assert!(
        !screen_has(&term.screen(), "❯ 1."),
        "不應出現核准選單；畫面：\n{}",
        term.screen().lines().join("\n")
    );
}

/// 啟動互動行程；模型依序回覆 `replies`。
fn launch(sb: &Sandbox, replies: Vec<Reply>) -> Term {
    let (_stub, port) = Stub::start(replies);
    let mut cmd = sb.command(port, &["--interactive"]);
    Term::spawn(cmd, SIZE)
}

/// 發送訊息並等待模型回覆 `expect` 出現。
fn ask(term: &mut Term, msg: &str, expect: &str) {
    term.send(msg);
    term.wait("模型回覆", |s| screen_has(s, expect));
}

/// 發送斜線命令並等待確認訊息。
fn slash(term: &mut Term, cmd: &str, expect: &str) {
    term.send(cmd);
    term.wait("斜線命令確認", |s| screen_has(s, expect));
}

#[test]
fn accept_edits_executes_without_asking() {
    let sb = Sandbox::new();
    let mut term = launch(&sb, vec![Reply::Json(vec![touch("m1")]), Reply::Json(vec![text("done")])]);
    slash(&mut term, "/permission-mode acceptEdits\r", "Permission mode set to: AcceptEdits");
    ask(&mut term, "go\r", "done");
    assert!(marker_exists(&sb, "m1"), "acceptEdits 應直接執行 touch m1");
    no_menu(&term);
}

#[test]
fn default_after_accept_edits_asks_and_ctrl_d_refuses() {
    let sb = Sandbox::new();
    let mut term = launch(
        &sb,
        vec![
            Reply::Json(vec![touch("m1")]),
            Reply::Json(vec![text("done1")]),
            Reply::Json(vec![touch("m2")]),
            Reply::Json(vec![text("done2")]),
        ],
    );
    slash(&mut term, "/permission-mode acceptEdits\r", "Permission mode set to: AcceptEdits");
    ask(&mut term, "go\r", "done1");
    assert!(marker_exists(&sb, "m1"), "第一次 touch m1 應建立");

    slash(&mut term, "/permission-mode default\r", "Permission mode set to: Manual");
    // 第二次 touch m2：default 模式會詢問；Ctrl+D 拒絕後 m2 不應存在
    term.send("go2\r");
    wait_menu(&term);
    term.send("\x04"); // Ctrl+D 拒絕
    term.wait("拒絕後選單消失", |s| !screen_has(s, "❯ 1."));
    assert!(!marker_exists(&sb, "m2"), "default 模式詢問後拒絕，m2 不得建立");
}

#[test]
fn nosuch_and_bypasspermissions_still_ask() {
    for (arg, marker) in [
        ("/permission-mode nosuch\r", "m_nosuch"),
        ("/permission-mode bypassPermissions\r", "m_bypass"),
    ] {
        let sb = Sandbox::new();
        let mut term = launch(
            &sb,
            vec![Reply::Json(vec![touch(marker)]), Reply::Json(vec![text("done")])],
        );
        slash(&mut term, arg, "invalid permission mode");
        // 模式不變（仍是 default），送訊息會詢問
        term.send("go\r");
        wait_menu(&term);
        term.send("\x04");
        term.wait("拒絕後選單消失", |s| !screen_has(s, "❯ 1."));
        assert!(!marker_exists(&sb, marker), "{arg} 後 default 模式應詢問並拒絕，marker 不得建立");
    }
}

#[test]
fn auto_blocked_by_gate_still_asks() {
    let sb = Sandbox::new();
    sb.settings(json!({"disableAutoMode": "disable"}));
    let mut term = launch(
        &sb,
        vec![Reply::Json(vec![touch("m_auto")]), Reply::Json(vec![text("done")])],
    );
    slash(&mut term, "/permission-mode auto\r", "is disabled by the auto-mode gate");
    // auto 不切換，模式仍是 default；送訊息會詢問
    term.send("go\r");
    wait_menu(&term);
    term.send("\x04");
    term.wait("拒絕後選單消失", |s| !screen_has(s, "❯ 1."));
    assert!(!marker_exists(&sb, "m_auto"), "auto 受閘門擋下後應仍以 default 詢問，marker 不得建立");
}
