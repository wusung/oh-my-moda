//! D-337（REQ-191 FR-191-13、AC-191-12～19）：背景命令結束時通知模型。
//!
//! 互動測試的背景命令等到測試建立 `proj/go` 才結束，不依賴時間。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{bash, blocks, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

const ALLOW: [&str; 2] = ["--permission-mode", "bypassPermissions"];
const UNTIL_GO: &str = "until [ -e go ]; do sleep 0.1; done";

fn background(command: &str) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": "bg", "name": "bash",
                            "input": {"command": command, "run_in_background": true}})])
}

fn say(t: &str) -> Reply {
    Reply::Json(vec![text(t)])
}

/// 請求中所有背景命令通知。
fn notices(body: &Value) -> Vec<String> {
    let texts = blocks(body).into_iter().filter_map(|(_, b)| b["text"].as_str().map(str::to_string));
    texts.flat_map(|t| t.split("<task-notification>").skip(1).map(str::to_string).collect::<Vec<_>>()).collect()
}

fn has_text(body: &Value, wanted: &str) -> bool {
    blocks(body).iter().any(|(_, b)| b["text"].as_str().is_some_and(|t| t.contains(wanted)))
}

fn print(replies: Vec<Reply>) -> Arc<Stub> {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(replies);
    assert!(sb.print(port, &[&["-p", "go"], &ALLOW[..]].concat(), &[]), "結束碼應為 0");
    stub
}

/// AC-191-12、17：下一個請求收到一則，之後的請求仍看得到同一則、沒有重複。
#[test]
fn a_finished_command_is_announced_once_in_the_same_turn() {
    let stub = print(vec![
        background("true"),
        Reply::Json(vec![bash("t2", "sleep 2")]),
        Reply::Json(vec![bash("t3", "echo hi")]),
        say("done"),
    ]);
    assert_eq!(stub.received(), 4);
    for n in [3, 4] {
        let found = notices(&stub.request(n));
        assert_eq!(found.len(), 1, "第 {n} 個請求：{found:?}");
        assert!(found[0].contains("<status>completed</status>"), "{found:?}");
        assert!(found[0].contains("Background command \"true\" completed (exit code 0)</summary>"), "{found:?}");
        assert!(found[0].contains(".out</output-file>"), "{found:?}");
    }
}

/// AC-191-13。
#[test]
fn a_failed_command_reports_its_exit_code() {
    let stub = print(vec![background("exit 3"), Reply::Json(vec![bash("t2", "sleep 2")]), say("done")]);
    let found = notices(&stub.request(3));
    assert!(found.len() == 1 && found[0].contains("<status>failed</status>"), "{found:?}");
    assert!(found[0].contains("\"exit 3\" failed with exit code 3</summary>"), "{found:?}");
}

/// AC-191-16：`-p` 回答之後才結束的命令不再送請求。對照：上面兩項在回答之前結束。
#[test]
fn a_command_that_outlives_the_answer_sends_nothing() {
    let stub = print(vec![background("sleep 2; touch ended"), say("done")]);
    assert_eq!(stub.received(), 2);
    assert!(notices(&stub.request(2)).is_empty());
}

/// AC-191-16：子代理執行期間，主對話的命令結束，通知仍送到主對話，不送給子代理。
#[test]
fn a_subagent_does_not_take_the_notice_of_the_main_conversation() {
    let call = json!({"type": "tool_use", "id": "sub", "name": "Agent",
                      "input": {"description": "d", "prompt": "SUB-PROMPT", "subagent_type": "general-purpose"}});
    let stub = print(vec![
        background("true"),
        Reply::Json(vec![call]),
        Reply::Json(vec![bash("t3", "sleep 2")]),
        say("SUB-ANSWER"),
        say("done"),
    ]);
    let (sub, main) = (stub.request(4), stub.request(5));
    assert!(has_text(&sub, "SUB-PROMPT") && notices(&sub).is_empty(), "{sub:#}");
    assert!(!has_text(&main, "SUB-PROMPT"), "{main:#}");
    assert_eq!(notices(&main).len(), 1, "{main:#}");
}

