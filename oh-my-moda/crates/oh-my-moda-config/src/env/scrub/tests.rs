//! 單元測試：`classify` 的名稱／值判斷（純函式，不改行程環境）。

use super::{classify, Action, VAR};

#[test]
fn sensitive_names_are_removed() {
    for name in [
        "NPM_TOKEN", "DB_PASSWORD", "ANTHROPIC_API_KEY", "ANTHROPIC_CUSTOM_HEADERS", "OMMD_API_KEY",
        "OMMD_CUSTOM_HEADERS", "AWS_ACCESS_KEY_ID", "AWS_SESSION_TOKEN",
        "GOOGLE_APPLICATION_CREDENTIALS", "SSH_AUTH_SOCK", "KUBECONFIG", "CLAUDE_CONFIG_DIR",
        "FOO_TOKEN", "TOKEN", "TOKEN_ABC", "ABC_KEY", "KEY_XYZ", "MYAPIKEY", "MY_SECRET",
        "SECRET_FOO", "PASSWORD", "X_PASSWD", "MYPASS", "ENCRYPT_PASSPHRASE", "PRIVATE_KEY_X",
        "CREDENTIALS_X", "AUTH_TOKEN", "COOKIE_SESS", "PAT_X", "DSN_X",
        // FR-409-02：OMMD_* 別名與其對應名稱同樣處理。
        "OMMD_ANTHROPIC_API_KEY", "OMMD_AWS_ACCESS_KEY_ID",
    ] {
        assert_eq!(classify(name, "whatever"), Action::Remove, "應移除 {name}");
    }
}

#[test]
fn kept_names() {
    for name in [
        "FOO_TOKENS", "MAX_THINKING_TOKENS", "PWD_X", "AUTHOR", "FOO_SESSION",
        "GITHUB_TOKEN", "GH_TOKEN", "HTTP_PROXY", "HTTPS_PROXY", "GIT_CONFIG_COUNT",
        "MY_PLAIN", "PATH", "HOME", "OMMD_BASE_URL", "CLAUDE_CODE_SUBPROCESS_ENV_SCRUB",
    ] {
        assert_eq!(classify(name, "value"), Action::Keep, "應保留 {name}");
    }
}

#[test]
fn proxy_with_credentials_still_kept() {
    assert_eq!(
        classify("HTTP_PROXY", "http://user:pass@proxy.example.com:3128"),
        Action::Keep,
    );
    assert_eq!(
        classify("HTTPS_PROXY", "https://user:pass@proxy.example.com:3128"),
        Action::Keep,
    );
}

#[test]
fn pip_index_url_strips_userinfo() {
    assert_eq!(
        classify("PIP_INDEX_URL", "https://user:pass@pypi.example.com/simple"),
        Action::Set("https://pypi.example.com/simple".to_string()),
    );
    assert_eq!(
        classify("NPM_CONFIG_REGISTRY", "https://user:pass@npm.example.com/"),
        Action::Set("https://npm.example.com/".to_string()),
    );
    assert_eq!(
        classify("PIP_INDEX_URL", "https://pypi.example.com/simple"),
        Action::Keep,
    );
}

#[test]
fn https_u_at_host_kept_but_userpw_at_removed() {
    assert_eq!(classify("HOOK_URL", "https://u@host"), Action::Keep);
    assert_eq!(
        classify("DATABASE_URL", "postgres://user:notreal@host/db"),
        Action::Remove,
    );
    assert_eq!(
        classify("WEBHOOK", "https://hooks.example.com/cb?token=xyz"),
        Action::Remove,
    );
    assert_eq!(classify("API_TOKEN", "fake-token"), Action::Remove);
    assert_eq!(classify("SECRET_VALUE", "fake-secret"), Action::Remove);
    assert_eq!(classify("RAW", "Bearer fake.jwt.shape"), Action::Keep);
}

#[test]
fn jwt_shape_value_is_removed() {
    // 三段 base64url 形狀（明顯假值），觸發 JWT 判斷而移除。
    assert_eq!(classify("FOO", "a.b.c"), Action::Remove);
    assert_eq!(classify("BAR", "deadbeef.cafebab0.00112233"), Action::Remove);
}

#[test]
fn enabled_switch() {
    let key = VAR;
    let previous = std::env::var(key).ok();
    unsafe { std::env::set_var(key, "1") };
    assert!(super::enabled());
    unsafe { std::env::set_var(key, "true") };
    assert!(super::enabled());
    unsafe { std::env::set_var(key, "0") };
    assert!(!super::enabled());
    unsafe { std::env::remove_var(key) };
    if let Some(v) = previous.as_deref() {
        unsafe { std::env::set_var(key, v) };
    }
    assert_eq!(std::env::var(key).ok(), previous.as_deref().map(str::to_string));
}
