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
            stdin_gate::ask_line(|| Ok(()), &mut String::new())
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
    let outcome = runtime.block_on(run_watched(turn, &hooks, &cfg, esc_watch::EscWatch::spawn, |_| {}));
    assert!(matches!(outcome, TurnOutcome::Interrupted(InterruptSource::Person { .. })), "{outcome:?}");
    assert!(!stdin_gate::prompt_waiting(), "提示應已放棄讀取");
}

const PTY_CHILD: &str = "turn_interrupt::race_tests::pty_child";
const PTY_ENV: &str = "D149_PTY_CHILD";
static PROMPT_SHOWN: AtomicBool = AtomicBool::new(false);
static WATCHER_AT_LOCK: AtomicBool = AtomicBool::new(false);

/// D-149：監看器與詢問搶同一個終端，以子行程執行（需要自己的 fd 0）。
fn run_pty_child(scenario: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([PTY_CHILD, "--exact", "--ignored", "--nocapture"])
        .env(PTY_ENV, scenario)
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(50) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{scenario}：答案沒有被採用");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(child.wait().unwrap().success(), "{scenario}");
}

/// 監看器檢查過「沒有詢問」之後詢問才出現：答案不會被它讀走。連續 100 次。
#[test]
fn watcher_never_takes_an_answer() {
    run_pty_child("answers");
}

/// 監看器來不及讀到的 Esc 由詢問移走時發現，仍中斷回合。
#[test]
fn escape_found_by_the_prompt_interrupts_the_turn() {
    run_pty_child("esc");
}

fn attach_terminal() -> std::fs::File {
    use std::os::fd::FromRawFd;
    let (mut master, mut slave) = (0, 0);
    // SAFETY: openpty 寫入兩個有效 fd；從端複製到 fd 0 後關閉。
    unsafe {
        let null = std::ptr::null_mut::<libc::c_void>();
        assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
        assert_eq!(libc::dup2(slave, 0), 0);
        libc::close(slave);
        std::fs::File::from_raw_fd(master)
    }
}

/// 監看執行緒檢查完「沒有詢問」後停住，直到詢問已顯示才去搶 stdin 鎖。
fn hold_watcher_until_prompt() {
    WATCHER_AT_LOCK.store(true, Ordering::SeqCst);
    wait_until(|| PROMPT_SHOWN.swap(false, Ordering::SeqCst));
}

#[test]
#[ignore = "由 watcher_never_takes_an_answer 等測試以子行程執行"]
fn pty_child() {
    let Ok(scenario) = std::env::var(PTY_ENV) else { return };
    let mut keyboard = attach_terminal();
    esc_watch::test_sync::BEFORE_LOCK.set(hold_watcher_until_prompt).unwrap();
    let watch = esc_watch::EscWatch::spawn().unwrap();
    if scenario == "esc" {
        wait_until(|| WATCHER_AT_LOCK.load(Ordering::SeqCst));
        keyboard.write_all(b"ab\x1b").unwrap();
        let mut echo = [0; 4]; // "ab^["：回顯出現＝已進入終端的輸入緩衝
        std::io::Read::read_exact(&mut keyboard, &mut echo).unwrap();
        stdin_gate::ask_line(|| panic!("已中斷，不得再顯示詢問"), &mut String::new()).unwrap_err();
        assert!(watch.pressed());
        assert_eq!(stdin_gate::take_pending_bytes(), b"ab");
        PROMPT_SHOWN.store(true, Ordering::SeqCst);
        drop(watch);
        assert!(!stdin_gate::esc_seen(), "不得影響下一個回合");
        return;
    }
    for i in 0..100 {
        wait_until(|| WATCHER_AT_LOCK.swap(false, Ordering::SeqCst));
        let mut answer = String::new();
        let show = || {
            PROMPT_SHOWN.store(true, Ordering::SeqCst); // 監看器此刻起可以去搶
            keyboard.write_all(format!("{i}\n").as_bytes())
        };
        stdin_gate::ask_line(show, &mut answer).unwrap();
        assert_eq!(answer, format!("{i}\n"));
        assert!(!stdin_gate::has_pending(), "不得殘留");
    }
    assert!(!watch.pressed());
    // 讓停在同步點的監看器結束。
    let done = std::thread::spawn(move || drop(watch));
    wait_until(|| {
        PROMPT_SHOWN.store(true, Ordering::SeqCst);
        done.is_finished()
    });
}
