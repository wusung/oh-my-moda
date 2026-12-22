use super::*;

/// `load_setup_token()`/`default_setup_token_path()` 讀取處理序環境變數 HOME；cargo
/// 測試以多執行緒跑同一二進位檔的測試，set_var/remove_var 會互相競爭，
/// 故以進程層級互斥序列化本檔所有動態環境變數的測試（僅序列化，不
/// 改動任何測試邏輯）。
static SUB_ENV_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn parse_credential_trims_and_rejects_empty_or_multiline() {
    // FR-079-01：憑證由 stdin／互動輸入提供；去除前後空白，空白或多行視為無效。
    assert_eq!(parse_credential("  sk-moda-abc\n"), Some("sk-moda-abc".to_string()));
    assert_eq!(parse_credential(""), None);
    assert_eq!(parse_credential(" \n\t"), None);
    assert_eq!(parse_credential("a b"), None);
    assert_eq!(parse_credential("a\nb"), None);
}

#[test]
fn redact_hides_credential_in_messages() {
    // NFR-079-01：端點回應若回顯憑證，錯誤訊息須遮蔽。
    assert_eq!(redact("bad key sk-x here", "sk-x"), "bad key <redacted> here");
}

#[test]
fn save_credential_writes_0600_file() {
    // NFR-079-01／AC-079-02：檔案 0600、目錄 0700，檔內憑證與輸入一致。
    let dir = tempfile::tempdir().expect("建立臨時目錄");
    let path = dir.path().join(".ommd").join("token.json");
    save_credential(&path, "cred-value-not-a-secret").expect("寫入憑證檔");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let dmode = std::fs::metadata(path.parent().unwrap()).unwrap().permissions().mode() & 0o777;
        assert_eq!(dmode, 0o700);
    }
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(v["token"], "cred-value-not-a-secret");
}

#[test]
fn is_unauthorized_matches_http_401_only() {
    // FR-079-05：只有 401 才轉成「憑證已失效」訊息。
    let e401: anyhow::Error = oh_my_moda_model::HttpStatusError {
        host: "mock.local".into(),
        status: 401,
        snippet: String::new(), hints: Default::default(),
    }
    .into();
    let e500: anyhow::Error = oh_my_moda_model::HttpStatusError {
        host: "mock.local".into(),
        status: 500,
        snippet: String::new(), hints: Default::default(),
    }
    .into();
    assert!(is_unauthorized(&e401));
    assert!(!is_unauthorized(&e500));
    assert!(is_unauthorized(&anyhow::anyhow!("model endpoint h returned HTTP 401: x")));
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
