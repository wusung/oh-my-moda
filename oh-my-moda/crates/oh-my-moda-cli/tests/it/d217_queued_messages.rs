//! D-217、D-218 與 D-198（排隊訊息）的交會：中斷後立即送出佇列時，歷史先補齊，排隊訊息在最後；
//! 詢問中的 Esc 只拒絕並中斷，不動佇列與草稿。
//!
//! 在 PTY 上執行真正的 ommd，以 stub 收到的請求判定。不依賴 tmux。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use crate::d217_support;

/// 排入一則 `queued`，並在輸入列留下草稿 `dr`。
fn queue_and_draft(tui: &mut Tui) {
    tui.send("queued\r");
    tui.wait("排入", || queued(tui));
    tui.send("dr");
    tui.wait("草稿", || drafted(tui));
}

fn queued(tui: &Tui) -> bool {
    let screen = tui.screen();
    screen.contains("❯ queued") && screen.contains("⎿  Queued")
}

fn drafted(tui: &Tui) -> bool {
    tui.screen().lines().any(|l| l.trim_end() == "❯ dr")
}

/// 草稿沒有變：接著打 `aft` 送出，第 `n` 個請求的最後一則是 `draft`。
fn assert_draft(tui: &mut Tui, stub: &Stub, n: usize) {
    tui.wait("草稿仍在輸入列", || drafted(tui));
    tui.send("aft\r");
    let body = stub.request(n);
    assert_complete(&body);
    assert_eq!(blocks(&body).last().unwrap().1["text"], "draft", "{body:#}");
    assert_eq!(count_text(&body, "queued"), 1, "{body:#}");
}

/// 請求的結尾依序為 `id` 的工具結果、中斷說明、排隊訊息，各一次。
fn assert_order(body: &Value, id: &str) {
    assert_complete(body);
    let all = blocks(body);
    let [.., (_, result), (_, note), (_, message)] = all.as_slice() else { panic!("{body:#}") };
    assert_eq!((&result["tool_use_id"], &note["text"], &message["text"]), (&json!(id), &json!(TOOL_NOTE), &json!("queued")), "{body:#}");
    let notes = count_text(body, TOOL_NOTE) + count_text(body, NOTE);
    assert_eq!((notes, count_text(body, "queued")), (1, 1), "{body:#}");
}

/// 工具執行中按 Esc 或 Ctrl+C。
#[test]
fn queue_follows_the_interrupted_tool() {
    for key in [ESC, CTRL_C] {
        for wire in [Reply::Json, Reply::Sse] {
            let sb = Sandbox::new();
            let (stub, port) = Stub::start(vec![wire(vec![bash("t1", "touch started; sleep 20")])]);
            let mut tui = Tui::start(&sb, port, BAR, &["--permission-prompts", "auto"]);
            tui.send("go\r");
            tui.wait("命令開始執行", || sb.ran("started"));
            queue_and_draft(&mut tui);
            tui.send(key);
            let body = stub.request(2);
            assert_order(&body, "t1");
            assert!(result(&body, "t1").contains("partial"), "{body:#}");
            assert_draft(&mut tui, &stub, 3);
            assert_eq!(tui.count("Interrupted · "), 1);
        }
    }
}

/// 第一個命令執行期間排入訊息並留下草稿，停在第二個命令的詢問。
fn asked(sb: &Sandbox) -> (Tui, Arc<Stub>) {
    sb.settings(json!({"permissions": {"allow": ["Bash(sleep 3)"]}}));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("wait", "sleep 3"), bash("ran", "touch ran")])]);
    let mut tui = Tui::start(sb, port, BAR, &[]);
    tui.send("go\r");
    stub.request(1);
    queue_and_draft(&mut tui);
    tui.wait_menu("Bash command", 1);
    (tui, stub)
}

/// 詢問中按 Esc 或 Ctrl+C：不執行、不再詢問，佇列原樣送出，草稿留在輸入列。
#[test]
fn queue_follows_the_refused_prompt() {
    for key in [ESC, CTRL_C] {
        let sb = Sandbox::new();
        let (mut tui, stub) = asked(&sb);
        assert!(queued(&tui), "詢問期間佇列不變：\n{}", tui.screen());
        tui.send(key);
        let body = stub.request(2);
        assert_order(&body, "ran");
        assert!(result(&body, "ran").contains("not executed"), "{body:#}");
        assert_draft(&mut tui, &stub, 3);
        std::thread::sleep(Duration::from_millis(300)); // 多出的詢問或請求也要抓到
        assert_eq!((tui.count("Bash command"), tui.count("Interrupted · "), stub.received()), (1, 1, 3));
        assert!(!sb.ran("ran"));
    }
}

/// 詢問中的 ↑ 在草稿裡不取回佇列；只拒絕這一次的回答不影響佇列與草稿。
#[test]
fn answering_a_prompt_leaves_queue_and_draft_alone() {
    let sb = Sandbox::new();
    let (mut tui, stub) = asked(&sb);
    assert!(queued(&tui) && drafted(&tui), "\n{}", tui.screen());
    tui.send("\x7f\x7f"); // 有草稿時按鍵都屬於草稿；清空後才能回答
    tui.wait("可以回答", || tui.screen().contains(MENU_HINT));
    std::thread::sleep(Duration::from_millis(600));
    tui.send("\x04");
    // D-199：整批工具結束後，排隊訊息與拒絕結果同一請求送出，不再留到回合結束。
    let body = stub.request(2);
    assert!(result(&body, "ran").contains("denied"), "{body:#}");
    assert_eq!(suffix_count(&body, "\nqueued"), 1, "{body:#}");
    assert_complete(&body);
    tui.send("draft\r");
    let body = stub.request(3);
    assert_complete(&body);
    assert_eq!(blocks(&body).last().unwrap().1["text"], "draft", "{body:#}");
    assert_eq!(suffix_count(&body, "\nqueued"), 1, "{body:#}");
    assert_eq!(tui.count("Interrupted · "), 0);
    assert!(!sb.ran("ran"));
}

/// 文字區塊結尾為 `suffix` 的數量（排隊訊息帶有 ommd 的說明前綴，故比對結尾）。
fn suffix_count(body: &Value, suffix: &str) -> usize {
    blocks(body).iter().filter(|(_, b)| b["type"] == "text" && b["text"].as_str().is_some_and(|t| t.ends_with(suffix))).count()
}
