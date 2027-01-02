//! SA-181：`apiKeyHelper` 整合測試（REQ-181）。用假值與本機 stub，不讀取真實金鑰。
//! 會改變目前目錄（temp 檔案），故在子行程中執行（見 isolated!）。

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use oh_my_moda_config::{ApiKeyHelper, HelperError};

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sa181-it-{:?}", std::thread::current().id()));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn counter_path(dir: &PathBuf) -> PathBuf {
    dir.join("counter")
}

fn helper_cmd(counter: &PathBuf) -> String {
    format!(r#"echo x >> "{}"; echo tok"#, counter.display())
}

#[test]
fn sa181_helper_cache_runs_once() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 60_000, Some("user"));
    assert_eq!(h.resolve("initial").unwrap().unwrap(), "tok");
    assert_eq!(h.resolve("ttl").unwrap().unwrap(), "tok");
    let n = fs::read_to_string(&counter).unwrap().chars().filter(|&c| c == 'x').count();
    assert_eq!(n, 1, "helper must run exactly once within TTL");
}

#[test]
fn sa181_helper_ttl_expired_reruns() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 1, Some("user")); // 1 ms TTL
    let _ = h.resolve("initial").unwrap();
    thread::sleep(Duration::from_millis(10));
    let _ = h.resolve("ttl").unwrap();
    let content = fs::read_to_string(&counter).unwrap_or_default();
    let n = content.chars().filter(|&c| c == 'x').count();
    assert_eq!(n, 2, "helper must re-run after TTL expired");
}

#[test]
fn sa181_helper_project_layer_not_run() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 60_000, Some("project"));
    assert_eq!(h.resolve("initial").unwrap(), None);
    assert!(!counter.exists(), "project-scoped helper must not run");
}

#[test]
fn sa181_helper_local_layer_not_run() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 60_000, Some("local"));
    assert_eq!(h.resolve("initial").unwrap(), None);
    assert!(!counter.exists(), "local-scoped helper must not run");
}

#[test]
fn sa181_helper_user_layer_runs() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 60_000, Some("user"));
    assert_eq!(h.resolve("initial").unwrap().unwrap(), "tok");
    assert!(counter.exists());
}

#[test]
fn sa181_helper_managed_layer_runs() {
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 60_000, Some("managed"));
    assert_eq!(h.resolve("initial").unwrap().unwrap(), "tok");
    assert!(counter.exists());
}

#[test]
fn sa181_helper_custom_layer_runs() {
    // OMMD_SETTINGS_FILE 層（custom）與 user 同樣受信任（FR-181-07）。
    let dir = temp_dir();
    let counter = counter_path(&dir);
    let _ = fs::remove_file(&counter);
    let h = ApiKeyHelper::new(Some(helper_cmd(&counter)), 60_000, Some("custom"));
    assert_eq!(h.resolve("initial").unwrap().unwrap(), "tok");
    assert!(counter.exists());
}

#[test]
fn sa181_helper_exit_failure() {
    let h = ApiKeyHelper::new(Some("sh -c 'exit 1'".to_string()), 60_000, Some("user"));
    let err = h.resolve("initial").unwrap_err();
    assert!(matches!(err, HelperError::Exit { .. }));
    assert!(err.to_string().contains("apiKeyHelper"));
}

#[test]
fn sa181_helper_empty_output() {
    let h = ApiKeyHelper::new(Some("sh -c 'printf \"\"'".to_string()), 60_000, Some("user"));
    let err = h.resolve("initial").unwrap_err();
    assert!(matches!(err, HelperError::Empty));
    assert!(err.to_string().contains("apiKeyHelper"));
}

#[test]
fn sa181_helper_unconfigured_returns_none() {
    let h = ApiKeyHelper::new(None, 60_000, Some("user"));
    assert_eq!(h.resolve("initial").unwrap(), None);
}
