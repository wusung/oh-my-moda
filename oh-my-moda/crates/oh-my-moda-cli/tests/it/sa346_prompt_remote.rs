//! SA-346 第 3 批（REQ-309 FR-309-22）：遠端控制的 `UserPromptSubmit` hook。
//! 用戶端收到完整擋下理由；同一條連線的歷史不重複注入被擋下的訊息。
#![cfg(unix)]

use crate::sa047_remote_control_reply::{Fixture, KEY, ommd};
use crate::sa346_prompt_support::block;
use serde_json::json;
use std::fs;
use std::process::Stdio;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(30);
const MARKER: &str = "SA346-REMOTE-ORIGINAL";

fn request_count(f: &Fixture) -> usize {
    f.requests.lock().unwrap().len()
}

fn wait_for_requests(f: &Fixture, n: usize) {
    let start = Instant::now();
    while request_count(f) < n {
        assert!(start.elapsed() < WAIT, "等不到第 {n} 個模型請求");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// 把封鎖用的 UserPromptSubmit hook 寫入會話目錄的設定，然後重新啟動伺服器使其生效。
fn install_block_hook(f: &mut Fixture) {
    let ommd_dir = f.dir.path().join("home").join(".ommd");
    fs::create_dir_all(&ommd_dir).unwrap();
    // hook 輸出封鎖決策到 stdout；內容寫進檔案再用 cat 輸出，避免 shell 引號問題。
    fs::write(ommd_dir.join("hook-out"), block("WHY")).unwrap();
    fs::write(
        ommd_dir.join("settings.json"),
        json!({"hooks": {
            "UserPromptSubmit": [{
                "hooks": [{
                    "type": "command",
                    "command": format!("cat '{}'", ommd_dir.join("hook-out").display())
                }]
            }]
        }})
        .to_string(),
    )
    .unwrap();
    f.restart();
}

/// `--remote-control-client <addr> -p <prompt>`，回傳輸出。
fn print_remote(f: &Fixture, prompt: &str) -> std::process::Output {
    let mut cmd = ommd(&f.dir);
    cmd.args(["--remote-control-client", &f.addr, "-p", prompt])
        .env("OMMD_REMOTE_KEY", KEY)
        .stdin(Stdio::null());
    let out = cmd.output().unwrap_or_else(|e| panic!("remote-control-client 執行失敗：{e}"));
    eprintln!("client: {out:?}");
    out
}

fn stdout_of(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn remote_blocked_returns_reason_and_no_request() {
    let mut f = Fixture::start();
    install_block_hook(&mut f);

    let out = print_remote(&f, &format!("{MARKER} secret"));
    let stdout = stdout_of(&out);
    assert!(stdout.contains("UserPromptSubmit operation blocked by hook"), "{stdout}");
    assert!(stdout.contains("WHY"), "{stdout}");
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert_eq!(request_count(&f), 0, "被擋下不得送給模型");
}

#[test]
fn remote_history_does_not_reinject_blocked_message() {
    let mut f = Fixture::start();
    install_block_hook(&mut f);

    // 第一則被擋下，不進入會話歷史。
    let out = print_remote(&f, &format!("{MARKER} blocked"));
    assert!(stdout_of(&out).contains("UserPromptSubmit operation blocked by hook"));
    assert_eq!(request_count(&f), 0);

    // 同一條連線，連續送兩則正常訊息（不讀回覆，伺服器會依序處理）。
    let mut client = f.interactive();
    let _ = client.next_line(); // 歡迎訊息
    client.send("second message\n");
    client.send("third message\n");
    wait_for_requests(&f, 2);

    let bodies: Vec<serde_json::Value> = f.requests.lock().unwrap().clone();
    assert_eq!(bodies.len(), 2, "應恰好兩個模型請求");
    let s0 = bodies[0].to_string();
    assert!(!s0.contains(MARKER), "第一則請求不得含被擋下的原文：{s0}");
    // 第二個請求中第二則（second message）的原文恰好出現一次，證明歷史沒有重複注入。
    let s1 = bodies[1].to_string();
    assert_eq!(s1.matches("second message").count(), 1, "歷史沒有重複注入：{s1}");
    assert!(s1.contains("third message"), "第二則請求應包含第三則訊息：{s1}");
}

#[test]
fn remote_blocked_then_normal_gets_one_request() {
    let mut f = Fixture::start();
    install_block_hook(&mut f);

    // 第一則被擋下。
    let out = print_remote(&f, &format!("{MARKER} blocked"));
    assert!(stdout_of(&out).contains("UserPromptSubmit operation blocked by hook"));
    assert_eq!(request_count(&f), 0);

    // 接著送一則正常訊息，恰好 1 個請求。
    let mut client = f.interactive();
    let _ = client.next_line(); // 歡迎訊息
    client.send("normal message\n");
    wait_for_requests(&f, 1);

    let bodies: Vec<serde_json::Value> = f.requests.lock().unwrap().clone();
    assert_eq!(bodies.len(), 1);
    assert!(bodies[0].to_string().contains("normal message"), "{bodies:?}");
    assert!(!bodies[0].to_string().contains(MARKER), "不得含被擋下的原文：{bodies:?}");
}
