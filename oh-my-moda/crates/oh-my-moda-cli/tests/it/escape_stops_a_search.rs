//! D-217 §7：Esc 能在搜尋大目錄時停止 grep（SA-327 PR 1 必過測試，設計 §7 標 PTY）。
//!
//! 搜尋大目錄時按 Esc，2 秒內回到輸入；不按時會完成。PTY 寫法參照 d217_support。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::fs;
use std::time::{Duration, Instant};

/// 對照：不按 Esc，搜尋會完成並回傳結果。
#[test]
fn search_completes_without_escape() {
    let sb = Sandbox::new();
    let proj = sb.path("proj").to_path_buf();
    for i in 0..100u32 {
        fs::write(proj.join(format!("f{i}.txt")), "hello world\n").unwrap();
    }

    let grep_call = json!({
        "type": "tool_use",
        "id": "t1",
        "name": "grep",
        "input": {"pattern": "hello", "path": proj.to_str().unwrap()}
    });

    let (stub, port) = Stub::start(vec![Reply::Json(vec![grep_call])]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("go\r");

    let body = stub.request(2);
    assert_complete(&body);
    let result = result(&body, "t1");
    assert!(result.contains("hello"), "搜尋應該找到匹配：{result}");
}

/// 按 Esc 時，2 秒內回到輸入提示；grep 在阻塞執行緒中被中斷。
#[test]
fn escape_stops_a_search() {
    let sb = Sandbox::new();
    let proj = sb.path("proj").to_path_buf();
    // 大量檔案使 grep 需要時間，確保 Esc 送出時 grep 已在阻塞執行緒中執行。
    for i in 0..50_000u32 {
        fs::write(proj.join(format!("f{i}.txt")), "hello world\n").unwrap();
    }

    // 先跑一個建立標記的 bash，再跑 grep；marker 同步 grep 已開始。
    let bash_call = json!({
        "type": "tool_use",
        "id": "t0",
        "name": "bash",
        "input": {"command": "touch started"}
    });
    let grep_call = json!({
        "type": "tool_use",
        "id": "t1",
        "name": "grep",
        "input": {"pattern": "zzz_nonexistent", "path": proj.to_str().unwrap()}
    });

    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash_call, grep_call])]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("go\r");

    // 等待 bash 建立標記，表示 grep 即將在阻塞執行緒中執行。
    tui.wait("grep 開始", || sb.ran("started"));

    let start = Instant::now();
    tui.send(ESC);
    tui.wait_interrupted(1);
    tui.wait_count("❯ ", 2);
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "Esc 後未在 2 秒內回到輸入：{:?}",
        start.elapsed()
    );
}
