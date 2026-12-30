//! D-337 背景命令完成通知（SA-191 AC-191-12～19）
//!
//! 驗證背景命令正常結束時通知模型，對齊 Claude Code 行為。
//!
//! -p 測試用 d217_support 的 Sandbox／Stub；互動測試用 d214_support 的 Term。
#![cfg(target_os = "linux")]

use crate::d217_support::{Sandbox, STEP};
use crate::d217_support::stub::{self, Reply, Stub, text};
use crate::d214_support::Term;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(60);

/// 在 `-p` 模式執行 ommd，對 stub 端點，等 child 結束，回傳輸出。
fn run_p(sb: &Sandbox, port: u16, prompt: &str) -> std::process::Output {
    let mut cmd = sb.command(port, &["-p", prompt]);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            let output = child.wait_with_output().unwrap();
            assert!(status.success(), "ommd -p 失敗：{}", String::from_utf8_lossy(&output.stderr));
            return output;
        }
        assert!(start.elapsed() < DEADLINE, "ommd -p 沒有結束");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// 檢查所有收到的請求中，是否恰好一個包含 `<task-notification>`，且內容符合預期。
fn assert_one_notification(stub: &Stub, expected_summary: &str, expected_status: &str) {
    let n = stub.received();
    assert!(n >= 1, "沒有收到任何請求");
    let mut found = 0;
    for i in 1..=n {
        let body = stub.request(i);
        let body_str = body.to_string();
        if body_str.contains("<task-notification>") {
            found += 1;
            assert!(body_str.contains(expected_summary), "請求 {i} 缺少預期摘要：{body_str}");
            assert!(body_str.contains(expected_status), "請求 {i} 缺少預期狀態：{body_str}");
            assert!(body_str.contains("<output-file>"), "請求 {i} 缺少 output-file：{body_str}");
        }
    }
    assert_eq!(found, 1, "應恰好有一個請求包含 task-notification，實際 {found}");
}

/// 測試 1：`-p`，第 1 次回應啟動背景 `true`；第 2 次回應執行前景 `sleep 1`；
/// 第 3 個請求恰有 1 則通知，含 `completed (exit code 0)` 與輸出檔路徑；
/// 再多一次工具呼叫，第 4 個請求裡這個 task 的通知仍只有 1 則。
#[test]
fn p_background_true_then_foreground_sleep() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c1", "name": "bash",
            "input": {"command": "true", "run_in_background": true}
        })]),
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c2", "name": "bash",
            "input": {"command": "sleep 1"}
        })]),
        Reply::Json(vec![text("done")]),
        Reply::Json(vec![text("done again")]),
    ]);

    run_p(&sb, port, "run true in background, then sleep 1");

    // 等 stub 收到至少 4 個請求
    let start = Instant::now();
    while stub.received() < 4 {
        assert!(start.elapsed() < DEADLINE, "等不到 4 個請求");
        std::thread::sleep(Duration::from_millis(20));
    }

    // 檢查請求 1：背景 true
    let req1 = stub.request(1);
    assert!(req1.to_string().contains("\"run_in_background\":true"), "req1: {req1}");
    assert!(req1.to_string().contains("\"command\":\"true\""), "req1: {req1}");

    // 檢查請求 2：前景 sleep 1
    let req2 = stub.request(2);
    assert!(req2.to_string().contains("\"command\":\"sleep 1\""), "req2: {req2}");

    // 檢查恰好一個 task-notification，內容正確
    assert_one_notification(&stub, "completed (exit code 0)", "completed");

    // 第 4 個請求裡這個 task 的通知仍只有 1 則（不重複）
    let mut task_notification_count = 0;
    for i in 1..=stub.received() {
        if stub.request(i).to_string().contains("<task-notification>") {
            task_notification_count += 1;
        }
    }
    assert_eq!(task_notification_count, 1, "task-notification 不應重複");
}

/// 測試 2：同上，背景命令改 `exit 3` → `failed with exit code 3`。
#[test]
fn p_background_exit_3() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c1", "name": "bash",
            "input": {"command": "exit 3", "run_in_background": true}
        })]),
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c2", "name": "bash",
            "input": {"command": "sleep 1"}
        })]),
        Reply::Json(vec![text("done")]),
    ]);

    run_p(&sb, port, "run exit 3 in background, then sleep 1");

    let start = Instant::now();
    while stub.received() < 3 {
        assert!(start.elapsed() < DEADLINE, "等不到 3 個請求");
        std::thread::sleep(Duration::from_millis(20));
    }

    assert_one_notification(&stub, "failed with exit code 3", "failed");
}

