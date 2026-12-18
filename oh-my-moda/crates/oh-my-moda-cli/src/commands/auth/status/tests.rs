use super::*;
use oh_my_moda_agent::auth::{Credential, CredentialMethod};
use oh_my_moda_config::settings::{ModelSettings, Settings};
use std::path::Path;

/// 測試用環境變數（與 resolve_auth_source ENV_VARS 一致）。
const ENV_VARS: &[&str] = &["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY"];

/// 進程層級的環境變數互斥（見 agent/auth/tests.rs 的說明：序列化整個
/// 「設定→組裝摘要→移除」臨界區，避免多執行緒測試競爭）。
static ENV_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn with_envs(pairs: &[(&str, &str)], f: impl FnOnce() -> StatusSummary) -> StatusSummary {
    let _guard = ENV_GUARD.lock().unwrap();
    for v in ENV_VARS {
        let _ = unsafe { std::env::remove_var(v) };
    }
    for (k, val) in pairs {
        unsafe { std::env::set_var(k, val) };
    }
    let result = f();
    for (k, _) in pairs {
        let _ = unsafe { std::env::remove_var(k) };
    }
    result
}

fn test_settings() -> Settings {
    Settings {
        model: ModelSettings {
            name: "moda".to_string(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn test_credential(provider: &str, method: CredentialMethod) -> Credential {
    Credential {
        provider: provider.to_string(),
        method,
        account: None,
        expires_at: None,
        created_at: "2026-12-17T00:00:00Z".to_string(),
        value: "secret".to_string(),
    }
}

#[test]
fn status_not_logged_in_when_no_source() {
    let summary = with_envs(&[], || build_status_report(&test_settings(), &[], "moda", None));
    assert!(!summary.logged_in);
    assert_eq!(summary.active_provider, "moda");
    assert_eq!(summary.method, "none");
    assert_eq!(summary.source, "none");
    assert!(summary.credentials.is_empty());
}

#[test]
fn status_env_source() {
    let summary = with_envs(&[("OMMD_API_KEY", "sk-env")], || {
        build_status_report(&test_settings(), &[], "moda", None)
    });
    assert!(summary.logged_in);
    assert_eq!(summary.active_provider, "moda");
    assert_eq!(summary.method, "api-key");
    assert_eq!(summary.source, "env:OMMD_API_KEY");
}

#[test]
fn status_credential_store_source_beats_env() {
    let summary = with_envs(&[("OMMD_API_KEY", "sk-env")], || {
        build_status_report(
            &test_settings(),
            &[test_credential("moda", CredentialMethod::ApiKey)],
            "moda",
            None,
        )
    });
    assert!(summary.logged_in);
    assert_eq!(summary.method, "api-key");
    assert_eq!(summary.source, "credential-store");
    assert_eq!(summary.credentials.len(), 1);
    assert_eq!(summary.credentials[0].provider, "moda");
    // 非機密檢視不洩漏密鑰值
    assert!(!summary.credentials.iter().any(|c| {
        serde_json::to_string(c).unwrap().contains("secret")
    }));
}

#[test]
fn status_config_source_wins_over_store() {
    let mut s = test_settings();
    s.model.api_key = "sk-cfg".to_string();
    let summary = build_status_report(
        &s,
        &[test_credential("moda", CredentialMethod::ApiKey)],
        "moda",
        Some(Path::new("/home/user/.ommd/settings.json")),
    );
    assert!(summary.logged_in);
    assert_eq!(summary.source, "config:/home/user/.ommd/settings.json");
    assert_eq!(summary.method, "api-key");
}

#[test]
fn status_store_oauth_beats_env() {
    let summary = with_envs(&[("OMMD_API_KEY", "sk-env")], || {
        build_status_report(
            &test_settings(),
            &[test_credential("moda", CredentialMethod::OAuth)],
            "moda",
            None,
        )
    });
    assert!(summary.logged_in);
    assert_eq!(summary.method, "oauth");
    assert_eq!(summary.source, "credential-store");
}

#[test]
fn status_logged_in_when_any_credential_exists() {
    // logged_in 以憑證庫是否有任何憑證為準（FR-221-08）：憑證 provider 與 active_provider
    // 名稱不同仍視為已登入；active provider 的來源/方法仍由 resolve_auth_source 決定
    //（此處無匹配來源，故 method/source 為 none）。
    let summary = with_envs(&[], || {
        build_status_report(
            &test_settings(),
            &[test_credential("other", CredentialMethod::ApiKey)],
            "moda",
            None,
        )
    });
    assert!(summary.logged_in);
    assert_eq!(summary.method, "none");
    assert_eq!(summary.source, "none");
    // credentials 陣列仍完整列出（非機密）
    assert_eq!(summary.credentials.len(), 1);
}
