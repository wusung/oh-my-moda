//! D-316：`--no-session-persistence` 只停止寫入磁碟；會話期間的對話仍保留在記憶體（`/compact`、`/copy`、
//! `/context`、自動壓縮、Esc 中斷都依它）。
//!
//! 使用 d124_support 的 stub 端點與隔離 HOME；摘要請求回固定的 `D316-SUMMARY`，`big-usage` 回報大的輸入用量。
#![cfg(unix)]

use crate::d124_support::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

const NO_PERSIST: &str = "--no-session-persistence";

fn messages(body: &str) -> Vec<Value> {
    let parsed: Value = serde_json::from_str(body).unwrap_or_else(|e| panic!("請求不是 JSON（{e}）：{body}"));
    parsed["messages"].as_array().cloned().unwrap_or_default()
}

fn blocks(msg: &Value) -> Vec<Value> {
    match &msg["content"] {
        Value::Array(items) => items.clone(),
        _ => Vec::new(),
    }
}

fn count(body: &str, needle: &str) -> usize {
    body.matches(needle).count()
}

fn position(body: &str, needle: &str) -> usize {
    body.find(needle).unwrap_or_else(|| panic!("請求中沒有 {needle}：{body}"))
}

fn summary_requests(env: &Env) -> usize {
    env.requests().iter().filter(|r| r.contains(SUMMARY_MARK)).count()
}

/// 工具呼叫 `id` 之後的下一則訊息必須含對應的工具結果（每個工具呼叫都有結果）。
fn assert_tool_pair(body: &str, id: &str) {
    let msgs = messages(body);
    let call = msgs
        .iter()
        .position(|m| blocks(m).iter().any(|b| b["type"] == "tool_use" && b["id"] == id))
        .unwrap_or_else(|| panic!("請求中沒有工具呼叫 {id}：{body}"));
    let next = msgs.get(call + 1).unwrap_or_else(|| panic!("工具呼叫 {id} 之後沒有訊息：{body}"));
    assert!(
        blocks(next).iter().any(|b| b["type"] == "tool_result" && b["tool_use_id"] == id),
        "工具呼叫 {id} 沒有對應的工具結果：{body}"
    );
}

/// 目錄下所有項目（遞迴）；目錄不存在＝空。
fn entries_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(read) = std::fs::read_dir(dir) else { return out };
    for entry in read.flatten() {
        let path = entry.path();
        out.push(path.clone());
        if path.is_dir() {
            out.extend(entries_under(&path));
        }
    }
    out
}

/// AC 1：互動兩回合；第二回合含第一回合的使用者訊息與模型回覆，順序正確、各一次。對照：一般會話。
#[test]
fn d316_two_turns_send_prior_user_and_reply_once_in_order() {
    for args in [vec![NO_PERSIST], vec!["--session-id", OLD_ID]] {
        let env = Env::new();
        let mut pty = env.start(&args);
        pty.turn("first-msg");
        pty.turn("second-msg");
        let req = env.last_request();
        assert_eq!(count(&req, "first-msg"), 1, "{args:?}: {req}");
        assert_eq!(count(&req, "REPLY-1."), 1, "{args:?}: {req}");
        assert_eq!(count(&req, "second-msg"), 1, "{args:?}: {req}");
        let (a, b, c) = (position(&req, "first-msg"), position(&req, "REPLY-1."), position(&req, "second-msg"));
        assert!(a < b && b < c, "{args:?}: 順序應為 使用者→回覆→本回合：{req}");
    }
}

/// AC 1：含工具呼叫的回合；第二回合的請求含工具呼叫與結果。對照：一般會話。
#[test]
fn d316_tool_turn_keeps_call_and_result_for_the_next_turn() {
    for args in [vec![NO_PERSIST], vec!["--session-id", OLD_ID]] {
        let env = Env::new();
        let mut pty = env.start(&args);
        pty.turn("run-env tool-msg");
        pty.turn("after-tool");
        let req = env.last_request();
        assert_tool_pair(&req, "toolu_1");
        assert_eq!(count(&req, "tool-msg"), 1, "{args:?}: {req}");
        assert_eq!(count(&req, "after-tool"), 1, "{args:?}: {req}");
    }
}

