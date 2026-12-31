//! D-217：使用者中斷回合後，下一個請求的對話歷史仍然完整。
//!
//! 一律以 stub 收到的「下一個請求」判定，不看內部狀態。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::process::Stdio;
use std::time::Duration;
use crate::d217_support;

const AUTO: &[&str] = &["--permission-prompts", "auto"];
const KEYS: [&str; 2] = [ESC, CTRL_C];
type Wire = fn(Vec<Value>) -> Reply;
const WIRES: [Wire; 2] = [Reply::Json, Reply::Sse];

fn sleeper(id: &str, marker: &str) -> Value {
    bash(id, &format!("touch {marker}; sleep 20"))
}

/// 中斷之後送出 `next`，回傳那個請求（第 `n` 個）。
fn next_request(tui: &mut Tui, stub: &Stub, n: usize) -> Value {
    tui.wait_interrupted(1);
    tui.send("next\r");
    let body = stub.request(n);
    assert_complete(&body);
    assert_eq!(count_text(&body, "next"), 1, "{body:#}");
    assert_eq!(blocks(&body).last().unwrap().1["text"], "next", "新訊息在最後：{body:#}");
    body
}

/// 只有一則中斷說明，而且緊接在新訊息之前。
fn assert_note(body: &Value, note: &str) {
    assert_eq!((count_text(body, NOTE) + count_text(body, TOOL_NOTE), count_text(body, note)), (1, 1), "{body:#}");
    let all = blocks(body);
    assert_eq!(all[all.len() - 2].1["text"], note, "{body:#}");
}

#[test]
fn running_tool_keeps_a_result() {
    for key in KEYS {
        for wire in WIRES {
            let sb = Sandbox::new();
            let (stub, port) = Stub::start(vec![wire(vec![text("Working on it."), sleeper("t1", "started")])]);
            let mut tui = Tui::start(&sb, port, BAR, AUTO);
            tui.send("go\r");
            tui.wait("命令開始執行", || sb.ran("started"));
            tui.send(key);
            let body = next_request(&mut tui, &stub, 2);
            let result = result(&body, "t1");
            assert!(result.contains("nterrupted") && result.contains("partial"), "{result}");
            assert_eq!(count_text(&body, "Working on it."), 1, "{body:#}");
            assert_note(&body, TOOL_NOTE);
        }
    }
}

#[test]
fn prompt_interrupted_by_ctrl_c_keeps_a_result() {
    for wire in WIRES {
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![wire(vec![bash("t1", "touch ran")])]);
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        tui.send("go\r");
        tui.wait_menu("Bash command", 1);
        tui.send(CTRL_C);
        let body = next_request(&mut tui, &stub, 2);
        assert!(result(&body, "t1").contains("not executed"), "{body:#}");
        assert!(!sb.ran("ran"));
        assert_note(&body, TOOL_NOTE);
    }
}

/// 三個呼叫在第一個、第二個執行中中斷：完成的保留原結果，其餘依實際情況說明。
#[test]
fn three_calls_keep_finished_running_and_skipped_apart() {
    for key in KEYS {
        for at in [0, 1] {
            let sb = Sandbox::new();
            let mut calls = vec![bash("t1", "echo finished-one"), bash("t2", "echo two"), bash("t3", "touch third")];
            calls[at] = sleeper(&format!("t{}", at + 1), "started");
            let (stub, port) = Stub::start(vec![Reply::Sse(calls)]);
            let mut tui = Tui::start(&sb, port, BAR, AUTO);
            tui.send("go\r");
            tui.wait("命令開始執行", || sb.ran("started"));
            tui.send(key);
            let body = next_request(&mut tui, &stub, 2);
            let results = ["t1", "t2", "t3"].map(|id| result(&body, id));
            assert!(results[at].contains("partial"), "{results:?}");
            assert!(results[at + 1..].iter().all(|r| r.contains("not executed")), "{results:?}");
            if at == 1 {
                assert!(results[0].contains("finished-one"), "{results:?}");
            }
            assert!(!sb.ran("third"));
            assert_note(&body, TOOL_NOTE);
        }
    }
}

