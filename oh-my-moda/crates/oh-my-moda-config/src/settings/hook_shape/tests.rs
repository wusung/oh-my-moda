use super::*;
use serde_json::json;
use std::path::Path;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use tempfile::tempdir;

const SENTINEL: &str = "SENTINEL-127-VALUE";

/// 事件的值必須是陣列；非陣列回報型別，不回顯設定值。
#[test]
fn event_error_array_only() {
    assert_eq!(event_error(&json!([{"command": "x"}])), None);
    for bad in [json!("x"), json!({}), json!(5), json!(true)] {
        let got = event_error(&bad).unwrap();
        assert!(got.contains("必須是陣列"), "{bad}: {got}");
        assert!(!got.contains(SENTINEL), "{bad}: {got}");
        assert!(!got.contains(&bad.to_string()), "{bad}: {got}");
    }
    assert_eq!(
        event_error(&json!(SENTINEL)),
        Some("必須是陣列（得到 string）".to_string())
    );
}

/// 群組必須是物件，`hooks` 若存在必須是陣列；沒有 `hooks` 鍵也合法。
#[test]
fn group_error_shape() {
    assert_eq!(group_error(&json!({"matcher": "Bash"})), None);
    assert_eq!(group_error(&json!({"hooks": [{"command": "x"}]})), None);
    assert_eq!(group_error(&json!({"matcher": "x"})), None); // 沒有 hooks 鍵
    let got = group_error(&json!(5)).unwrap();
    assert!(got.contains("必須是物件"), "{got}");
    assert!(!got.contains(SENTINEL), "{got}");
    let got = group_error(&json!({"hooks": SENTINEL})).unwrap();
    assert!(got.contains("hooks 必須是陣列"), "{got}");
    assert!(!got.contains(SENTINEL), "{got}");
}

/// 單一 hook：合法與不合法欄位，原因不回顯設定值。
#[test]
fn hook_error_shape() {
    // 合法：省略 type
    assert_eq!(hook_error(&json!({"command": "x"})), None);
    // 合法：只有 url 的 http
    assert_eq!(
        hook_error(&json!({"type": "http", "url": "http://example.com"})),
        None
    );
    // 合法：command 空白但有 args
    assert_eq!(hook_error(&json!({"command": "", "args": ["a"]})), None);
    // 不合法：command 是數字
    assert_eq!(
        hook_error(&json!({"command": 5})),
        Some(("command", "必須是字串（得到 number）".to_string()))
    );
    // 不合法：命令型 hook 缺少 command
    assert_eq!(
        hook_error(&json!({"type": "command"})),
        Some(("command", "缺少這個欄位".to_string()))
    );
    // 不合法：command 空白且無 args
    assert_eq!(
        hook_error(&json!({"command": ""})),
        Some(("command", "不可空白".to_string()))
    );
    // 不合法：非物件，原因不回顯值
    let got = hook_error(&json!(SENTINEL)).unwrap();
    assert_eq!(got.0, "");
    assert!(got.1.contains("必須是物件"), "{got:?}");
    assert!(!got.1.contains(SENTINEL), "{got:?}");
}

/// 不存在、沒有執行權限、目錄皆警告；可執行不警告；訊息不含執行檔路徑與參數。
#[cfg(unix)]
#[test]
fn missing_programs_reports_missing_and_non_executable() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("no/such/x");
    let no_exec = dir.path().join("no_exec");
    fs::write(&no_exec, "x").unwrap();
    fs::set_permissions(&no_exec, PermissionsExt::from_mode(0o644)).unwrap();
    let is_dir = dir.path().join("subdir");
    fs::create_dir(&is_dir).unwrap();
    let exec_file = dir.path().join("exec");
    fs::write(&exec_file, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&exec_file, PermissionsExt::from_mode(0o755)).unwrap();

    let hooks: HooksSettings = serde_json::from_value(json!({
        "PreToolUse": [
            {"hooks": [{"command": missing.to_string_lossy()}]},
            {"hooks": [{"command": no_exec.to_string_lossy()}]},
            {"hooks": [{"command": is_dir.to_string_lossy()}]},
            {"hooks": [{"command": exec_file.to_string_lossy()}]},
            {"hooks": [{"command": missing.to_string_lossy(), "args": ["ARG-127"]}]}
        ]
    }))
    .unwrap();

    let got = missing_programs(dir.path(), &hooks);
    assert_eq!(got.len(), 4, "{got:?}");
    assert_eq!(
        got.iter().filter(|l| l.contains("找不到執行檔")).count(),
        2,
        "{got:?}"
    );
    assert_eq!(
        got.iter().filter(|l| l.contains("不是可執行的檔案")).count(),
        2,
        "{got:?}"
    );
    for line in &got {
        assert!(!line.contains(missing.to_string_lossy().as_ref()), "{line}");
        assert!(!line.contains(no_exec.to_string_lossy().as_ref()), "{line}");
        assert!(!line.contains(is_dir.to_string_lossy().as_ref()), "{line}");
        assert!(!line.contains(exec_file.to_string_lossy().as_ref()), "{line}");
        assert!(!line.contains("ARG-127"), "{line}");
    }
}

/// 相對路徑的設定檔，警告訊息要顯示完整路徑（以 `/` 開頭）。
#[test]
fn missing_programs_shows_absolute_path() {
    let hooks: HooksSettings = serde_json::from_value(json!({
        "PreToolUse": [{"hooks": [{"command": "/no/such/x"}]}]
    }))
    .unwrap();

    let got = missing_programs(Path::new("settings.json"), &hooks);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with('/'), "{got:?}");
    assert!(got[0].contains("找不到執行檔"), "{got:?}");
}

/// 有引號、`$`、`|`、`;`、`~`、相對路徑與純字串命令都不檢查。
#[test]
fn missing_programs_skips_unsafe_and_relative_commands() {
    let hooks: HooksSettings = serde_json::from_value(json!({
        "PreToolUse": [
            {"hooks": [{"command": "\"/no/such/x\" --flag"}]},
            {"hooks": [{"command": "cd /tmp && /no/such/x"}]},
            {"hooks": [{"command": "$HOME/x"}]},
            {"hooks": [{"command": "relative/x"}]},
            {"hooks": [{"command": "echo hi"}]}
        ]
    }))
    .unwrap();

    let got = missing_programs(Path::new("/x/settings.json"), &hooks);
    assert!(got.is_empty(), "{got:?}");
}
