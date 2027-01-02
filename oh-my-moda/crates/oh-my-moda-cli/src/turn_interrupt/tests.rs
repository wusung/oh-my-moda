use super::esc_watch::split_esc;
use super::*;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// `run` 會暫時接管行程層級的 SIGINT／SIGTERM：所有呼叫 `run` 的測試序列化執行。
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn hooks_with(command: &str) -> Hooks {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        "Interrupt".to_string(),
        vec![HookMatcher {
            matcher: "*".to_string(),
            hooks: vec![HookCommand { kind: "command".to_string(), command: command.to_string(), ..Default::default() }],
        }],
    );
    Hooks::new(settings)
}

fn config(dir: &std::path::Path, id: &str, timeout: Option<Duration>) -> TurnInterruptConfig {
    TurnInterruptConfig {
        session_id: id.to_string(),
        cwd: "/work".to_string(),
        watch_keyboard: false,
        timeout,
        stop_dir: dir.join("interrupts"),
        scratchpad_dir: None,
        print: false,
    }
}

/// 永不完成的 turn；被丟棄時設旗標（模擬工具子程序的 drop guard 清理）。
struct DropFlag(Arc<AtomicBool>);
impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

fn endless_turn(dropped: Arc<AtomicBool>) -> impl Future<Output = &'static str> {
    async move {
        let _flag = DropFlag(dropped);
        std::future::pending::<()>().await;
        "unreachable"
    }
}

fn read_payload(path: &std::path::Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("hook payload")).expect("json")
}

/// AC-109-04：正常完成的 turn 不觸發 Interrupt，也不留下登記檔。
#[tokio::test]
async fn completed_turn_does_not_fire_hook() {
    let _g = serial();
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("hook.json");
    let hooks = hooks_with(&format!("cat > {}", log.display()));
    let cfg = config(dir.path(), "sess-done", Some(Duration::from_secs(5)));
    let outcome = run(async { "answer" }, &hooks, &cfg).await;
    assert!(matches!(outcome, TurnOutcome::Completed("answer")));
    assert!(!log.exists(), "Interrupt hook must not run for a completed turn");
    assert!(!cfg.stop_dir.join("sess-done.running").exists());
}

/// AC-109-03：系統逾時中斷 turn，hook 收到 source=system、ommd_reason=timeout。
#[tokio::test]
async fn timeout_interrupts_with_system_source() {
    let _g = serial();
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("hook.json");
    let hooks = hooks_with(&format!("cat > {}", log.display()));
    let cfg = config(dir.path(), "sess-timeout", Some(Duration::from_millis(150)));
    let dropped = Arc::new(AtomicBool::new(false));
    let outcome = run(endless_turn(dropped.clone()), &hooks, &cfg).await;
    let TurnOutcome::Interrupted(source) = outcome else { panic!("expected interrupt") };
    assert_eq!(source, InterruptSource::System { reason: "timeout".to_string() });
    assert!(dropped.load(Ordering::SeqCst), "interrupted turn must be dropped");
    let payload = read_payload(&log);
    assert_eq!(payload["hook_event_name"], "Interrupt");
    assert_eq!(payload["session_id"], "sess-timeout");
    assert_eq!(payload["cwd"], "/work");
    assert_eq!(payload["source"], "system");
    assert_eq!(payload["ommd_reason"], "timeout");
}

