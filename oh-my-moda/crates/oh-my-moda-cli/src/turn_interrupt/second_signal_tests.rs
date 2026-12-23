//! 中斷流程開始後到達的第二個訊號不得遺失（D-156）。
//!
//! 結果是行程被訊號結束，因此以子行程重新執行本測試檔中的 `child`，由父行程看結束狀態。
//! 訊號在固定的程式位置送出（turn 被丟棄時、hook 結束前），不依賴時間或負載。

use super::*;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus};

const CHILD: &str = "turn_interrupt::second_signal_tests::child";
const CASE_ENV: &str = "D156_CASE";

fn send(sig: libc::c_int) {
    // SAFETY: 只對本執行緒送訊號；raise 在處理函式執行完才返回，旗標必已設定。
    unsafe { libc::raise(sig) };
}

fn run_child(case: &str) -> ExitStatus {
    let out = Command::new(std::env::current_exe().unwrap())
        .args([CHILD, "--exact", "--ignored", "--nocapture"])
        .env(CASE_ENV, case)
        .output()
        .unwrap();
    println!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    out.status
}

/// 第一個訊號已取出、turn 正在清理時到達的第二個訊號。
#[test]
fn signal_during_turn_cleanup_ends_process() {
    assert_eq!(run_child("cleanup-int").signal(), Some(libc::SIGINT));
    assert_eq!(run_child("cleanup-term").signal(), Some(libc::SIGTERM));
}

/// hook 結束前一刻到達的第二個訊號：hook 先完成也不得丟掉。
#[test]
fn signal_as_hook_finishes_ends_process() {
    assert_eq!(run_child("hook-int").signal(), Some(libc::SIGINT));
    assert_eq!(run_child("hook-term").signal(), Some(libc::SIGTERM));
}

/// 對照：流程開始前的重複訊號（例：`timeout` 對行程與群組各送一次）仍算一次中斷，行程不結束。
#[test]
fn repeated_signal_before_interrupt_counts_once() {
    assert_eq!(run_child("repeat").code(), Some(0));
}

/// 被丟棄時送出訊號。
struct SignalOnDrop(Option<libc::c_int>);
impl Drop for SignalOnDrop {
    fn drop(&mut self) {
        if let Some(sig) = self.0 {
            send(sig);
        }
    }
}

#[test]
#[ignore = "由本檔其他測試以子行程執行"]
fn child() {
    let Ok(case) = std::env::var(CASE_ENV) else { return };
    let (on_drop, hook, repeat) = match case.as_str() {
        "cleanup-int" => (Some(libc::SIGINT), "true", 1),
        "cleanup-term" => (Some(libc::SIGTERM), "true", 1),
        "hook-int" => (None, "kill -INT $PPID", 1),
        "hook-term" => (None, "kill -TERM $PPID", 1),
        "repeat" => (None, "true", 2),
        other => panic!("unknown case {other}"),
    };
    let mut settings = Settings::default();
    let command = HookCommand { kind: "command".to_string(), command: hook.to_string(), ..Default::default() };
    settings.hooks.hooks.insert("Interrupt".to_string(), vec![HookMatcher { matcher: "*".to_string(), hooks: vec![command] }]);
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = TurnInterruptConfig::for_session("second-signal".to_string(), false);
    cfg.stop_dir = dir.path().join("interrupts");
    cfg.timeout = None;
    let turn = async move {
        let _guard = SignalOnDrop(on_drop);
        (0..repeat).for_each(|_| send(libc::SIGINT));
        std::future::pending::<()>().await;
    };
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let outcome = runtime.block_on(run(turn, &Hooks::new(settings), &cfg));
    assert!(matches!(outcome, TurnOutcome::Interrupted(InterruptSource::Person { .. })), "{outcome:?}");
}
