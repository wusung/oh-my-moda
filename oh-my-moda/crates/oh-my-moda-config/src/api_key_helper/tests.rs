use super::*;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "sa181-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn counter_path(dir: &PathBuf) -> PathBuf {
    dir.join("counter")
}

fn helper_cmd(counter: &PathBuf) -> String {
    format!(r#"echo x >> "{}"; echo tok"#, counter.display())
}

fn x_count(dir: &PathBuf) -> usize {
    fs::read_to_string(dir).unwrap_or_default().chars().filter(|&c| c == 'x').count()
}

#[test]
fn not_configured_returns_none() {
    let h = ApiKeyHelper::new(None, DEFAULT_TTL_MS, Some("user"));
    assert_eq!(h.resolve("initial").unwrap(), None);
}

#[test]
fn empty_command_returns_none() {
    // 純空白命令視為未設定（FR-181-01）。
    let h = ApiKeyHelper::new(Some("   ".to_string()), DEFAULT_TTL_MS, Some("user"));
    assert_eq!(h.resolve("initial").unwrap(), None);
}

#[test]
fn project_layer_not_allowed() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), DEFAULT_TTL_MS, Some("project"));
    assert_eq!(h.resolve("initial").unwrap(), None);
    assert!(!counter.exists(), "project-scoped helper must not run");
}

#[test]
fn cache_hit_runs_once() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), DEFAULT_TTL_MS, Some("user"));
    let k1 = h.resolve("initial").unwrap().unwrap();
    let k2 = h.resolve("ttl").unwrap().unwrap();
    assert_eq!(k1, "tok");
    assert_eq!(k2, "tok");
    let n = x_count(&counter);
    assert_eq!(n, 1, "helper must run exactly once within TTL");
}

#[test]
fn ttl_expired_reruns() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 1, Some("user")); // 1 ms TTL
    let _ = h.resolve("initial").unwrap();
    thread::sleep(std::time::Duration::from_millis(10));
    let _ = h.resolve("ttl").unwrap();
    let n = x_count(&counter);
    assert_eq!(n, 2, "helper must re-run after TTL expired");
}

#[test]
fn exit_failure_is_reported() {
    let h = ApiKeyHelper::new(Some("sh -c 'exit 1'".to_string()), DEFAULT_TTL_MS, Some("user"));
    let err = h.resolve("initial").unwrap_err();
    assert!(matches!(err, HelperError::Exit { .. }));
    let msg = err.to_string();
    assert!(msg.contains("apiKeyHelper"));
    assert!(msg.contains("exit"));
}

#[test]
fn empty_output_is_reported() {
    let h = ApiKeyHelper::new(Some("sh -c 'printf \"\"'".to_string()), DEFAULT_TTL_MS, Some("user"));
    let err = h.resolve("initial").unwrap_err();
    assert!(matches!(err, HelperError::Empty));
    assert!(err.to_string().contains("apiKeyHelper"));
}

#[test]
fn custom_layer_allowed() {
    let h = ApiKeyHelper::new(Some("sh -c 'echo tok'".to_string()), DEFAULT_TTL_MS, Some("custom"));
    assert_eq!(h.resolve("initial").unwrap().unwrap(), "tok");
}

#[test]
fn ttl_from_env_parses_science_and_underscores() {
    unsafe { std::env::set_var("CLAUDE_CODE_API_KEY_HELPER_TTL_MS", "2e5") };
    assert_eq!(ttl_from_env(), 200_000);
    unsafe { std::env::set_var("CLAUDE_CODE_API_KEY_HELPER_TTL_MS", "300_000") };
    assert_eq!(ttl_from_env(), 300_000);
    unsafe { std::env::remove_var("CLAUDE_CODE_API_KEY_HELPER_TTL_MS") };
    assert_eq!(ttl_from_env(), DEFAULT_TTL_MS);
}

#[test]
fn ttl_from_env_huge_does_not_panic() {
    unsafe { std::env::set_var("CLAUDE_CODE_API_KEY_HELPER_TTL_MS", "1e40") }; // 超出 u64 範圍
    assert_eq!(ttl_from_env(), DEFAULT_TTL_MS, "超大 TTL 不得 panic，回預設值");
    unsafe { std::env::remove_var("CLAUDE_CODE_API_KEY_HELPER_TTL_MS") };
}

#[cfg(unix)]
#[test]
fn helper_timeout_kills_child() {
    // sleep 遠超過 30 秒逾時，期待 HelperError::Timeout 且不卡住。
    let h = ApiKeyHelper::new(Some("sleep 100".to_string()), DEFAULT_TTL_MS, Some("user"));
    let err = h.resolve("initial").unwrap_err();
    assert!(matches!(err, HelperError::Timeout), "期待逾時錯誤，實際：{err:?}");
    let msg = err.to_string();
    assert!(msg.contains("apiKeyHelper"));
    assert!(msg.contains("timeout"));
}

/// helper 自身回傳 token 後背景化長睡眠孫行程：process group 必須整組殺死，
/// 否則孫行程持有 stdout 管線，wait_with_output 永遠不回，逾時分支也殺不掉行程。
#[cfg(unix)]
#[test]
fn helper_timeout_with_grandchild_does_not_deadlock() {
    let h = ApiKeyHelper::new(Some("sh -c 'echo tok; sleep 1000 &'".to_string()), DEFAULT_TTL_MS, Some("user"));
    let started = Instant::now();
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let _ = tx.send(h.resolve("initial"));
    });
    let err = rx
        .recv_timeout(Duration::from_secs(120))
        .expect("helper 不得在三次嘗試上限內卡住（約 90.2s）")
        .expect_err("期待逾時錯誤，不得死鎖");
    let _ = handle.join();
    assert!(matches!(err, HelperError::Timeout), "期待逾時錯誤，實際：{err:?}");
    assert!(
        started.elapsed() < Duration::from_secs(120),
        "必須在三次嘗試上限內回傳，不得死鎖：{:?}",
        started.elapsed()
    );
    let msg = err.to_string();
    assert!(msg.contains("apiKeyHelper"));
    assert!(msg.contains("timeout"));
}