/// AC 2：`/clear` 之後的請求不含先前內容；再下一回合含 `/clear` 之後的內容。
/// 對照：清除前第二回合確實含第一回合（否則「不含」是空驗）。
#[test]
fn d316_clear_drops_prior_turns_and_later_turns_keep_their_own() {
    let env = Env::new();
    let mut pty = env.start(&[NO_PERSIST]);
    pty.turn("first-msg");
    pty.turn("second-msg");
    let before = env.last_request();
    assert!(before.contains("first-msg") && before.contains("REPLY-1."), "清除前第二回合應含第一回合：{before}");
    pty.clear("/clear");
    pty.turn("third-msg");
    let cleared = env.last_request();
    assert!(!cleared.contains("first-msg") && !cleared.contains("second-msg"), "/clear 後不得含先前內容：{cleared}");
    pty.turn("fourth-msg");
    let after = env.last_request();
    assert_eq!(count(&after, "third-msg"), 1, "{after}");
    assert!(!after.contains("first-msg") && !after.contains("second-msg"), "{after}");
}

/// AC 3：全程（`/compact`、`/exit`）會話目錄沒有任何新檔案或目錄；結束後 `--continue` 找不到這段對話。
#[test]
fn d316_no_files_are_written_and_continue_finds_nothing() {
    let env = Env::new();
    let sessions = env.path("sessions");
    let mut pty = env.start(&[NO_PERSIST]);
    pty.turn("first-msg");
    pty.turn("second-msg");
    pty.command("/compact", "Compacted");
    pty.turn("third-msg");
    assert!(entries_under(&sessions).is_empty(), "會話目錄不得有任何項目：{:?}", entries_under(&sessions));
    pty.exit();
    assert!(entries_under(&sessions).is_empty(), "/exit 後會話目錄不得有任何項目：{:?}", entries_under(&sessions));

    let mut resumed = env.start(&["--continue"]);
    resumed.turn("probe-msg");
    let req = env.last_request();
    // 探針必須真的送出（否則下面「不含」是空驗）。
    assert_eq!(count(&req, "probe-msg"), 1, "--continue 後的請求應含探針訊息：{req}");
    assert!(!req.contains("first-msg") && !req.contains("third-msg") && !req.contains("D316-SUMMARY"), "--continue 不得找到這段對話：{req}");
    normal_session_writes(&env);
}

/// 對照：同一個會話目錄，一般會話確實寫入檔案（否則目錄路徑寫錯，「沒有檔案」會空驗通過）。
fn normal_session_writes(env: &Env) {
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.turn("control-msg");
    let file = env.read(&format!("{OLD_ID}.messages.jsonl"));
    assert!(file.contains("control-msg"), "對照：一般會話應寫入會話目錄：{file}");
    assert!(!entries_under(&env.path("sessions")).is_empty(), "對照：一般會話應在會話目錄留下檔案");
}

