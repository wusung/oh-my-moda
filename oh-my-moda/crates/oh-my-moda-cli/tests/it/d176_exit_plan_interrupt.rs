//! D-176：ExitPlanMode 等待輸入意見時，Ctrl+C / Esc 應立即中斷回合，且意見不得含控制字元。
//! PTY 寫法參考 d217_support 與 d149_prompt_typeahead.rs。
//! 每個情境：起動 interative `--permission-mode plan`，模型回覆 ExitPlanMode，畫面出現選單。
#![cfg(target_os = "linux")]
#![allow(dead_code)]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn tool(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

const PLAN: &str = "PLAN-BODY";

fn exit_plan_mode() -> Value {
    tool("t1", "ExitPlanMode", json!({"plan": PLAN}))
}

/// 開一個互動 turn，模型回覆 ExitPlanMode，等選單出現。
fn plan_menu(sb: &Sandbox, size: Size) -> (Tui, Arc<Stub>) {
    let (stub, port) = Stub::start(vec![Reply::Json(vec![exit_plan_mode()])]);
    let mut tui = Tui::start(sb, port, size, &[]);
    stub.request(1);
    tui.wait_count("keep-planning", 1);
    (tui, stub)
}

/// 送 `next\\r`，等模型收到第 2 個請求，並驗證最後一則訊息包含 "next"。
fn send_next_and_check(tui: &mut Tui, stub: &Arc<Stub>, size: Size) {
    tui.send("next\\r");
    let body = stub.request(2);
    let last_msg = body["messages"].as_array().unwrap().last().unwrap();
    assert!(last_msg["content"].to_string().contains("next"), "{size:?}：{body:#}");
}

/// 選單等待期間按 Ctrl+C：回合中斷，不送下一個請求，回到提示；再送訊息仍在 plan 模式。
#[test]
fn ctrl_c_during_menu_interrupts_turn() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        let start = Instant::now();
        tui.send(CTRL_C);
        tui.wait_interrupted(1);
        assert!(start.elapsed() < Duration::from_secs(1), "{size:?}：{:?}", start.elapsed());
        std::thread::sleep(Duration::from_millis(500));
        assert!(!tui.screen().contains("^["), "{size:?}：\\n{}", tui.screen());
        // 不得送出下一個模型請求
        assert_eq!(stub.received(), 1, "{size:?}");
        send_next_and_check(&mut tui, &stub, size);
    }
}

/// 選單等待期間按 Esc：回合中斷，不送下一個請求，回到提示。
#[test]
fn esc_during_menu_interrupts_turn() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        let start = Instant::now();
        tui.send(ESC);
        tui.wait_interrupted(1);
        assert!(start.elapsed() < Duration::from_secs(1), "{size:?}：{:?}", start.elapsed());
        std::thread::sleep(Duration::from_millis(500));
        assert!(!tui.screen().contains("^["), "{size:?}：\\n{}", tui.screen());
        assert_eq!(stub.received(), 1, "{size:?}");
        send_next_and_check(&mut tui, &stub, size);
    }
}

/// 意見欄等待期間按 Ctrl+C：回合中斷。
#[test]
fn ctrl_c_during_feedback_interrupts_turn() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        tui.send("3");
        tui.wait_count("Tell the model what to change", 1);
        tui.send("half\\r"); // 先輸入一點，確認有焦點再按 Ctrl+C
        tui.wait_count("half", 1);
        tui.send(CTRL_C);
        tui.wait_interrupted(1);
        assert!(!tui.screen().contains("^["), "{size:?}：\\n{}", tui.screen());
        assert_eq!(stub.received(), 1, "{size:?}");
        send_next_and_check(&mut tui, &stub, size);
    }
}

/// 意見欄等待期間按 Esc：回合中斷。
#[test]
fn esc_during_feedback_interrupts_turn() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        tui.send("3");
        tui.wait_count("Tell the model what to change", 1);
        tui.send(ESC);
        tui.wait_interrupted(1);
        assert!(!tui.screen().contains("^["), "{size:?}：\\n{}", tui.screen());
        assert_eq!(stub.received(), 1, "{size:?}");
        send_next_and_check(&mut tui, &stub, size);
    }
}

/// 正常輸入意見：送達模型，內容不含控制字元。
#[test]
fn normal_feedback_reaches_model() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        tui.send("3");
        tui.wait_count("Tell the model what to change", 1);
        tui.send("use fewer steps\\r");
        let body = stub.request(2);
        let feedback = result(&body, "t1");
        assert!(feedback.contains("keep_planning"), "{size:?}：{body:#}");
        assert!(feedback.contains("use fewer steps"), "{size:?}：{body:#}");
    }
}

/// 中文意見：送達模型，內容完整。
#[test]
fn chinese_feedback_reaches_model() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        tui.send("3");
        tui.wait_count("Tell the model what to change", 1);
        tui.send("請減少步驟\\r");
        let body = stub.request(2);
        let feedback = result(&body, "t1");
        assert!(feedback.contains("請減少步驟"), "{size:?}：{body:#}");
    }
}

/// 貼上意見（含貼上標記）：送達模型，不殘留 `[200~` / `[201~`。
#[test]
fn pasted_feedback_strips_paste_markers() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        tui.send("3");
        tui.wait_count("Tell the model what to change", 1);
        tui.send("\\x1b[200~paste me\\x1b[201~\\r");
        let body = stub.request(2);
        let feedback = result(&body, "t1");
        assert!(!feedback.contains("[200~"), "{size:?}：殘留 [200~：{feedback}");
        assert!(!feedback.contains("[201~"), "{size:?}：殘留 [201~：{feedback}");
        assert!(feedback.contains("paste me"), "{size:?}：{feedback}");
    }
}

/// 意見中間按方向鍵：送達內容不含控制字元，也不含 `[A`。
#[test]
fn arrow_keys_in_feedback_stripped() {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        tui.send("3");
        tui.wait_count("Tell the model what to change", 1);
        tui.send("use fewer\\x1b[A steps\\r");
        let body = stub.request(2);
        let feedback = result(&body, "t1");
        assert!(!feedback.contains("\\u{001b}"), "{size:?}：殘留控制字元：{feedback:?}");
        assert!(!feedback.contains("[A"), "{size:?}：殘留 [A：{feedback}");
        assert!(feedback.contains("use fewer"), "{size:?}：{feedback}");
        assert!(feedback.contains("steps"), "{size:?}：{feedback}");
    }
}
