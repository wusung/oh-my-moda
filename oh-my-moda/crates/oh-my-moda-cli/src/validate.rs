//! Validation helpers shared between the binary and integration tests.

/// Validate a `--remote-control-session-name-prefix` value.
///
/// Allowed: ASCII alphanumerics plus `-`, `_`, `.`; length 1-64.
/// The error messages are part of the CLI contract (tests and users rely on
/// them) and must not change.
pub fn validate_prefix(prefix: &str) -> Result<(), String> {
    if prefix.is_empty() || prefix.len() > 64 {
        return Err(
            "--remote-control-session-name-prefix must be 1-64 characters long".to_string(),
        );
    }
    if !prefix
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("--remote-control-session-name-prefix only allows [A-Za-z0-9._-]".to_string());
    }
    Ok(())
}
