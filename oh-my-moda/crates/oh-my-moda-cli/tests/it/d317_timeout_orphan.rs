//! D-317：中斷 Bash 後，以 `timeout`/`setsid` 啟動的行程會一併結束；已脫離的行程不處理。
//! 一律以 /proc 與 stub 請求判定，不搜尋全台機器行程名稱，不使用 pkill/killall。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use std::path::Path;
use std::time::{Duration, Instant};

const BAR: Size = Some((120, 40));

/// 等 pid 檔出現並解析出 pid。
fn wait_pid(pid_file: &Path) -> u32 {
    let start = Instant::now();
    loop {
        if let Ok(text) = std::fs::read_to_string(pid_file) {
            if let Ok(pid) = text.trim().parse::<u32>() {
                return pid;
            }
        }
        assert!(start.elapsed() < Duration::from_secs(20), "pid 檔未出現");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// pid 是否已結束（/proc/<pid>/stat 不存在，或狀態為 Z 殭屍）。
fn gone(pid: u32) -> bool {
    let Ok(text) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else { return true };
    let Some(close) = text.rfind(')') else { return true };
    let state = text[close + 1..].split_whitespace().next().and_then(|s| s.chars().next());
    state == Some('Z')
}

/// 等 pid 結束，最多 5 秒。
fn assert_gone(pid: u32) {
    let start = Instant::now();
    while !gone(pid) {
        assert!(start.elapsed() < Duration::from_secs(5), "pid {pid} 仍在執行");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// 前景命令：寫 pid 後 `exec sleep 300`；ommd 中斷時須一併結束。
#[test]
fn esc_during_timeout_command_kills_it() {
    let tmp = tempfile::tempdir().unwrap();
    let pid_file = tmp.path().join("pid");
    let cmd = format!("sh -c 'echo $$ > {}; exec sleep 300'", pid_file.display());
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Sse(vec![
        message_start(),
        block(0, &bash("t1", &cmd)),
    ])]);
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    tui.send("go\r");
    let pid = wait_pid(pid_file);
    tui.send(ESC);
    tui.wait_interrupted(1);
    assert_gone(pid);
}

/// 背景命令不受前景 Esc 中斷影響；離開 ommd 後 5 秒內結步。
#[test]
fn background_survives_foreground_esc_ends_on_leave() {
    let tmp = tempfile::tempdir().unwrap();
    let pid_file = tmp.path().join("pid");
    let bg_cmd = format!("sh -c 'echo $$ > {}; exec sleep 300'", pid_file.display());
    let sb = Sandbox::new();
    // 第 1 個請求：背景命令（立即回傳，命令繼續執行）；
    // 第 2 個請求：模型在背景結果後自發的前景 `sleep 300`。
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![bash("t1", &bg_cmd)]),
        Reply::Json(vec![bash("t2", "sleep 300")]),
    ]);
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    tui.send("go\r");
    let bg_pid = wait_pid(pid_file);
    // 另一個前景命令執行中：按 Esc。
    tui.send(ESC);
    tui.wait_interrupted(1);
    assert!(!gone(bg_pid), "背景命令不應被前景 Esc 中斷");
    // 離開 ommd，背景命令 5 秒內結步。
    tui.send("exit\r");
    tui.wait_exit();
    assert_gone(bg_pid);
}
