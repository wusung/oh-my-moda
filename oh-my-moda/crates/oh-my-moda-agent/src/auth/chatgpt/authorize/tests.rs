use super::*;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::digest;
use url::Url;

const PORT: u16 = 1455;
const HOST_ID: &str = "urn:uuid:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";

fn returning() -> Returning<'static> {
    Returning {
        client_id: "oaiapp_test",
        id_token: Some("old.id.token.value"),
        email: Some("user@example.com"),
    }
}

fn callback_url(port: u16, pairs: &[(&str, &str)]) -> Url {
    Url::parse_with_params(&format!("http://127.0.0.1:{port}/auth/callback"), pairs).unwrap()
}

fn query_pairs(url: &Url) -> Vec<(String, String)> {
    url.query_pairs().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn pair_value(pairs: &[(String, String)], key: &str) -> &str {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .unwrap_or_else(|| panic!("找不到參數 {key}"))
}

fn has_param(pairs: &[(String, String)], key: &str) -> bool {
    pairs.iter().any(|(k, _)| k == key)
}

fn recompute_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest::digest(&digest::SHA256, verifier.as_bytes()).as_ref())
}

#[test]
fn first_time_authorize_url_contains_all_parameters() {
    let attempt = Attempt::new(PORT, None);
    let url = attempt.authorize_url(HOST_ID, None);
    let p = query_pairs(&url);

    assert_eq!(pair_value(&p, "client_id"), REGISTRATION_CLIENT);
    assert_eq!(pair_value(&p, "ext_agent_host_id"), HOST_ID);
    assert_eq!(pair_value(&p, "response_type"), "code");
    assert_eq!(pair_value(&p, "redirect_uri"), "http://127.0.0.1:1455/auth/callback");
    assert_eq!(pair_value(&p, "scope"), SCOPE);
    assert_eq!(pair_value(&p, "resource"), RESOURCE);
    assert_eq!(pair_value(&p, "state"), attempt.state);
    assert_eq!(pair_value(&p, "nonce"), attempt.nonce());
    assert_eq!(pair_value(&p, "code_challenge_method"), "S256");
    assert_eq!(pair_value(&p, "code_challenge"), recompute_challenge(attempt.verifier()));
    assert_eq!(pair_value(&p, "agent_name_hint"), "ommd");

    assert!(!has_param(&p, "id_token_hint"), "首次登入不得含 id_token_hint");
    assert!(!has_param(&p, "login_hint"), "首次登入不得含 login_hint");
}

#[test]
fn returning_authorize_url_reuses_client_id_without_agent_name_hint() {
    let attempt = Attempt::new(PORT, Some(&returning()));
    let url = attempt.authorize_url(HOST_ID, Some(&returning()));
    let p = query_pairs(&url);

    assert_eq!(pair_value(&p, "client_id"), "oaiapp_test");
    assert_eq!(pair_value(&p, "ext_agent_host_id"), HOST_ID);
    assert!(!has_param(&p, "agent_name_hint"), "再次登入不得含 agent_name_hint");
    assert_eq!(pair_value(&p, "id_token_hint"), "old.id.token.value");
    assert_eq!(pair_value(&p, "login_hint"), "user@example.com");
    assert_eq!(pair_value(&p, "code_challenge"), recompute_challenge(attempt.verifier()));
}

#[test]
fn two_attempts_use_different_random_values() {
    let a = Attempt::new(PORT, None);
    let b = Attempt::new(PORT, None);
    assert_ne!(a.state, b.state, "state 相同");
    assert_ne!(a.nonce(), b.nonce(), "nonce 相同");
    assert_ne!(a.verifier(), b.verifier(), "verifier 相同");
    assert_eq!(a.redirect_uri(), "http://127.0.0.1:1455/auth/callback");
}

#[test]
fn accept_bad_state_returns_state() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(PORT, &[("state", "tampered-state"), ("code", "abc")])).unwrap_err();
    assert!(matches!(err, CallbackError::State), "{err:?}");
}

#[test]
fn accept_state_error_before_access_denied() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(
        PORT,
        &[("state", "tampered-state"), ("error", "access_denied"), ("code", "abc")],
    ))
    .unwrap_err();
    assert!(matches!(err, CallbackError::State), "{err:?}");
}