/// 串流中斷：已收到的文字保留一次；沒有簽章的 thinking 與收到一半的工具呼叫都不留下。
#[test]
fn partial_reply_is_kept_once() {
    let signed = json!({"type": "thinking", "thinking": "done", "signature": "sig"});
    let half_tool = json!({"type": "tool_use", "id": "half", "name": "bash", "input": {"command": "touch half"}});
    for key in KEYS {
        let sb = Sandbox::new();
        let events = [vec![message_start()], block(0, &signed), block(1, &text("Partial answer.")), open_block(2, &half_tool)];
        let (stub, port) = Stub::start(vec![Reply::Stall(events.concat())]);
        let mut tui = Tui::start(&sb, port, BAR, AUTO);
        tui.send("go\r");
        stub.request(1);
        std::thread::sleep(Duration::from_millis(500)); // 畫面不顯示收到一半的文字，沒有可等的訊號
        tui.send(key);
        let body = next_request(&mut tui, &stub, 2);
        assert_eq!(count_text(&body, "Partial answer."), 1, "{body:#}");
        assert!(!body["messages"].to_string().contains("half"), "{body:#}");
        assert_note(&body, NOTE);
    }
}

/// 只收到 thinking（沒有簽章）就中斷：不留下空的 assistant 訊息。
#[test]
fn unsigned_thinking_is_dropped() {
    let sb = Sandbox::new();
    let events = [vec![message_start()], open_block(0, &json!({"type": "thinking", "thinking": "half a thought"}))];
    let (stub, port) = Stub::start(vec![Reply::Stall(events.concat())]);
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    tui.send("go\r");
    stub.request(1);
    std::thread::sleep(Duration::from_millis(500));
    tui.send(ESC);
    let body = next_request(&mut tui, &stub, 2);
    assert!(!body["messages"].to_string().contains("half a thought"), "{body:#}");
    assert!(blocks(&body).iter().all(|(role, _)| role == "user"), "{body:#}");
    assert_note(&body, NOTE);
}

/// D-109 紅線：連線中斷而放棄的文字不進歷史，也沒有中斷說明。
#[test]
fn text_from_a_dropped_connection_is_not_kept() {
    let sb = Sandbox::new();
    let events = [vec![message_start()], open_block(0, &text("Abandoned text."))];
    let (stub, port) = Stub::start(vec![Reply::Cut(events.concat())]);
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    tui.send("go\r");
    tui.wait_count("ommd: ", 1);
    // 斷線後自動重送（D-109 FR-168-27）；重送的回覆為 `END`，畫面出現即回合結束。
    tui.wait("回合結束", || tui.screen().contains("END"));
    tui.send("next\r");
    // 請求 2 是自動重送（不含放棄的文字），請求 3 是 `next`；兩者都不得含放棄的文字或中斷說明。
    for n in [2, 3] {
        let body = stub.request(n);
        assert!(!body["messages"].to_string().contains("Abandoned"), "請求 {n}：{body:#}");
        assert_eq!(count_text(&body, NOTE) + count_text(&body, TOOL_NOTE), 0, "請求 {n}：{body:#}");
    }
    assert!(!std::fs::read_to_string(sb.transcript()).unwrap().contains("Abandoned"));
}

/// 會話檔在 `Interrupt` hook 執行前就寫完；之後立即強制結束，續接仍完整。
#[test]
fn transcript_is_written_before_the_hook_and_resumes() {
    let sb = Sandbox::new();
    let seen = sb.path("seen.jsonl");
    let hook = format!("cat {}/*.messages.jsonl > {}", sb.path("sessions").display(), seen.display());
    sb.settings(json!({"hooks": {"Interrupt": [{"matcher": "*", "hooks": [{"type": "command", "command": hook}]}]}}));
    let calls = vec![bash("t1", "echo finished-one"), sleeper("t2", "started"), bash("t3", "touch third")];
    let (stub, port) = Stub::start(vec![Reply::Sse(calls)]);
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    tui.send("go\r");
    tui.wait("命令開始執行", || sb.ran("started"));
    tui.send(ESC);
    tui.wait_interrupted(1);
    // hook 在背景執行（FR-109-13）：等它寫出看到的內容
    tui.wait("hook 讀完", || std::fs::read_to_string(&seen).unwrap_or_default().ends_with('\n'));
    drop(tui); // SIGKILL
    let file = std::fs::read_to_string(sb.transcript()).unwrap();
    assert_eq!(std::fs::read_to_string(seen).unwrap(), file, "hook 執行時檔案已完整");
    assert!(sb.print(port, &["--continue", "-p", "again"], &[]));
    let body = stub.request(2);
    assert_complete(&body);
    assert!(result(&body, "t1").contains("finished-one"));
    assert_eq!((count_text(&body, TOOL_NOTE), count_text(&body, "again")), (1, 1), "{body:#}");
}