/// 送出 `go`，模型啟動背景命令後回答。
fn start(sb: &Sandbox, command: &str, then: Vec<Reply>) -> (Arc<Stub>, Term) {
    let (stub, port) = Stub::start([vec![background(command), say("started")], then].concat());
    let mut term = Term::start(sb, port, (170, 40), &ALLOW);
    term.send("go\r");
    term.wait_done(1);
    (stub, term)
}

fn finish(sb: &Sandbox) {
    std::fs::write(sb.path("proj/go"), "").unwrap();
}

fn wait_text(term: &Term, wanted: &str) {
    term.wait(wanted, |s| s.all().iter().any(|l| l.contains(wanted)));
}

/// AC-191-17、18：閒置時結束，自動送出一個請求；畫面只有一行摘要；之後的請求沒有重複。
#[test]
fn an_idle_conversation_is_woken() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, UNTIL_GO, vec![say("noted"), say("again")]);
    assert_eq!(stub.received(), 2);
    finish(&sb);
    let woken = notices(&stub.request(3));
    assert!(woken.len() == 1 && woken[0].contains("completed (exit code 0)</summary>"), "{woken:?}");
    term.wait_done(2);
    {
        let screen = term.screen();
        let shown = screen.all().iter().filter(|l| l.contains("completed (exit code 0)")).count();
        assert_eq!(shown, 1, "{:#?}", screen.all());
        assert!(!screen.all().iter().any(|l| l.contains("task-notification")), "{:#?}", screen.all());
    }
    term.send("next\r");
    let next = stub.request(4);
    assert!(has_text(&next, "next"), "{next:#}");
    assert_eq!(notices(&next).len(), 1, "{next:#}");
}

/// AC-191-18：打到一半的字保留，之後照常送出。
#[test]
fn half_typed_text_survives_the_notice() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, UNTIL_GO, vec![say("noted")]);
    term.send("half typed");
    wait_text(&term, "❯ half typed");
    finish(&sb);
    let woken = stub.request(3);
    assert!(notices(&woken).len() == 1 && !has_text(&woken, "half typed"), "{woken:#}");
    term.wait_done(2);
    term.wait("打到一半的字", |s| s.lines().iter().any(|l| l.contains("❯ half typed")));
    term.send("\r");
    assert!(has_text(&stub.request(4), "half typed"));
}

/// AC-191-19：`/clear` 之後結束，只顯示摘要；下一個請求是使用者的訊息，而且不含通知。
#[test]
fn after_clear_the_result_is_only_shown() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, UNTIL_GO, vec![]);
    // 模擬終端不支援清除整個畫面，改看送出的控制序列。
    let clears = |term: &Term| term.raw().windows(4).filter(|w| w == b"\x1b[2J").count();
    let before = clears(&term);
    term.send("/clear\r");
    term.wait("清除畫面", |_| clears(&term) > before);
    finish(&sb);
    wait_text(&term, "not added to this one");
    wait_text(&term, "completed (exit code 0)");
    std::thread::sleep(Duration::from_secs(1)); // 給錯誤的自動請求時間送出
    assert_eq!(stub.received(), 2);
    term.send("next\r");
    let next = stub.request(3);
    assert!(has_text(&next, "next") && notices(&next).is_empty(), "{next:#}");
}

/// AC-191-18：使用者以 `/tasks` 停止的命令不喚醒對話，下一則訊息的請求才含通知。
#[test]
fn a_command_stopped_by_the_user_waits_for_the_next_message() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, "sleep 300", vec![]);
    term.send("/tasks\r");
    wait_text(&term, "背景命令（x 停止");
    term.send("x");
    wait_text(&term, "停止背景命令？");
    term.send("\r");
    wait_text(&term, "已停止背景命令");
    std::thread::sleep(Duration::from_secs(1)); // 給錯誤的自動請求時間送出
    assert_eq!(stub.received(), 2);
    term.send("next\r");
    let next = stub.request(3);
    let found = notices(&next);
    assert!(has_text(&next, "next") && found.len() == 1, "{next:#}");
    assert!(found[0].contains("<status>killed</status>") && found[0].contains("was stopped by user</summary>"), "{found:?}");
}
