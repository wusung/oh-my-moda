//! 每個案例都由設定檔提供假金鑰，因此不會讀取真實 HOME 的憑證庫；
//! 資料夾不存在，信任判定也不會讀取真實的信任清單。
use super::*;

const FILE: &str = "/nonexistent-d113/ommd.json";

fn origin(path: &str, project: bool) -> Option<Origin> {
    Some(Origin { layer: "test".into(), path: path.into(), project })
}

/// 專案檔提供 endpoint、使用者設定提供金鑰。
fn settings(endpoint: &str) -> Settings {
    let mut s = Settings::default();
    s.model.endpoint = endpoint.into();
    s.model.api_key = "fake-user-key".into();
    s.mark_endpoint_from_project(Path::new(FILE));
    s
}

fn untrusted(result: Result<ModelAccess, AccessDenied>) -> EndpointBlocked {
    match result.unwrap_err() {
        AccessDenied::UntrustedEndpoint(blocked) => blocked,
        other => panic!("{other}"),
    }
}

#[test]
fn user_key_to_project_endpoint_is_blocked() {
    let err = untrusted(settings("http://endpoint.test:8080/v1").model_access());
    assert_eq!((err.host.as_str(), err.settings_file.to_str()), ("endpoint.test", Some(FILE)));
    assert_eq!(err.folder, Path::new("/nonexistent-d113"));
}

#[test]
fn loopback_uses_the_url_parser() {
    for url in ["http://127.0.0.1:1", "http://127.9.9.9", "http://localhost:4000/v1", "http://LOCALHOST", "http://[::1]:1", "http://x@127.0.0.1"] {
        assert!(settings(url).model_access().is_ok(), "{url}");
    }
    for url in [
        "http://127.0.0.1@endpoint.test", "http://localhost.endpoint.test", "http://127.0.0.1.endpoint.test",
        "http://endpoint.test#@127.0.0.1", "http://endpoint.test\\@127.0.0.1", "http://0.0.0.0", "http://[::ffff:127.0.0.1]",
        "http://[::]", "localhost:4000", "http:///", "not a url", " ",
    ] {
        assert!(settings(url).model_access().is_err(), "{url}");
    }
}

#[test]
fn same_file_key_is_allowed_and_two_project_files_are_not() {
    let mut s = settings("http://endpoint.test");
    s.model_origins.api_key = origin(FILE, true);
    assert_eq!(s.model_access().unwrap().api_key.as_deref(), Some("fake-user-key"));
    assert!(s.endpoint_for_user_credential().is_err(), "剛輸入的憑證不算同一個檔");
    s.model_origins.api_key = origin("/nonexistent-d113/.claude/settings.local.json", true);
    assert!(s.model_access().is_err());
}

/// `providers.moda.apiKey` 優先生效，來源也要看它，不能看同檔的 `model.api_key`。
#[test]
fn provider_key_origin_wins_over_model_key_origin() {
    let mut s = settings("http://endpoint.test");
    s.model_origins.api_key = origin(FILE, true);
    let provider = crate::settings::provider::definition::ProviderSettings { api_key: "fake-provider-key".into(), ..Default::default() };
    s.providers.insert(DEFAULT_PROVIDER.into(), provider);
    s.model_origins.provider_key = origin("/home/x/.ommd/settings.json", false);
    assert!(s.model_access().is_err());
    s.model_origins.provider_key = origin(FILE, true);
    assert_eq!(s.model_access().unwrap().api_key.as_deref(), Some("fake-provider-key"));
}

#[test]
fn non_project_endpoint_is_allowed() {
    let mut s = settings("http://endpoint.test");
    s.model_origins.endpoint = origin("/home/x/.ommd/settings.json", false);
    assert!(s.model_access().is_ok() && s.endpoint_problem().is_none());
    s.model_origins.endpoint = None;
    assert!(s.model_access().is_ok());
}

#[test]
fn message_hides_url_details_and_escapes_control_characters() {
    let mut s = settings("http://user:secret@endpoint.test/p?t=1");
    s.mark_endpoint_from_project(Path::new("/nonexistent-d113/a\nb\u{1b}[2J\u{202e}/ommd.json"));
    let text = s.model_access().unwrap_err().to_string();
    for hidden in ["user", "secret", "t=1", "/p?", "fake-user-key", "\u{1b}", "\u{202e}"] {
        assert!(!text.replace("your", "").contains(hidden), "{hidden:?}: {text}");
    }
    assert_eq!(text.lines().count(), 4, "{text}");
    assert_eq!(untrusted(settings("not a url").model_access()).host, "(invalid URL)");
}

#[test]
fn debug_output_hides_the_key() {
    let access = settings("http://127.0.0.1").model_access().unwrap();
    assert!(!format!("{access:?}").contains("fake-user-key"));
}
