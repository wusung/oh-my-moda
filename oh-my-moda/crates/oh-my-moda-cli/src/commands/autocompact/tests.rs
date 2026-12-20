//! Unit tests for `ommd autocompact` (REQ-094).

use super::*;
use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

/// 每次呼叫都回傳不同的暫存檔路徑，避免平行執行時複用同一執行緒 ID 而造成
/// 檔案被其他測試覆寫或殘留舊內容。
static TEST_FILE_INDEX: AtomicU64 = AtomicU64::new(0);

fn test_path() -> PathBuf {
    let n = TEST_FILE_INDEX.fetch_add(1, Ordering::Relaxed);
    let id = format!("{:?}", std::thread::current().id());
    let pid = std::process::id();
    std::env::temp_dir().join(format!("ommd-autocompact-test-{pid}-{id}-{n}.json"))
}

/// 清除可能干擾 `show_window` 的環境變數，確保測試不受 CI / 外部
/// `CLAUDE_CODE_AUTOCOMPACT_WINDOW` 設定影響（effective_window 會優先讀取此變數）。
fn clear_autocompact_env() {
    // SAFETY: 環境變數操作在單執行緒測試中安全；僅移除本測試模組關心的單一變數。
    unsafe { let _ = std::env::remove_var("CLAUDE_CODE_AUTOCOMPACT_WINDOW"); }
}

fn read_auto_compact_window(path: &Path) -> Option<String> {
    let root: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    root.get("autoCompactWindow")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

#[test]
fn parse_window_auto() {
    assert_eq!(parse_window("auto"), Ok(Window::Default));
    assert_eq!(parse_window("Auto"), Ok(Window::Default));
    assert_eq!(parse_window("AUTO"), Ok(Window::Default));
}

#[test]
fn parse_window_disabled() {
    assert_eq!(parse_window("0"), Ok(Window::Disabled));
    assert_eq!(parse_window(" 0 "), Ok(Window::Disabled));
    assert_eq!(parse_window("0%"), Ok(Window::Disabled));
}

#[test]
fn parse_window_percent() {
    assert_eq!(parse_window("50%"), Ok(Window::Percent(50)));
    assert_eq!(parse_window("100%"), Ok(Window::Percent(100)));
    assert_eq!(parse_window(" 5 % "), Ok(Window::Percent(5)));
}

#[test]
fn parse_window_tokens() {
    assert_eq!(parse_window("100000"), Ok(Window::Tokens(100_000)));
    assert_eq!(parse_window("500k"), Ok(Window::Tokens(500_000)));
    assert_eq!(parse_window("500K"), Ok(Window::Tokens(500_000)));
}

#[test]
fn parse_window_invalid() {
    for bad in ["abc", "101%", "-5", "+5", "tokens:500", "1k2", "%", "k", "k5", " ", ""] {
        assert!(parse_window(bad).is_err(), "'{bad}' 應被視為不合法");
    }
}

#[test]
fn set_percent_writes_settings() {
    let path = test_path();
    // 重寫一次含 context 與 model 的完整檔
    let mut model = Map::new();
    model.insert("name".to_string(), Value::String("ommd-test".to_string()));
    let mut root = Map::new();
    root.insert("autoCompactWindow".to_string(), Value::String("disabled".to_string()));
    root.insert("model".to_string(), Value::Object(model));
    fs::write(
        &path,
        serde_json::to_string_pretty(&Value::Object(root)).unwrap(),
    )
    .unwrap();

    assert!(run_with_path(&path, Some("80%")).is_ok());
    assert_eq!(read_auto_compact_window(&path), Some("80%".to_string()));
    // 其他鍵不動
    let root: Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        root.get("model").and_then(|m| m.get("name")).and_then(|v| v.as_str()),
        Some("ommd-test")
    );

    // 不合法值報錯且不變更既有設定
    assert!(run_with_path(&path, Some("101%")).is_err());
    assert!(run_with_path(&path, Some("abc")).is_err());
    assert_eq!(read_auto_compact_window(&path), Some("80%".to_string()));

    // 0 關閉
    assert!(run_with_path(&path, Some("0")).is_ok());
    assert_eq!(read_auto_compact_window(&path), Some("0".to_string()));

    // auto 還原預設（移除鍵）
    assert!(run_with_path(&path, Some("auto")).is_ok());
    assert_eq!(read_auto_compact_window(&path), None);

    // 顯示模式不寫檔
    assert!(run_with_path(&path, None).is_ok());
    assert_eq!(read_auto_compact_window(&path), None);

    let _ = fs::remove_file(&path);
}

#[test]
fn show_window_reads_top_level_settings() {
    // AC-094-05：頂層 autoCompactWindow 可被顯示為目前值。
    clear_autocompact_env();
    let path = test_path();
    fs::write(&path, r#"{"autoCompactWindow":"25%"}"#).unwrap();
    assert!(run_with_path(&path, None).is_ok());
    let _ = fs::remove_file(&path);
}

#[test]
fn show_window_default_when_no_settings() {
    clear_autocompact_env();
    let path = test_path();
    fs::write(&path, "{}").unwrap();
    assert!(run_with_path(&path, None).is_ok());
    let _ = fs::remove_file(&path);
}
