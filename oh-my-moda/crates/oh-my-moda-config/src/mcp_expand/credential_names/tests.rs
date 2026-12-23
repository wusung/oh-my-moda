use super::*;
use crate::env::SENSITIVE_ENV_VARS;

/// FR-299-05：子程序移除清單的每個名稱都不得送往遠端。
#[test]
fn every_scrubbed_variable_is_withheld_from_remote_servers() {
    for name in SENSITIVE_ENV_VARS {
        assert!(is_credential(name), "{name} 不在 credential_names 的清單內");
    }
}

#[test]
fn lists_are_sorted_without_duplicates() {
    assert!(NAMES.is_sorted_by(|a, b| a < b), "NAMES 須依字母序");
    assert!(PATTERNS.is_sorted_by(|a, b| a < b), "PATTERNS 須依字母序");
    assert!(ENDPOINTS.is_sorted_by(|a, b| a < b), "ENDPOINTS 須依字母序");
}

#[test]
fn patterns_and_case() {
    for name in ["OTEL_X", "otel_x", "CARGO_REGISTRIES_MINE_TOKEN", "POETRY_HTTP_BASIC_X_PASSWORD", "moda_api_key"] {
        assert!(is_credential(name), "{name}");
    }
    for name in ["API_KEY", "GITHUB_TOKEN", "OPENAI_API_KEY", "AWS_ACCESS_KEY_ID", "CARGO_REGISTRIES_MINE_INDEX", "NO_PROXY"] {
        assert!(!is_credential(name), "{name}");
    }
}