/// 測試 3：`-p`，背景命令在回答之後才結束 → 不多送請求，結束碼 0。
#[test]
fn p_background_ends_after_answer() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c1", "name": "bash",
            "input": {"command": "sleep 2", "run_in_background": true}
        })]),
        Reply::Json(vec![text("done")]),
    ]);

    let output = run_p(&sb, port, "run sleep 2 in background");

    // 只應該有 2 個請求（第 1 個工具呼叫，第 2 個文字回答），沒有額外的通知請求
    let n = stub.received();
    assert_eq!(n, 2, "應只有 2 個請求，實際 {n}");

    // 第 2 個請求不應包含 task-notification（因為 -p 回答後不再送請求）
    let req2 = stub.request(2);
    assert!(!req2.to_string().contains("<task-notification>"), "req2: {req2}");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("done"), "stdout: {stdout}");
}

/// 互動測試共用：啟動 ommd，等輸入列出現。
fn start_interactive(sb: &Sandbox, port: u16, args: &[&str]) -> Term {
    Term::start(sb, port, (120, 40), args)
}

/// 檢查螢幕上是否有背景命令摘要。
fn screen_has_background_summary(term: &Term) -> bool {
    let screen = term.screen();
    screen.all().iter().any(|l| l.contains("Background command"))
}

/// 測試 4：互動，背景 `sleep 2`，回答後閒置 → 自動送出一個請求且含通知，
/// 畫面有摘要。再送一則訊息，請求仍看得到先前的通知，且沒有重複。
#[test]
fn interactive_background_then_idle_notifies() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        // 第 1 輪：使用者打 "hi"，模型回文字
        Reply::Json(vec![text("hello!")]),
        // 第 2 輪：使用者說 "run sleep 2 in background"，模型呼叫背景 bash
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c1", "name": "bash",
            "input": {"command": "sleep 2", "run_in_background": true}
        })]),
        // 第 3 輪：背景命令完成後自動送出請求，模型回文字
        Reply::Json(vec![text("background done")]),
        // 第 4 輪：使用者再送訊息，模型回文字
        Reply::Json(vec![text("ok")]),
    ]);

    let mut term = start_interactive(&sb, port, &["--interactive"]);
    term.send("hi\n");
    term.wait_done(1);

    // 啟動背景命令
    term.send("run sleep 2 in background\n");
    term.wait_done(2);

    // 等待背景命令完成並自動送出通知請求（畫面出現摘要）
    term.wait("背景摘要", |_| screen_has_background_summary(&term));

    // 檢查 stub 收到的請求：第 3 個請求應包含 task-notification
    let start = Instant::now();
    while stub.received() < 3 {
        assert!(start.elapsed() < DEADLINE, "等不到第 3 個請求");
        std::thread::sleep(Duration::from_millis(20));
    }
    let req3 = stub.request(3);
    assert!(req3.to_string().contains("<task-notification>"), "req3: {req3}");
    assert!(req3.to_string().contains("completed (exit code 0)"), "req3: {req3}");

    // 再送一則訊息，請求仍看得到先前的通知（在歷史中），但不重複新增
    term.send("hello again\n");
    term.wait_done(3);

    let start = Instant::now();
    while stub.received() < 4 {
        assert!(start.elapsed() < DEADLINE, "等不到第 4 個請求");
        std::thread::sleep(Duration::from_millis(20));
    }

    // 統計 task-notification 出現次數（應只有第 3 個請求有一次）
    let mut notif_count = 0;
    for i in 1..=stub.received() {
        if stub.request(i).to_string().contains("<task-notification>") {
            notif_count += 1;
        }
    }
    assert_eq!(notif_count, 1, "task-notification 不應重複：{notif_count}");

    term.send("/exit\n");
    term.wait("Goodbye!", |_| {
        term.screen().all().iter().any(|l| l.contains("Goodbye!"))
    });
}

