//! D-176：`ExitPlanMode` 等待選擇或輸入意見時，一次 Ctrl+C 或 Esc 就中斷回合，維持 plan 模式；
//! 送給模型的意見不含控制字元。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

const ASK_FEEDBACK: &str = "Tell the model what to change";

fn tool(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

/// plan 模式的回合停在 `ExitPlanMode` 的選單；下一個回合模型要求寫入 `proj/written`。
fn plan_menu(sb: &Sandbox, size: Size) -> (Tui, Arc<Stub>) {
    let write = tool("t2", "write", json!({"path": sb.path("proj/written"), "content": "x"}));
    let plan = tool("t1", "ExitPlanMode", json!({"plan": "PLAN-BODY"}));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![plan]), Reply::Json(vec![write])]);
    let mut tui = Tui::start(sb, port, size, &["--permission-mode", "plan"]);
    tui.send("go\r");
    tui.wait_count("3. keep-planning", 1);
    (tui, stub)
}

/// 只按一次 `key`（不按 Enter）就中斷；沒有送出下一個請求。之後的回合仍是 plan 模式：
/// 寫入不經詢問就被擋下（其他模式會停在核准詢問，等不到第 3 個請求）。
#[track_caller]
fn interrupts(key: &str, in_feedback: bool) {
    for size in [BAR, None] {
        let sb = Sandbox::new();
        let (mut tui, stub) = plan_menu(&sb, size);
        if in_feedback {
            tui.send("3");
            tui.wait_count(ASK_FEEDBACK, 1);
            tui.send("half");
            tui.wait_count("half", 1);
        }
        tui.send(key);
        tui.wait_interrupted(1);
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(stub.received(), 1, "{size:?}：\n{}", tui.screen());
        assert_eq!(tui.count(ASK_FEEDBACK), usize::from(in_feedback), "{size:?}：取消選單後不得再問意見");
        tui.send("next\r");
        let next = stub.request(2)["messages"].as_array().unwrap().last().unwrap().to_string();
        assert!(next.contains("next") && !next.contains("half"), "{size:?}：{next}");
        // D-384：plan mode 下 write 改為詢問，需回答詢問（拒絕）才能讓 ommd 回傳工具結果並繼續；
        // 全螢幕 PTY 將權限詢問渲染為底部選單（❯ 1. Yes / 2. No），文字端則顯示「Allow this action? [y/n]:」。
        wait_ask(&mut tui);
        tui.send("\x04"); // Ctrl+D：選單的 EOF＝拒絕；文字行的空列 EOF 亦＝拒絕
        stub.request(3);
        assert!(!sb.ran("written"), "{size:?}：仍是 plan 模式");
    }
}

/// 等待核准詢問可回答：全螢幕 PTY 選單先以「還不能回答」的 Opening 狀態出現（❯ 1. Yes 已可見但提示列空白），
/// 必須再等提示列就緒（` tab to amend · esc to cancel` 或草稿提示 ` Send or clear your message`），早期按鍵會被丟棄（D-300）；
/// 文字端（TERM=dumb 或放不下選單）則顯示 `Allow this action? [y/n]:`，出現即可回答。
fn wait_ask(tui: &mut Tui) {
    let start = Instant::now();
    loop {
        let screen = tui.screen();
        if tui.count(ASK) >= 1
            || screen.contains(MENU_HINT)
            || screen.contains(" Send or clear your message")
        {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(30),
            "等不到核准詢問：\n{}", screen);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn ctrl_c_in_the_menu_interrupts() {
    interrupts(CTRL_C, false);
}

#[test]
fn esc_in_the_menu_interrupts() {
    interrupts(ESC, false);
}

#[test]
fn ctrl_c_in_the_feedback_interrupts() {
    interrupts(CTRL_C, true);
}

#[test]
fn esc_in_the_feedback_interrupts() {
    interrupts(ESC, true);
}

/// 對照：選 keep-planning 後輸入的意見送達模型；中文、貼上與方向鍵都不留下控制字元。
#[test]
fn feedback_reaches_the_model_without_control_characters() {
    let cases = [
        ("use fewer steps\r", vec!["use fewer steps"]),
        ("請減少步驟\r", vec!["請減少步驟"]),
        ("\x1b[200~paste me\x1b[201~\r", vec!["paste me"]),
        ("fewer\x1b[A steps\r", vec!["fewer", "steps"]),
    ];
    for (keys, expected) in cases {
        for size in [BAR, None] {
            let sb = Sandbox::new();
            let (mut tui, stub) = plan_menu(&sb, size);
            tui.send("3");
            tui.wait_count(ASK_FEEDBACK, 1);
            tui.send(keys);
            let feedback = result(&stub.request(2), "t1");
            assert!(feedback.contains("keep_planning"), "{size:?} {keys:?}：{feedback}");
            assert!(expected.iter().all(|part| feedback.contains(part)), "{size:?} {keys:?}：{feedback}");
            for bad in ["\\u001b", "[A", "[200~", "[201~"] {
                assert!(!feedback.contains(bad), "{size:?} {keys:?} 殘留 {bad}：{feedback}");
            }
        }
    }
}
