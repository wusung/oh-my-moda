use super::*;
use std::fs;
use std::path::PathBuf;

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sa181-{}", std::process::id()));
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
fn not_configured_returns_none() {
    let h = ApiKeyHelper::new(None, DEFAULT_TTL_MS, Some("user"));
    assert_eq!(h.resolve("initial").unwrap(), None);
}

#[test]
fn empty_command_returns_none() {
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
    let n = fs::read_to_string(&counter).unwrap().chars().count();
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
    let n = fs::read_to_string(&counter).unwrap().chars().count();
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
