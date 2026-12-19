use super::*;

/// `subscription_active()` 與 `load_setup_token()`/`default_setup_token_path()`
/// 皆讀取處理序環境變數（HOME / OMMD_CLAUDE_SUBSCRIPTION_ACTIVE）；cargo
/// 測試以多執行緒跑同一二進位檔的測試，set_var/remove_var 會互相競爭，
/// 故以進程層級互斥序列化本檔所有動態環境變數的測試（僅序列化，不
/// 改動任何測試邏輯）。
static SUB_ENV_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn subscription_inactive_by_default() {
    // AC-079-01：環境變數未設定時視為未訂閱。
    let _guard = SUB_ENV_GUARD.lock().unwrap();
    unsafe { std::env::remove_var("OMMD_CLAUDE_SUBSCRIPTION_ACTIVE"); }
    assert!(!subscription_active());
}

#[test]
fn subscription_active_with_env() {
    // AC-079-02：設定環境變數後視為訂閱中。
    let _guard = SUB_ENV_GUARD.lock().unwrap();
    unsafe { std::env::set_var("OMMD_CLAUDE_SUBSCRIPTION_ACTIVE", "1"); }
    assert!(subscription_active());
    unsafe { std::env::remove_var("OMMD_CLAUDE_SUBSCRIPTION_ACTIVE"); }
}

#[test]
fn generate_token_is_64_hex_chars() {
    // NFR-079-02：token 以安全亂數產生，32 bytes = 64 hex 字元。
    let token = generate_token();
    assert_eq!(token.len(), 64);
    assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn generate_token_is_unpredictable() {
    let t1 = generate_token();
    let t2 = generate_token();
    assert_ne!(t1, t2);
}

#[test]
fn default_setup_token_path_is_under_ommd() {
    // FR-079-02：與 auth login 的 credentials 檔分離。
    let path = default_setup_token_path().expect("home dir should exist");
    assert_eq!(path.file_name().unwrap(), "token.json");
    assert!(path
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        == ".ommd");
}

#[test]
fn load_setup_token_missing_when_no_file() {
    // 無儲存檔時 load_setup_token 必須回傳 None，不得報錯。
    let _guard = SUB_ENV_GUARD.lock().unwrap();
    let dir = tempfile::tempdir().expect("建立臨時目錄");
    unsafe { std::env::set_var("HOME", dir.path()); }
    assert!(load_setup_token().is_none());
    unsafe { std::env::remove_var("HOME"); }
}

#[test]
fn load_setup_token_returns_stored_token() {
    // 有效儲存檔時必須讀回 token，且不洩漏至日誌（此處僅斷言回傳值）。
    let _guard = SUB_ENV_GUARD.lock().unwrap();
    let dir = tempfile::tempdir().expect("建立臨時目錄");
    unsafe { std::env::set_var("HOME", dir.path()); }
    let path = dir.path().join(".ommd").join("token.json");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(
        &path,
        r#"{"version":1,"token":"test-setup-token-value-not-a-secret","created_at":"2026-12-17T00:00:00+00:00"}"#,
    )
    .expect("寫入 setup-token 檔");
    assert_eq!(
        load_setup_token(),
        Some("test-setup-token-value-not-a-secret".to_string())
    );
    unsafe { std::env::remove_var("HOME"); }
}

#[test]
fn remove_setup_token_file_removes_existing_file() {
    // FR-079-05：auth logout 不給 provider 時併同移除長效 token 檔。
    let _guard = SUB_ENV_GUARD.lock().unwrap();
    let dir = tempfile::tempdir().expect("建立臨時目錄");
    unsafe { std::env::set_var("HOME", dir.path()); }
    let path = dir.path().join(".ommd").join("token.json");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(
        &path,
        r#"{"version":1,"token":"abcd","created_at":"2026-01-01T00:00:00+00:00"}"#,
    )
    .expect("寫入 setup-token 檔");
    assert_eq!(remove_setup_token_file(), 1);
    assert!(!path.exists());
    unsafe { std::env::remove_var("HOME"); }
}

#[test]
fn remove_setup_token_file_missing_is_idempotent() {
    // 已登出狀態下重複登出：檔案不存在視為已撤銷，回傳 0，不報錯（FR-221-05 冪等）。
    let _guard = SUB_ENV_GUARD.lock().unwrap();
    let dir = tempfile::tempdir().expect("建立臨時目錄");
    unsafe { std::env::set_var("HOME", dir.path()); }
    assert_eq!(remove_setup_token_file(), 0);
    unsafe { std::env::remove_var("HOME"); }
}
