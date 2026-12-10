use super::*;

#[test]
fn resolve_remote_session_name_explicit_name_wins() {
    assert_eq!(
        resolve_remote_session_name(Some("myname"), Some("x"), Some("p-"), "SUFFIX"),
        "myname"
    );
}

#[test]
fn resolve_remote_session_name_falls_back_to_args_name() {
    // `--remote-control` without value => "default"; --name takes over.
    assert_eq!(
        resolve_remote_session_name(Some("default"), Some("x"), Some("p-"), "SUFFIX"),
        "x"
    );
}

#[test]
fn resolve_remote_session_name_uses_prefix_and_suffix() {
    assert_eq!(
        resolve_remote_session_name(Some("default"), None, Some("test-"), "1700000000-abcd1234"),
        "test-1700000000-abcd1234"
    );
}

#[test]
fn resolve_remote_session_name_defaults() {
    assert_eq!(resolve_remote_session_name(Some("default"), None, None, ""), "default");
    assert_eq!(resolve_remote_session_name(None, None, None, ""), "default");
}

#[test]
fn validate_session_name_rejects_empty_and_whitespace() {
    assert!(validate_session_name("").is_err());
    assert!(validate_session_name("   ").is_err());
    assert!(validate_session_name("\t\n").is_err());
}

#[test]
fn validate_session_name_length_boundary() {
    let ok_300 = "a".repeat(300);
    let too_long = "a".repeat(301);
    assert!(validate_session_name(&ok_300).is_ok());
    let err = validate_session_name(&too_long).unwrap_err();
    assert!(err.contains("301"), "error should contain actual length: {}", err);
    assert!(err.contains("300"), "error should contain the limit: {}", err);
    // Multibyte chars count as chars, not bytes.
    let ok_mb = "字".repeat(300);
    let too_long_mb = "字".repeat(301);
    assert!(validate_session_name(&ok_mb).is_ok());
    assert!(validate_session_name(&too_long_mb).is_err());
}