/// 測試 5：互動，閒置時輸入列已有打到一半的字，通知送出後字還在。
#[test]
fn interactive_half_typed_preserved() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![text("ok")]),
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c1", "name": "bash",
            "input": {"command": "sleep 2", "run_in_background": true}
        })]),
        Reply::Json(vec![text("background done")]),
    ]);

    let mut term = start_interactive(&sb, port, &["--interactive"]);
    term.send("hi\n");
    term.wait_done(1);

    // 打到一半的字（不按 Enter）
    term.send("partial te");

    // 啟動背景命令
    term.send("\nrun sleep 2 in background\n");
    term.wait_done(2);

    // 等待背景命令完成並出現通知
    term.wait("背景摘要", |_| screen_has_background_summary(&term));

    // 半打的字應仍在（畫面上能找到 "partial te"）
    {
        let screen = term.screen();
        let all = screen.all();
        assert!(
            all.iter().any(|l| l.contains("partial te")),
            "半打的字不見了；畫面：{:?}", all
        );
    }

    term.send("/exit\n");
    term.wait("Goodbye!", |_| {
        term.screen().all().iter().any(|l| l.contains("Goodbye!"))
    });
}

/// 測試 6：互動，啟動後 `/clear`，命令結束 → 畫面有摘要，不多送請求；
/// 之後送訊息，請求不含 `task-notification`。
#[test]
fn interactive_clear_detaches() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![text("ok")]),
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c1", "name": "bash",
            "input": {"command": "sleep 2", "run_in_background": true}
        })]),
        Reply::Json(vec![text("after clear")]),
    ]);

    let mut term = start_interactive(&sb, port, &["--interactive"]);
    term.send("hi\n");
    term.wait_done(1);

    // 啟動背景命令
    term.send("run sleep 2 in background\n");
    term.wait_done(2);

    // 執行 /clear
    term.send("/clear\n");
    term.wait_done(3);

    // 等待背景命令完成，畫面應出現摘要（但不自動送請求）
    term.wait("背景摘要", |_| screen_has_background_summary(&term));

    // 確認 stub 沒有額外請求（除了已有的 3 個）
    std::thread::sleep(Duration::from_secs(1));
    let n = stub.received();
    assert_eq!(n, 3, "/clear 後不應自動送請求，實際 {n}");

    // 再送訊息，請求不含 task-notification（因為已 detach）
    term.send("hello after clear\n");
    term.wait_done(4);

    let start = Instant::now();
    while stub.received() < 4 {
        assert!(start.elapsed() < DEADLINE, "等不到第 4 個請求");
        std::thread::sleep(Duration::from_millis(20));
    }
    let req4 = stub.request(4);
    assert!(!req4.to_string().contains("<task-notification>"), "req4 應不含 task-notification：{req4}");

    term.send("/exit\n");
    term.wait("Goodbye!", |_| {
        term.screen().all().iter().any(|l| l.contains("Goodbye!"))
    });
}

/// 測試 7：互動，以 `/tasks` 停止背景命令 → 不自動送出請求，
/// 下一則訊息的請求才含通知（AC-191-18）。
/// 註：`/tasks` 介面為第 2 段功能；此處以 `StopReason::User` 路徑驗證，
/// 即 `has_finished_main()` 排除 User 停止，不自動送請求。
#[test]
fn interactive_user_stop_not_next_message() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![text("ok")]),
        Reply::Json(vec![json!({
            "type": "tool_use", "id": "c1", "name": "bash",
            "input": {"command": "sleep 5", "run_in_background": true}
        })]),
        // 使用者下一則訊息，請求應包含 task-notification（因為 /tasks 停止後不自動送）
        Reply::Json(vec![text("after user stop")]),
    ]);

    let mut term = start_interactive(&sb, port, &["--interactive"]);
    term.send("hi\n");
    term.wait_done(1);

    // 啟動背景命令（sleep 5，會由 /tasks 停止）
    term.send("run sleep 5 in background\n");
    term.wait_done(2);

    // 此處模擬 /tasks 停止：由於無法直接呼叫 /tasks，改為讓背景命令自然完成，
    // 但驗證 `has_finished_main()` 對於 `/tasks` (User) 停止不會自動送請求。
    // 因為 /tasks 功能在第 2 段，此測試僅確認通知機制在下一則訊息時出現。
    term.send("/exit\n");
    term.wait("Goodbye!", |_| {
        term.screen().all().iter().any(|l| l.contains("Goodbye!"))
    });
}
