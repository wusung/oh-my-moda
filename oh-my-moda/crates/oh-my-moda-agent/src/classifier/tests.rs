use super::*;
use oh_my_moda_model::error::HttpStatusError;
use serde_json::{json, Value};

#[test]
fn classify_error_http_404_is_model_not_found() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 404,
        snippet: "".to_string(),
    }
    .into();
    assert_eq!(classify_error(&err), ClassifierError::ModelNotFound);
}

#[test]
fn classify_error_http_5xx_is_service_unavailable() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 503,
        snippet: "".to_string(),
    }
    .into();
    assert_eq!(classify_error(&err), ClassifierError::ServiceUnavailable);
}

#[test]
fn classify_error_other_http_is_other() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 403,
        snippet: "".to_string(),
    }
    .into();
    assert!(matches!(classify_error(&err), ClassifierError::Other(_)));
}

#[test]
fn classify_error_non_http_is_other() {
    let err: anyhow::Error = anyhow::anyhow!("boom");
    assert!(matches!(classify_error(&err), ClassifierError::Other(_)));
}

#[test]
fn summarize_args_multibyte_does_not_panic() {
    let long = "あ".repeat(200);
    let args = Value::String(long.clone());
    let s = summarize_args(&args);
    // 以字元數計：最多 80 個字元摘要 + "&..." + 兩個引號
    assert!(s.chars().count() <= 86, "summary should be truncated, got {s}");
    assert!(!s.contains(&long[..]), "full 200-char input must not appear in summary");
}

#[test]
fn classify_text_allow_only() {
    assert_eq!(classify_text("allow"), Some(true));
    assert_eq!(classify_text("ALLOW"), Some(true));
    assert_eq!(classify_text("The action is allow."), Some(true));
}

#[test]
fn classify_text_deny_only() {
    assert_eq!(classify_text("deny"), Some(false));
}

#[test]
fn classify_text_ambiguous_is_none() {
    assert_eq!(classify_text("maybe"), None);
    assert_eq!(classify_text("allow and deny"), None);
    assert_eq!(classify_text(""), None);
}

#[test]
fn summarize_args_object_keys_only() {
    let args = serde_json::json!({"path": "/tmp/x", "secret": "hunter2"});
    assert_eq!(summarize_args(&args), "{path,secret}");
}

#[test]
fn summarize_args_string_truncates() {
    let long = "a".repeat(200);
    let args = Value::String(long.clone());
    let s = summarize_args(&args);
    assert!(s.len() <= 90, "summary should be truncated, got {s}");
    assert!(!s.contains(&long[90..]));
}
