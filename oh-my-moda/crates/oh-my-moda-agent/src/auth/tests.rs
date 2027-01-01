use super::{active_provider, resolve_auth_source, AuthSource, Credential, CredentialMethod};
use oh_my_moda_config::settings::{ModelSettings, Settings};
use std::path::Path;

/// 測試用三層環境變數（與 resolve_auth_source ENV_VARS 一致）。
const ENV_VARS: &[&str] = &["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY"];

/// 進程層級的環境變數互斥：std::env::set_var/remove_var 不是執行緒安全的，
/// 而 cargo 測試預設以多執行緒跑同一二進位檔的測試，必須序列化整個
/// 「設定→解析→移除」臨界區，否則測試間會競爭導致斷言失敗。
static ENV_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 以互斥序列化後，暫時設定環境變數並執行 f，結束後移除之（即使 f
/// panic，互斥守衛也會在解繞時釋放；殘留變數會在下一個測試開頭清
/// 除）。
fn with_envs(pairs: &[(&str, &str)], f: impl FnOnce() -> AuthSource) -> AuthSource {
    let _guard = ENV_GUARD.lock().unwrap();
    for v in ENV_VARS {
        let _ = unsafe { std::env::remove_var(v) };
    }
    // 亦移除舊名後備（ANTHROPIC_AUTH_TOKEN / ANTHROPIC_API_KEY），避免外部
    // 環境（如本會話的 Claude CLI token）污染假設乾淨 env 的測試。
    for v in &["ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY"] {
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

fn test_settings() -> Settings {
    Settings {
        model: ModelSettings {
            name: "moda".to_string(),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn active_provider_is_provider_id_not_model_name() {
    // FR-221-06：activeProvider 為 provider id，不是模型名。
    let mut s = test_settings();
    s.model.name = "nim/some-model".to_string();
    assert_eq!(active_provider(&s), "moda");
}

#[test]
fn resolve_auth_source_providers_api_key_beats_store_and_env() {
    // AC-221-04(b)：settings `providers.moda.apiKey` 為第 1 層，source 以 config: 開頭。
    let mut s = test_settings();
    s.providers.insert(
        "moda".to_string(),
        oh_my_moda_config::credentials::ProviderSettings { api_key: "sk-cfg".to_string(), ..Default::default() },
    );
    let source = with_envs(&[("OMMD_API_KEY", "sk-env")], || {
        resolve_auth_source(
            &s,
            &[test_credential("moda", CredentialMethod::ApiKey)],
            "moda",
            Some(Path::new(".claude/settings.json")),
        )
    });
    assert_eq!(source.source_str(), "config:.claude/settings.json");
}

#[test]
fn resolve_auth_source_none_when_no_source() {
    let source = with_envs(&[], || resolve_auth_source(&test_settings(), &[], "moda", None));
    assert_eq!(source, AuthSource::None);
    assert!(!source.logged_in());
    assert_eq!(source.method().as_str(), "none");
    assert_eq!(source.source_str(), "none");
}

#[test]
fn resolve_auth_source_env_api_key() {
    let source = with_envs(&[("OMMD_API_KEY", "sk-env")], || {
        resolve_auth_source(&test_settings(), &[], "moda", None)
    });
    assert_eq!(
        source,
        AuthSource::Env {
            var: "OMMD_API_KEY".to_string(),
            method: CredentialMethod::ApiKey
        }
    );
    assert!(source.logged_in());
}

#[test]
fn resolve_auth_source_env_var_order() {
    let source = with_envs(
        &[("OMMD_AUTH_TOKEN", "tok"), ("OMMD_API_KEY", "sk")],
        || resolve_auth_source(&test_settings(), &[], "moda", None),
    );
    assert_eq!(
        source,
        AuthSource::Env {
            var: "OMMD_AUTH_TOKEN".to_string(),
            method: CredentialMethod::ApiKey
        }
    );
}

#[test]
fn resolve_auth_source_store_api_key_beats_env() {
    let source = with_envs(&[("OMMD_API_KEY", "sk-env")], || {
        resolve_auth_source(
            &test_settings(),
            &[test_credential("moda", CredentialMethod::ApiKey)],
            "moda",
            None,
        )
    });
    assert_eq!(
        source,
        AuthSource::CredentialStore {
            method: CredentialMethod::ApiKey
        }
    );
    assert!(source.logged_in());
}

#[test]
fn resolve_auth_source_store_oauth_beats_env_and_apikey() {
    let source = with_envs(&[("OMMD_API_KEY", "sk-env")], || {
        resolve_auth_source(
            &test_settings(),
            &[test_credential("moda", CredentialMethod::OAuth)],
            "moda",
            None,
        )
    });
    assert_eq!(
        source,
        AuthSource::CredentialStore {
            method: CredentialMethod::OAuth
        }
    );
}

#[test]
fn resolve_auth_source_config_beats_store() {
    let mut s = test_settings();
    s.model.api_key = "sk-cfg".to_string();
    let source = resolve_auth_source(
        &s,
        &[test_credential("moda", CredentialMethod::ApiKey)],
        "moda",
        Some(Path::new("/home/user/.ommd/settings.json")),
    );
    assert!(matches!(
        source,
        AuthSource::Config {
            ref path,
            ..
        } if path == "/home/user/.ommd/settings.json"
    ));
    assert!(source.logged_in());
}

#[test]
fn resolve_auth_source_ignores_other_providers() {
    let source = with_envs(&[], || {
        resolve_auth_source(
            &test_settings(),
            &[test_credential("other", CredentialMethod::ApiKey)],
            "moda",
            None,
        )
    });
    assert_eq!(source, AuthSource::None);
    assert!(!source.logged_in());
}

#[test]
fn legacy_store_is_migrated_with_tight_permissions() {
    // FR-221-09：舊 `~/.moda/auth.json` 搬到 `~/.ommd/.credentials.json`（0600／0700），舊檔移除。
    use crate::auth::store::{migrate_legacy_store, CredentialStore, JsonCredentialStore};
    let home = tempfile::tempdir().unwrap();
    let legacy = home.path().join(".moda").join("auth.json");
    let mut old = JsonCredentialStore::open(&legacy).unwrap();
    old.upsert(test_credential("moda", CredentialMethod::ApiKey)).unwrap();
    let path = home.path().join(".ommd").join(".credentials.json");
    assert!(migrate_legacy_store(&legacy, &path).unwrap());
    assert!(!legacy.exists());
    let migrated = JsonCredentialStore::open(&path).unwrap().list().unwrap();
    assert_eq!(migrated.len(), 1);
    assert_eq!(migrated[0].provider, "moda");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
    }
    // 新檔已存在時不再遷移。
    assert!(!migrate_legacy_store(&legacy, &path).unwrap());
}

/// D-375：既有憑證庫原地改寫（沙箱以掛載隱藏它，改名會卸除掛載）。
#[cfg(unix)]
#[test]
fn an_existing_store_is_rewritten_in_place() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".credentials.json");
    let seeded = r#"{"version":1,"credentials":[{"provider":"moda","method":"ApiKey","created_at":"2026-01-01T00:00:00Z","value":"fake"}]}"#;
    std::fs::write(&path, seeded).unwrap();
    let inode = std::fs::metadata(&path).unwrap().ino();
    let mut store = crate::auth::store::JsonCredentialStore::open(&path).unwrap();
    assert_eq!(crate::auth::store::CredentialStore::remove_provider(&mut store, "moda").unwrap(), 1);
    let meta = std::fs::metadata(&path).unwrap();
    assert_eq!((meta.ino(), meta.permissions().mode() & 0o777), (inode, 0o600));
    assert!(!std::fs::read_to_string(&path).unwrap().contains("fake"));
}