/// AC 4：`/compact` 成功後，下一個請求是摘要加上之後的內容；`/copy` 取得最後一則回覆；`/context` 顯示本會話的內容。
#[test]
fn d316_compact_copy_and_context_use_the_in_memory_conversation() {
    let env = Env::new();
    let bin = env.path("clipbin");
    std::fs::create_dir_all(&bin).unwrap();
    let xclip = bin.join("xclip");
    std::fs::write(&xclip, "#!/bin/sh\n/bin/cat > \"$CLIP_FILE\"\n").unwrap();
    std::fs::set_permissions(&xclip, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let clip = env.path("clip.txt");
    let clip_str = clip.to_str().unwrap();
    let mut pty = env.start_custom(&[NO_PERSIST], (0, 0), Some(bin.as_path()), &[("CLIP_FILE", clip_str)]);
    pty.turn("first-msg");
    pty.turn("second-msg");
    let context = pty.command("/context all", "逐項明細");
    assert!(
        context.contains("使用者訊息 #1(9 字元)") && context.contains("使用者訊息 #3(10 字元)"),
        "/context 應顯示本會話的兩則使用者訊息：{context}"
    );
    pty.command("/compact", "Compacted");
    pty.command("/copy", "剪貼簿");
    let copied = std::fs::read_to_string(&clip).unwrap_or_default();
    assert!(copied.contains("REPLY-2."), "/copy 應取得壓縮前最後一則回覆：{copied:?}");
    assert!(!copied.contains("D316-SUMMARY"), "{copied:?}");
    pty.turn("after-compact");
    let req = env.last_request();
    assert!(req.contains("D316-SUMMARY"), "壓縮後的請求應含摘要：{req}");
    assert!(!req.contains("first-msg") && !req.contains("second-msg"), "壓縮後的請求不得含原文：{req}");
    assert_eq!(count(&req, "after-compact"), 1, "{req}");
}

/// AC 5（互動）：達門檻時送出一次摘要請求，之後的請求含摘要。對照：未達門檻時沒有摘要請求。
#[test]
fn d316_interactive_auto_compaction_sends_one_summary_request() {
    let env = Env::new();
    let mut pty = env.start(&[NO_PERSIST]);
    pty.turn("first-msg");
    pty.turn("big-usage second-msg");
    assert_eq!(summary_requests(&env), 0, "回合開始時尚未達門檻，不得摘要");
    pty.command("third-msg", "REPLY-");
    assert_eq!(summary_requests(&env), 1, "達門檻時應送出一次摘要請求");
    let req = env.last_request();
    assert!(req.contains("D316-SUMMARY") && !req.contains("first-msg"), "{req}");
    pty.exit();
    assert!(entries_under(&env.path("sessions")).is_empty(), "自動壓縮後會話目錄不得有任何項目：{:?}", entries_under(&env.path("sessions")));
    normal_session_writes(&env);

    let control = Env::new();
    let mut plain = control.start(&[NO_PERSIST]);
    plain.turn("first-msg");
    plain.turn("second-msg");
    plain.turn("third-msg");
    assert_eq!(summary_requests(&control), 0, "未達門檻（對照）不得送摘要請求");
    assert!(control.last_request().contains("first-msg"), "對照組應仍含第一回合");
}

/// AC 5（`-p`）：單一回合內多次工具呼叫達門檻時送出一次摘要請求。對照：未達門檻時沒有。
#[test]
fn d316_print_mid_turn_compaction_sends_one_summary_request() {
    // 單一回合內兩次工具呼叫；門檻在第二次之後才達到。
    let env = Env::new();
    let out = env.print(&[NO_PERSIST, "--print", "run-env two-calls big-usage"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(env.tool_ids().len(), 2, "兩次工具呼叫都應實際執行");
    assert_eq!(summary_requests(&env), 1, "同一回合內多次工具呼叫達門檻時應送出一次摘要請求");
    let requests = env.requests();
    let at = requests.iter().position(|r| r.contains(SUMMARY_MARK)).expect("摘要請求");
    let next = requests.get(at + 1).unwrap_or_else(|| panic!("摘要請求之後沒有下一個請求"));
    assert!(next.contains("D316-SUMMARY"), "摘要請求之後的下一個請求應含摘要：{next}");
    assert!(entries_under(&env.path("sessions")).is_empty(), "-p 不保存時會話目錄不得有任何項目");
    normal_session_writes(&env);

    // 對照：同樣兩次工具呼叫、未達門檻，不送摘要請求。
    let control = Env::new();
    let out = control.print(&[NO_PERSIST, "--print", "run-env two-calls plain"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(summary_requests(&control), 0, "未達門檻（對照）不得送摘要請求");
}

/// AC 6：回合中按 Esc 中斷（工具執行中），下一回合的請求中每個工具呼叫都有結果。對照：一般會話。
#[test]
fn d316_esc_during_a_tool_keeps_every_call_paired_in_the_next_request() {
    let env = Env::new();
    let mut pty = env.start(&[NO_PERSIST]);
    pty.send("run-env slow-tool\n");
    pty.wait_until("工具開始執行", || env.path("work/started.flag").exists());
    pty.send("\x1b");
    pty.wait_for("Interrupted");
    pty.command("after-esc", "REPLY-");
    let req = env.last_request();
    assert_tool_pair(&req, "toolu_1");
    assert_eq!(count(&req, "after-esc"), 1, "{req}");
    pty.exit();
    assert!(entries_under(&env.path("sessions")).is_empty(), "Esc 中斷後會話目錄不得有任何項目：{:?}", entries_under(&env.path("sessions")));
    normal_session_writes(&env);
}

/// 對照：一般會話（不加旗標）中斷後的下一個請求同樣結構合法。
#[test]
fn d316_esc_during_a_tool_in_a_normal_session_is_paired_too() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.send("run-env slow-tool\n");
    pty.wait_until("工具開始執行", || env.path("work/started.flag").exists());
    pty.send("\x1b");
    pty.wait_for("Interrupted");
    pty.command("after-esc", "REPLY-");
    let req = env.last_request();
    assert_tool_pair(&req, "toolu_1");
    assert_eq!(count(&req, "after-esc"), 1, "{req}");
}

/// AC 7（對照）：一般會話的請求與會話檔內容不變：兩回合都寫入，第二回合含第一回合。
#[test]
fn d316_normal_session_keeps_request_and_file_contents() {
    let env = Env::new();
    let mut pty = env.start(&["--session-id", OLD_ID]);
    pty.turn("first-msg");
    pty.turn("second-msg");
    let req = env.last_request();
    assert_eq!(count(&req, "first-msg"), 1, "{req}");
    assert_eq!(count(&req, "REPLY-1."), 1, "{req}");
    let file = env.read(&format!("{OLD_ID}.messages.jsonl"));
    assert_eq!(count(&file, "first-msg"), 1, "{file}");
    assert_eq!(count(&file, "second-msg"), 1, "{file}");
    assert!(file.contains("REPLY-1.") && file.contains("REPLY-2."), "{file}");
}
