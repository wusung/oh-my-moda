//! SA-191 第 2 段 U6 的 PTY 測試（AC-191-02）：互動模式的 `/tasks` 選單。
//!
//! 在 PTY 上執行真正的 ommd；模型是 127.0.0.1 stub，HOME、cwd、暫存目錄皆隔離。
//! 背景命令把自己的 pid 寫到 `proj/pid.txt`，測試以 `/proc/<pid>` 判斷是否仍在執行。
//! 終端寬 120 欄；高度由 d213_support 固定為 90 列。測試結束前只清除自己啟動的 pid。
#![cfg(target_os = "linux")]

use crate::d213_support::{Sandbox, Tui};
use crate::d216_support::{Reply, Stub};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

const COLS: u16 = 120;
const MENU_TITLE: &str = "背景命令（x 停止";
const STOP_QUESTION: &str = "停止背景命令？";

fn wait_until(what: &str, mut ok: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !ok() {
        assert!(Instant::now() < deadline, "等不到：{what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn alive(pid: i32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

/// 只清除本測試啟動的 pid（由命令自己寫入 pid.txt）。
fn kill_leftover(pid: i32) {
    if alive(pid) {
        // SAFETY: pid 是本測試的背景命令寫入的自身 shell 行程編號；SIGKILL 不影響其他行程。
        unsafe {
            libc::kill(pid, libc::SIGKILL);
        }
    }
}

/// 模型第一回合送出背景命令，第二回合回覆 `started`。
fn stub_for(command: &str) -> Arc<Stub> {
    Stub::start(vec![
        Reply::tool("bash", json!({"command": command, "run_in_background": true})),
        Reply::text("started"),
    ])
}

/// 送出 `go`，等回覆出現，再讀出背景命令寫入 `proj/pid.txt` 的 pid。
fn start_background(tui: &mut Tui, sandbox: &Sandbox) -> i32 {
    tui.send("go\r");
    tui.wait_for("started");
    let file = sandbox.path("proj/pid.txt");
    let mut pid = 0;
    wait_until("proj/pid.txt", || {
        match std::fs::read_to_string(&file).ok().and_then(|t| t.trim().parse::<i32>().ok()) {
            Some(p) => {
                pid = p;
                true
            }
            None => false,
        }
    });
    pid
}

/// Esc 關閉選單：背景命令仍在、之後輸入的文字不少字。
#[test]
fn esc_closes_menu_and_keeps_background_and_input() {
    let stub = stub_for("echo $$ > pid.txt; sleep 300");
    let sandbox = Sandbox::new();
    let mut tui = sandbox.start(stub.port, COLS, &[], "bypassPermissions");
    let pid = start_background(&mut tui, &sandbox);

    tui.send("/tasks\r");
    tui.wait_for(MENU_TITLE);
    tui.send("\x1b");
    // 選單的標題列不會被清掉；關閉後 /tasks 的輸出為「已關閉。」。
    tui.wait_for("已關閉。");
    assert!(alive(pid), "Esc 取消後背景命令不得停止");

    tui.send("abc");
    tui.wait_for("abc");
    assert!(tui.screen().rows().iter().any(|r| r.contains("abc")), "輸入的文字不得少字");
    kill_leftover(pid);
}

/// `x` → 確認「停止」→ 命令群組不存在；再開 `/tasks`，狀態為已停止。
#[test]
fn x_then_stop_ends_the_command_and_list_shows_stopped() {
    let stub = stub_for("echo $$ > pid.txt; sleep 300");
    let sandbox = Sandbox::new();
    let mut tui = sandbox.start(stub.port, COLS, &[], "bypassPermissions");
    let pid = start_background(&mut tui, &sandbox);

    tui.send("/tasks\r");
    tui.wait_for(MENU_TITLE);
    tui.send("x");
    tui.wait_for(STOP_QUESTION);
    tui.send("\r");
    tui.wait_for("已停止背景命令");
    wait_until("命令群組結束", || !alive(pid));

    tui.send("/tasks\r");
    tui.wait_for("[已停止]");
    kill_leftover(pid);
}

/// `x` → 確認畫面選「取消」（方向鍵下 + Enter）→ 命令仍在。
#[test]
fn x_then_cancel_keeps_command_running() {
    let stub = stub_for("echo $$ > pid.txt; sleep 300");
    let sandbox = Sandbox::new();
    let mut tui = sandbox.start(stub.port, COLS, &[], "bypassPermissions");
    let pid = start_background(&mut tui, &sandbox);

    tui.send("/tasks\r");
    tui.wait_for(MENU_TITLE);
    tui.send("x");
    tui.wait_for(STOP_QUESTION);
    tui.send("\x1b[B");
    tui.send("\r");
    tui.wait_for("已取消，未停止任何命令");
    assert!(alive(pid), "選「取消」後背景命令不得停止");
    kill_leftover(pid);
}

/// 確認畫面停著時命令自行結束（sleep 3），再選「停止」：回報「未停止」，不可說「已停止背景命令」。
#[test]
fn stop_after_command_ended_reports_not_stopped() {
    let stub = stub_for("echo $$ > pid.txt; sleep 3");
    let sandbox = Sandbox::new();
    let mut tui = sandbox.start(stub.port, COLS, &[], "bypassPermissions");
    let pid = start_background(&mut tui, &sandbox);

    tui.send("/tasks\r");
    tui.wait_for(MENU_TITLE);
    tui.send("x");
    tui.wait_for(STOP_QUESTION);
    wait_until("命令自行結束", || !alive(pid));
    // pid 消失後 ommd 還要一點時間才把狀態改成已結束；立刻按 Enter 會走到真的停止。
    std::thread::sleep(Duration::from_millis(500));
    tui.send("\r");
    tui.wait_for("未停止：命令在確認前已結束");
    assert!(
        !tui.screen().rows().iter().any(|r| r.contains("已停止背景命令")),
        "命令已結束，不可回報已停止：\n{}",
        tui.screen().rows().join("\n")
    );
    kill_leftover(pid);
}

/// 沒有背景命令時 `/tasks` 顯示一行說明。
#[test]
fn empty_list_shows_hint() {
    let stub = Stub::start(Vec::new());
    let sandbox = Sandbox::new();
    let mut tui = sandbox.start(stub.port, COLS, &[], "bypassPermissions");
    tui.send("/tasks\r");
    tui.wait_for("沒有背景命令。");
}