#[test]
fn accept_access_denied() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(PORT, &[("state", &attempt.state), ("error", "access_denied")])).unwrap_err();
    assert!(matches!(err, CallbackError::Denied), "{err:?}");
}

#[test]
fn accept_provider_error_is_filtered_and_truncated() {
    let attempt = Attempt::new(PORT, None);
    let long = "x".repeat(500);
    let err = attempt.accept(&callback_url(PORT, &[("state", &attempt.state), ("error", &long)])).unwrap_err();
    match err {
        CallbackError::Provider(value) => {
            assert_eq!(value.len(), 200, "錯誤值應截到 200 字元，實際 {len}", len = value.len());
        }
        other => panic!("期待 Provider，得到 {other:?}"),
    }
}

#[test]
fn accept_missing_code() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(PORT, &[("state", &attempt.state)])).unwrap_err();
    assert!(matches!(err, CallbackError::MissingCode), "{err:?}");
}

#[test]
fn accept_empty_code() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(PORT, &[("state", &attempt.state), ("code", "")])).unwrap_err();
    assert!(matches!(err, CallbackError::MissingCode), "{err:?}");
}

#[test]
fn accept_first_time_missing_client_id() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(PORT, &[("state", &attempt.state), ("code", "abc")])).unwrap_err();
    assert!(matches!(err, CallbackError::MissingClientId), "{err:?}");
}

#[test]
fn accept_first_time_empty_client_id() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(
        PORT,
        &[("state", &attempt.state), ("code", "abc"), ("client_id", "")],
    ))
    .unwrap_err();
    assert!(matches!(err, CallbackError::MissingClientId), "{err:?}");
}

#[test]
fn accept_first_time_dynamic_client_id() {
    let attempt = Attempt::new(PORT, None);
    let err = attempt.accept(&callback_url(
        PORT,
        &[("state", &attempt.state), ("code", "abc"), ("client_id", REGISTRATION_CLIENT)],
    ))
    .unwrap_err();
    assert!(matches!(err, CallbackError::MissingClientId), "{err:?}");
}

#[test]
fn accept_first_time_success() {
    let attempt = Attempt::new(PORT, None);
    let grant = attempt
        .accept(&callback_url(
            PORT,
            &[
                ("state", &attempt.state),
                ("code", "auth-code-123"),
                ("client_id", "oaiapp_issued"),
            ],
        ))
        .unwrap();
    assert_eq!(grant.client_id, "oaiapp_issued");
    assert_eq!(grant.code, "auth-code-123");
}

#[test]
fn accept_returning_client_mismatch() {
    let attempt = Attempt::new(PORT, Some(&returning()));
    let err = attempt.accept(&callback_url(
        PORT,
        &[("state", &attempt.state), ("code", "abc"), ("client_id", "oaiapp_other")],
    ))
    .unwrap_err();
    assert!(matches!(err, CallbackError::ClientMismatch), "{err:?}");
}

#[test]
fn accept_returning_success_reuses_saved_client_id() {
    let attempt = Attempt::new(PORT, Some(&returning()));
    let grant = attempt.accept(&callback_url(PORT, &[("state", &attempt.state), ("code", "auth-code-456")])).unwrap();
    assert_eq!(grant.client_id, "oaiapp_test");
    assert_eq!(grant.code, "auth-code-456");
}

#[test]
fn attempt_and_grant_debug_do_not_leak_secrets() {
    let attempt = Attempt::new(PORT, None);
    let debug = format!("{attempt:?}");
    assert!(!debug.contains(&attempt.state), "state 洩漏：{debug}");
    assert!(!debug.contains(attempt.nonce()), "nonce 洩漏：{debug}");
    assert!(!debug.contains(attempt.verifier()), "verifier 洩漏：{debug}");

    let grant = Grant { client_id: "oaiapp_test".to_string(), code: "secret-auth-code-xyz".to_string() };
    let debug = format!("{grant:?}");
    assert!(!debug.contains("secret-auth-code-xyz"), "code 洩漏：{debug}");
}