/// AC-109-02：另一個 session 以 `request_stop` 停止，source=session 並帶來源 session id。
#[tokio::test]
async fn stop_request_interrupts_with_session_source() {
    let _g = serial();
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("hook.json");
    let hooks = hooks_with(&format!("cat > {}", log.display()));
    let cfg = config(dir.path(), "0123456789abcdef", None);
    let stop_dir = cfg.stop_dir.clone();
    let requester = tokio::spawn(async move {
        for _ in 0..100 {
            let sent = request_stop(&stop_dir, "01234567", Some("other-session"));
            if !sent.is_empty() {
                return sent;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        Vec::new()
    });
    let outcome = run(endless_turn(Arc::new(AtomicBool::new(false))), &hooks, &cfg).await;
    assert_eq!(requester.await.unwrap(), vec!["0123456789abcdef".to_string()]);
    let TurnOutcome::Interrupted(source) = outcome else { panic!("expected interrupt") };
    assert_eq!(source, InterruptSource::Session { source_session: "other-session".to_string() });
    let payload = read_payload(&log);
    assert_eq!(payload["source"], "session");
    assert_eq!(payload["ommd_source_session"], "other-session");
    // 登記與要求在 turn 結束後清除；之後的 stop 不再送出要求。
    assert!(request_stop(&cfg.stop_dir, "0123456789abcdef", None).is_empty());
}

/// 沒有執行中 turn（或前綴過短、行程已結束）時不送出要求。
#[test]
fn request_stop_requires_live_registration() {
    let dir = tempfile::tempdir().unwrap();
    assert!(request_stop(dir.path(), "abc", None).is_empty());
    std::fs::write(dir.path().join("deadbeefcafe.running"), r#"{"pid":4294967294}"#).unwrap();
    assert!(request_stop(dir.path(), "deadbeefcafe", None).is_empty());
    assert!(!dir.path().join("deadbeefcafe.running").exists(), "stale registration removed");
    let pid = std::process::id();
    std::fs::write(dir.path().join("feedface0000.running"), format!(r##"{{"pid":{pid}}}"##)).unwrap();
    assert!(request_stop(dir.path(), "feed", None).is_empty(), "prefix shorter than 8 rejected");
    assert_eq!(request_stop(dir.path(), "feedface0000", Some("")), vec!["feedface0000".to_string()]);
    assert_eq!(stop_request::take(dir.path(), "feedface0000").as_deref(), Some("unknown"));
}

/// AC-109-01（訊號管道）：SIGINT 中斷 turn，source=person、channel=signal；行程不結束。
#[cfg(unix)]
#[tokio::test]
async fn sigint_interrupts_with_person_source() {
    let _g = serial();
    let dir = tempfile::tempdir().unwrap();
    let hooks = hooks_with("true");
    let cfg = config(dir.path(), "sess-sigint", None);
    let running = cfg.stop_dir.join("sess-sigint.running");
    let trigger = std::thread::spawn(move || {
        while !running.exists() {
            std::thread::sleep(Duration::from_millis(10));
        }
        // 登記後才安裝訊號處理；再等一下確保已安裝。
        std::thread::sleep(Duration::from_millis(100));
        unsafe { libc::kill(libc::getpid(), libc::SIGINT) };
    });
    let outcome = run(endless_turn(Arc::new(AtomicBool::new(false))), &hooks, &cfg).await;
    trigger.join().unwrap();
    let TurnOutcome::Interrupted(source) = outcome else { panic!("expected interrupt") };
    assert_eq!(source, InterruptSource::Person { channel: Some("signal".to_string()) });
}

/// AC-109-05：hook 以非零碼結束時，turn 仍維持中斷，turn 資源已清理。
#[tokio::test]
async fn failing_hook_keeps_turn_interrupted() {
    let _g = serial();
    let dir = tempfile::tempdir().unwrap();
    let hooks = hooks_with("echo boom >&2; exit 1");
    let cfg = config(dir.path(), "sess-fail", Some(Duration::from_millis(100)));
    let dropped = Arc::new(AtomicBool::new(false));
    let outcome = run(endless_turn(dropped.clone()), &hooks, &cfg).await;
    assert!(matches!(outcome, TurnOutcome::Interrupted(InterruptSource::System { .. })));
    assert!(dropped.load(Ordering::SeqCst));
    assert!(!cfg.stop_dir.join("sess-fail.running").exists());
}

#[test]
fn split_esc_detects_lone_escape_only() {
    assert_eq!(split_esc(b"\x1b"), (true, Vec::new()));
    assert_eq!(split_esc(b"ab\x1b"), (true, b"ab".to_vec()));
    assert_eq!(split_esc(b"\x1b\x1b[A"), (true, b"\x1b[A".to_vec()));
    assert_eq!(split_esc(b"\x1b[A"), (false, b"\x1b[A".to_vec()));
    assert_eq!(split_esc(b"hi\n"), (false, b"hi\n".to_vec()));
}

#[test]
fn describe_and_error_text() {
    let person = InterruptSource::Person { channel: Some("keyboard".to_string()) };
    assert_eq!(describe(&person), "Interrupted · by user (keyboard)");
    let err: anyhow::Error = TurnInterrupted(person).into();
    assert!(err.is::<TurnInterrupted>());
    let session = InterruptSource::Session { source_session: "unknown".to_string() };
    assert_eq!(describe(&session), "Interrupted · by user (ommd stop)");
    let session = InterruptSource::Session { source_session: "abc".to_string() };
    assert_eq!(describe(&session), "Interrupted · stopped by another session (abc)");
    let system = InterruptSource::System { reason: "timeout".to_string() };
    assert_eq!(describe(&system), "Interrupted · by system (timeout)");
}

#[test]
fn session_key_prefers_active_session() {
    let id = uuid::Uuid::new_v4();
    assert_eq!(session_key(Some(id)), id.to_string());
    assert_eq!(session_key(None), session_key(None));
}

/// 進入 worktree 後 Interrupt hook 的 cwd 必須是執行單元目錄，不是行程目錄（D-284 退回：turn_interrupt.rs:48）。
#[tokio::test]
async fn interrupt_config_cwd_follows_the_execution_unit() {
    let process = std::env::current_dir().unwrap();
    let unit_dir = process.join("interrupt-unit-worktree");
    let cfg = oh_my_moda_agent::exec_cwd::scope(async {
        oh_my_moda_agent::exec_cwd::set(&unit_dir);
        TurnInterruptConfig::for_session("cwd-unit".to_string(), false)
    })
    .await;
    assert_eq!(cfg.cwd, unit_dir.to_string_lossy());
    assert_ne!(cfg.cwd, process.to_string_lossy());
}
