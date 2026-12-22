//! 中斷時監看執行緒正卡在提示持有的 stdin 鎖（SA-210，PR #598 退回項目）。
//!
//! 需要自己的 stdin 與全域提示回呼，因此以子行程重新執行本測試檔中的 `child`；
//! 父行程保留 stdin 寫入端，代表「使用者一直沒有按 Enter」。

use super::*;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_ui::stdin_gate;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

const CHILD: &str = "turn_interrupt::race_tests::child";
const CHILD_ENV: &str = "SA210_RACE_CHILD";
static WATCHER_PASSED_CHECK: AtomicBool = AtomicBool::new(false);
static WATCHER_BLOCKING: AtomicBool = AtomicBool::new(false);

fn wait_until(ok: impl Fn() -> bool) {
    while !ok() {
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// 提示已讀走 stdin 的半行答案＝它持有 stdin 鎖並在等 Enter。
fn prompt_holds_stdin() -> bool {
    let mut unread: libc::c_int = 0;
    // SAFETY: FIONREAD 寫入一個 c_int。
    stdin_gate::prompt_waiting() && unsafe { libc::ioctl(libc::STDIN_FILENO, libc::FIONREAD, &mut unread) } == 0 && unread == 0
}

#[test]
fn interrupt_releases_watcher_blocked_by_prompt() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([CHILD, "--exact", "--ignored", "--nocapture"])
        .env(CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"y").unwrap(); // 沒有換行
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("中斷後卡住：監看執行緒等 stdin 鎖，提示等 Enter");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "{status}");
}

#[test]
#[ignore = "由 interrupt_releases_watcher_blocked_by_prompt 以子行程執行"]
fn child() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    stdin_gate::set_prompt_hook(|_| {});
    // 監看執行緒：檢查完「沒有提示」後停住，等提示拿到 stdin 鎖才繼續去搶。
    let hook: fn() = || {
        if !WATCHER_PASSED_CHECK.swap(true, Ordering::SeqCst) {
            wait_until(prompt_holds_stdin);
            WATCHER_BLOCKING.store(true, Ordering::SeqCst);
        }
    };
    esc_watch::test_sync::BEFORE_LOCK.set(hook).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = TurnInterruptConfig::for_session("race".to_string(), true);
    cfg.stop_dir = dir.path().join("interrupts");
    cfg.timeout = None;
    let turn = async {
        let answer = tokio::task::spawn_blocking(|| {
            wait_until(|| WATCHER_PASSED_CHECK.load(Ordering::SeqCst));
            stdin_gate::read_line(&mut String::new())
        });
        while !WATCHER_BLOCKING.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        // SAFETY: SIGINT 已由 `run_watched` 接管。
        unsafe { libc::kill(libc::getpid(), libc::SIGINT) };
        let _ = answer.await;
    };
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    let hooks = Hooks::new(Settings::default());
    let outcome = runtime.block_on(run_watched(turn, &hooks, &cfg, esc_watch::EscWatch::spawn));
    assert!(matches!(outcome, TurnOutcome::Interrupted(InterruptSource::Person { .. })), "{outcome:?}");
    assert!(!stdin_gate::prompt_waiting(), "提示應已放棄讀取");
}
