use super::*;

#[test]
fn subscription_inactive_by_default() {
    // AC-079-01：環境變數未設定時視為未訂閱。
    unsafe { std::env::remove_var("OMMD_CLAUDE_SUBSCRIPTION_ACTIVE"); }
    assert!(!subscription_active());
}

#[test]
fn subscription_active_with_env() {
    // AC-079-02：設定環境變數後視為訂閱中。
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
    assert_eq!(path.file_name().unwrap(), ".setup-token.json");
    assert!(path
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        == ".ommd");
}
