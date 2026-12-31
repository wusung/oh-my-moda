use super::*;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

const FIXTURE: &str = include_str!("../../../../tests/fixtures/sa366/id_tokens.json");

fn fx() -> Value {
    serde_json::from_str(FIXTURE).expect("測試夾具必須是合法 JSON")
}

pub(in crate::auth::chatgpt) fn jwks() -> Value {
    fx()["jwks"].clone()
}

/// 夾具把 token 分三段存放，避免憑證掃描誤判。
pub(in crate::auth::chatgpt) fn token(name: &str) -> String {
    let segments: Vec<String> = serde_json::from_value(fx()[name].clone()).expect(name);
    segments.join(".")
}

fn expected() -> Expected<'static> {
    Expected {
        client_id: "oaiapp_test",
        nonce: "nonce-test",
        now: 1790000000,
    }
}

#[test]
fn valid_token_passes() {
    let identity = verify(&token("valid"), &jwks(), &expected()).expect("valid 應通過");
    assert_eq!(identity.subject, "user-test-1");
    assert_eq!(identity.email.as_deref(), Some("user@example.com"));
}

#[test]
fn aud_array_passes() {
    let identity = verify(&token("aud_array"), &jwks(), &expected()).expect("aud_array 應通過");
    assert_eq!(identity.subject, "user-test-1");
    assert_eq!(identity.email.as_deref(), Some("user@example.com"));
}

#[test]
fn no_email_passes() {
    let identity = verify(&token("no_email"), &jwks(), &expected()).expect("no_email 應通過");
    assert_eq!(identity.subject, "user-test-1");
    assert!(identity.email.is_none());
}

#[test]
fn aud_two_rejects() {
    let err = verify(&token("aud_two"), &jwks(), &expected()).unwrap_err();
    assert!(matches!(err, IdTokenError::InvalidAudience), "{err:?}");
}

#[test]
fn no_sub_rejects() {
    let err = verify(&token("no_sub"), &jwks(), &expected()).unwrap_err();
    assert!(matches!(err, IdTokenError::MissingSubject), "{err:?}");
}

#[test]
fn alg_none_rejects() {
    let err = verify(&token("alg_none"), &jwks(), &expected()).unwrap_err();
    assert!(matches!(err, IdTokenError::UnsupportedAlgorithm), "{err:?}");
}

#[test]
fn unknown_kid_rejects() {
    let err = verify(&token("unknown_kid"), &jwks(), &expected()).unwrap_err();
    assert!(matches!(err, IdTokenError::KeyNotFound), "{err:?}");
}

#[test]
fn wrong_client_id_rejects() {
    let err = verify(
        &token("valid"),
        &jwks(),
        &Expected { client_id: "other-client", ..expected() },
    )
    .unwrap_err();
    assert!(matches!(err, IdTokenError::InvalidAudience), "{err:?}");
}

#[test]
fn wrong_nonce_rejects() {
    let err = verify(
        &token("valid"),
        &jwks(),
        &Expected { nonce: "other-nonce", ..expected() },
    )
    .unwrap_err();
    assert!(matches!(err, IdTokenError::InvalidNonce), "{err:?}");
}

#[test]
fn exp_plus_59_passes_exp_plus_60_rejects() {
    let exp = 1790003600;
    verify(&token("valid"), &jwks(), &Expected { now: exp + 59, ..expected() }).expect("exp+59 應通過");
    let err = verify(&token("valid"), &jwks(), &Expected { now: exp + 60, ..expected() }).unwrap_err();
    assert!(matches!(err, IdTokenError::TokenExpired), "{err:?}");
}

#[test]
fn tampered_payload_is_signature_invalid() {
    let raw = token("valid");
    let mut segments: Vec<&str> = raw.split('.').collect();
    let tampered: Value = serde_json::json!({"sub": "tampered-user", "aud": "oaiapp_test"});
    let tampered_encoded = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&tampered).unwrap().as_slice());
    segments[1] = &tampered_encoded;
    let token = format!("{}.{}.{}", segments[0], segments[1], segments[2]);
    let err = verify(&token, &jwks(), &expected()).unwrap_err();
    assert!(matches!(err, IdTokenError::SignatureInvalid), "{err:?}");
}

#[test]
fn two_or_four_segments_is_invalid_format() {
    let err = verify("header.payload", &jwks(), &expected()).unwrap_err();
    assert!(matches!(err, IdTokenError::InvalidFormat), "{err:?}");
    let err = verify("a.b.c.d", &jwks(), &expected()).unwrap_err();
    assert!(matches!(err, IdTokenError::InvalidFormat), "{err:?}");
}
