//! SA-355（REQ-316 FR-316-11、12、16、25）：「不再詢問」的會話規則與存檔。
//!
//! 在 PTY 上執行真正的 ommd（xterm，固定底部區的選單）；模型是 stub，webfetch 的目標是另一個本機 server，
//! 以連線數判斷有沒有實際請求。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const SIZE: (u16, u16) = (100, 40);
/// 第 2 項的文字（WebFetch 主機，本機 server 的主機是 127.0.0.1）。
const SAVE_HOST: &str = "Yes, and don't ask again for 127.0.0.1";

fn has(s: &Screen, text: &str) -> bool {
    s.lines().iter().any(|l| l.contains(text))
}

/// 本機 HTTP server：回 200，並計算收到的請求數。
fn fetch_server() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    std::thread::spawn(move || {
        for mut conn in listener.incoming().flatten() {
            let mut buf = [0u8; 4096];
            let _ = conn.read(&mut buf);
            seen.fetch_add(1, Ordering::SeqCst);
            let _ = conn.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok");
        }
    });
    (port, hits)
}

fn fetch(id: &str, url: String) -> Value {
    json!({"type": "tool_use", "id": id, "name": "webfetch", "input": {"url": url}})
}

fn url(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{port}{path}")
}

/// 選單出現且游標已到第 1 項後才返回；按鍵必須在此之後送出。
fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| has(s, "❯ 1.") && has(s, "esc to cancel"));
}

struct Run {
    sb: Sandbox,
    fetches: Arc<AtomicUsize>,
    stub: Arc<Stub>,
    term: Term,
}

/// `replies` 由取得的本機 server 埠號產生（URL 需要它）。
fn run(setup: impl FnOnce(&Sandbox), replies: impl FnOnce(u16) -> Vec<Reply>) -> Run {
    let sb = Sandbox::new();
    setup(&sb);
    let (port, fetches) = fetch_server();
    let (stub, stub_port) = Stub::start(replies(port));
    let term = Term::start(&sb, stub_port, SIZE, &[]);
    Run { sb, fetches, stub, term }
}

/// 第一回合：`/a` 的請求；第二回合：`/b`（同主機）。
fn two_turns(port: u16) -> Vec<Reply> {
    vec![
        Reply::Json(vec![fetch("f1", url(port, "/a"))]),
        Reply::Json(vec![text("done1")]),
        Reply::Json(vec![fetch("f2", url(port, "/b"))]),
        Reply::Json(vec![text("done2")]),
    ]
}

/// 同一會話兩回合：第一回合選第 2 項，第二回合同主機不再詢問；存檔成功。
#[test]
fn save_option_applies_in_the_next_turn_and_is_written() {
    let mut r = run(|_| {}, two_turns);
    r.term.send("go\r");
    wait_menu(&r.term);
    r.term.wait("第 2 項", |s| has(s, SAVE_HOST));
    r.term.send("2");
    r.term.wait_done(1);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 1, "第一回合應請求一次");
    r.term.send("again\r");
    r.term.wait_done(2);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 2, "第二回合同主機不再詢問，應直接請求");
    assert!(!has(&r.term.screen(), "❯ 1."), "第二回合不應出現選單");
    let saved = std::fs::read_to_string(r.sb.path("proj/.claude/settings.local.json")).unwrap();
    assert!(saved.contains("WebFetch(domain:127.0.0.1)"), "{saved}");
    assert!(r.stub.received() >= 4);
}

/// 對照組：第一回合選 `Yes`（只放行一次），第二回合仍詢問。
#[test]
fn yes_allows_only_once_and_the_next_turn_asks_again() {
    let mut r = run(|_| {}, two_turns);
    r.term.send("go\r");
    wait_menu(&r.term);
    r.term.send("1");
    r.term.wait_done(1);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 1);
    r.term.send("again\r");
    wait_menu(&r.term);
    assert!(has(&r.term.screen(), SAVE_HOST), "對照組：第二回合應再詢問並提供第 2 項");
    r.term.send("1");
    r.term.wait_done(2);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 2);
    assert!(!r.sb.path("proj/.claude/settings.local.json").exists(), "選 Yes 不存檔");
}

/// 存檔失敗（`.claude` 不可寫）：規則仍在本次會話有效，並顯示未存檔的警告。
#[test]
fn failed_save_still_applies_for_the_session_and_warns() {
    let mut r = run(
        |sb| {
            let dir = sb.path("proj/.claude");
            std::fs::create_dir_all(&dir).unwrap();
            let mut perms = std::fs::metadata(&dir).unwrap().permissions();
            std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o555);
            std::fs::set_permissions(&dir, perms).unwrap();
        },
        two_turns,
    );
    r.term.send("go\r");
    wait_menu(&r.term);
    r.term.send("2");
    r.term.wait_done(1);
    r.term.wait("未存檔的警告", |s| has(s, "未存檔"));
    r.term.send("again\r");
    r.term.wait_done(2);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 2, "會話內規則仍生效");
    assert!(!has(&r.term.screen(), "❯ 1."));
    // 測試結束前恢復權限，讓暫存目錄可以刪除。
    let dir = r.sb.path("proj/.claude");
    let mut perms = std::fs::metadata(&dir).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    let _ = std::fs::set_permissions(&dir, perms);
}

/// deny 優先：設定檔的 deny 命中時不請求、不詢問，即使之後有會話規則的 allow。
#[test]
fn deny_wins_over_the_session_rule() {
    let mut r = run(
        |sb| sb.settings(json!({"permissions": {"deny": ["WebFetch(domain:127.0.0.1)"]}})),
        |port| vec![Reply::Json(vec![fetch("f1", url(port, "/a"))]), Reply::Json(vec![text("done1")])],
    );
    r.term.send("go\r");
    r.term.wait_done(1);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 0, "deny 命中時不得連線");
    assert!(!has(&r.term.screen(), "❯ 1."), "deny 不詢問");
}

/// ask 優先：設定檔的 ask 命中時，第 2 項不提供（新增 allow 不會放行），每次都詢問。
#[test]
fn ask_rule_offers_no_save_option() {
    let mut r = run(
        |sb| sb.settings(json!({"permissions": {"ask": ["WebFetch(domain:127.0.0.1)"]}})),
        |port| vec![Reply::Json(vec![fetch("f1", url(port, "/a"))]), Reply::Json(vec![text("done1")])],
    );
    r.term.send("go\r");
    wait_menu(&r.term);
    assert!(!has(&r.term.screen(), "don't ask again"), "ask 規則命中時不得提供第 2 項");
    r.term.send("1");
    r.term.wait_done(1);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 1);
}

/// 同一批兩個 WebFetch：選第 2 項後，同批的第二個呼叫不再詢問（FR-316-25）。
#[test]
fn same_batch_second_call_is_not_asked_after_the_save_option() {
    let mut r = run(
        |_| {},
        |port| vec![Reply::Json(vec![fetch("f1", url(port, "/a")), fetch("f2", url(port, "/b"))]), Reply::Json(vec![text("done1")])],
    );
    r.term.send("go\r");
    wait_menu(&r.term);
    r.term.send("2");
    r.term.wait_done(1);
    assert_eq!(r.fetches.load(Ordering::SeqCst), 2, "同批兩個呼叫都應執行");
    assert!(!has(&r.term.screen(), "❯ 1."), "同批第二個呼叫不應再詢問");
}