/// 修正前留下的會話：缺少的結果在讀取時補上；重複恢復不重複補，原有內容不改寫。
#[test]
fn old_session_with_missing_results_resumes() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(Vec::new());
    assert!(sb.print(port, &["-p", "first"], &[]));
    let call = |id: &str| json!({"id": id, "name": "bash", "arguments": {"command": "true"}});
    let old = [
        json!({"type": "user", "text": "old"}),
        json!({"type": "assistant", "text": "", "tool_calls": [call("a"), call("b"), call("c")]}),
        json!({"type": "tool_result", "tool_call_id": "a", "content": "result-a"}),
        json!({"type": "user", "text": "older"}),
        json!({"type": "assistant", "text": "", "tool_calls": [call("d")]}),
    ];
    let path = sb.transcript();
    let lines: String = old.iter().map(|l| format!("{l}\n")).collect();
    let before = std::fs::read_to_string(&path).unwrap() + &lines;
    std::fs::write(&path, &before).unwrap();
    for n in [2, 3] {
        assert!(sb.print(port, &["--continue", "-p", "again"], &[]));
        let body = stub.request(n);
        assert_complete(&body);
        assert!(result(&body, "a").contains("result-a"));
        for id in ["b", "c", "d"] {
            assert!(result(&body, id).contains("unknown"), "{body:#}");
        }
    }
    let after = std::fs::read_to_string(&path).unwrap();
    assert!(after.starts_with(&before), "原有內容不得改寫");
    assert!(!after[before.len()..].contains("tool_result"), "補上的結果不寫回檔案");
}

/// `-p`：逾時與 `ommd stop` 都走同一個收尾。
#[test]
fn timeout_and_stop_keep_history_complete() {
    for by_timeout in [true, false] {
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![Reply::Json(vec![sleeper("t1", "started")])]);
        let args = [AUTO, &["-p", "go"]].concat();
        if by_timeout {
            assert!(!sb.print(port, &args, &[("OMMD_TURN_TIMEOUT_SECS", "2")]));
        } else {
            let mut child = sb.command(port, &args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
            let start = std::time::Instant::now();
            while !sb.ran("started") {
                assert!(start.elapsed() < STEP);
                std::thread::sleep(Duration::from_millis(20));
            }
            let running = std::fs::read_dir(sb.path("interrupts")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
            let id = running.filter_map(|n| n.strip_suffix(".running").map(str::to_string)).next().unwrap();
            assert!(sb.print(port, &["stop", &id], &[]));
            assert!(!child.wait().unwrap().success());
        }
        assert!(sb.print(port, &["--continue", "-p", "again"], &[]));
        let body = stub.request(2);
        assert_complete(&body);
        assert!(result(&body, "t1").contains("partial"), "{body:#}");
        assert_eq!(count_text(&body, TOOL_NOTE), 1, "{body:#}");
    }
}

/// 同一會話中斷 10 次後仍可對話，每次只有一則說明。
#[test]
fn ten_interrupts_leave_ten_notes() {
    let sb = Sandbox::new();
    let turn = |i: usize| {
        if i % 2 == 0 {
            Reply::Sse(vec![sleeper(&format!("t{i}"), &format!("m{i}"))])
        } else {
            Reply::Stall([vec![message_start()], open_block(0, &text(&format!("partial-{i}")))].concat())
        }
    };
    let (stub, port) = Stub::start((0..10).map(turn).collect());
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    for i in 0..10 {
        tui.send(&format!("go {i}\r"));
        stub.request(i + 1);
        if i % 2 == 0 {
            tui.wait("命令開始執行", || sb.ran(&format!("m{i}")));
        } else {
            std::thread::sleep(Duration::from_millis(500));
        }
        tui.send(KEYS[i / 2 % 2]);
        tui.wait_interrupted(i + 1);
    }
    tui.send("still there?\r");
    let body = stub.request(11);
    assert_complete(&body);
    assert_eq!((count_text(&body, TOOL_NOTE), count_text(&body, NOTE)), (5, 5), "{body:#}");
    for i in [1, 3, 5, 7, 9] {
        assert_eq!(count_text(&body, &format!("partial-{i}")), 1, "{body:#}");
    }
    tui.wait_count("END", 1);
}
