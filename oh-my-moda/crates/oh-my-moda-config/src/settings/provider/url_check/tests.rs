use super::*;

#[test]
fn https_url_is_accepted() {
    check_base_url("https://acme.example.com/v1").unwrap();
    check_base_url("https://openrouter.ai/api/v1").unwrap();
    check_base_url("https://127.0.0.1:8080/v1").unwrap();
}

#[test]
fn http_only_localhost_accepted() {
    check_base_url("http://localhost/v1").unwrap();
    check_base_url("http://127.0.0.1/v1").unwrap();
    check_base_url("http://[::1]/v1").unwrap();
    check_base_url("http://127.0.0.1:9/v1").unwrap();
    check_base_url("HTTP://LOCALHOST/v1").unwrap();
}

#[test]
fn http_non_localhost_rejected() {
    assert!(check_base_url("http://acme.example.com/v1").is_err());
    assert!(check_base_url("http://192.168.1.1/v1").is_err());
    assert!(check_base_url("http://example.com/v1").is_err());
    assert!(check_base_url("http://localhost.evil.com/v1").is_err());
    assert!(check_base_url("http://127.0.0.1.evil.com/v1").is_err());
}

#[test]
fn no_scheme_rejected() {
    assert!(check_base_url("acme.example.com/v1").is_err());
    assert!(check_base_url("//acme.example.com/v1").is_err());
    assert!(check_base_url("ftp://acme.example.com/v1").is_err());
}

#[test]
fn no_credentials_query_fragment() {
    assert!(check_base_url("https://user:pass@acme.example.com/v1").is_err());
    assert!(check_base_url("https://acme.example.com/v1?x=1").is_err());
    assert!(check_base_url("https://acme.example.com/v1#frag").is_err());
}

#[test]
fn no_env_placeholders() {
    assert!(check_base_url("https://${BASE_URL}/v1").is_err());
    assert!(check_base_url("https://{env:BASE_URL}/v1").is_err());
}

#[test]
fn error_message_does_not_leak_url() {
    let err = check_base_url("http://evil.example.com/v1").unwrap_err();
    assert!(!err.contains("evil"));
    assert!(!err.contains("example.com"));
    let err = check_base_url("https://${X}/v1").unwrap_err();
    assert!(!err.contains("${X}"));
}
