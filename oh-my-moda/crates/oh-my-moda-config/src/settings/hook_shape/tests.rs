use super::*;
use serde_json::json;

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
