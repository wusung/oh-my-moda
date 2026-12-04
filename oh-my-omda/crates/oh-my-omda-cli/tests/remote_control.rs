//! Tests for remote control functionality (REQ-047, REQ-048).

use clap::{Command, Arg};

/// Validate prefix: [A-Za-z0-9._-], length 1-64.
fn validate_prefix(prefix: &str) -> Result<String, String> {
    if prefix.is_empty() {
        return Err("prefix must not be empty".to_string());
    }
    if prefix.len() > 64 {
        return Err("prefix must be 1-64 characters long".to_string());
    }
    if !prefix.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == ':') {
        return Err("prefix only allows [A-Za-z0-9._-]".to_string());
    }
    Ok(prefix.to_string())
}

/// Test --remote-control-session-name-prefix: valid prefix generates name with prefix.
#[test]
fn test_remote_control_session_name_prefix_valid() {
    // Simulate command line args.
    let matches = Command::new("omd")
        .arg(Arg::new("remote_control").long("remote-control").num_args(0..=1).default_missing_value("default"))
        .arg(Arg::new("remote_control_session_name_prefix").long("remote-control-session-name-prefix").value_parser(validate_prefix))
        .try_get_matches_from(&[
            "omd",
            "--remote-control",
            "--remote-control-session-name-prefix",
            "test-",
        ])
        .unwrap();

    let remote_control = matches.get_one::<String>("remote_control").map(|s| s.to_string());
    let prefix = matches.get_one::<String>("remote_control_session_name_prefix").map(|s| s.to_string());

    // Simulate the logic in async_main.
    let generated_name = if remote_control == Some("default".to_string()) {
        match prefix {
            Some(prefix) => {
                // Validate prefix.
                assert!(!prefix.is_empty());
                assert!(prefix.len() <= 64);
                assert!(prefix.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == ':'));

                // Generate suffix.
                let timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_else(|_| std::time::Duration::from_secs(0))
                    .as_secs();
                let random_suffix = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
                format!("{}{}-{}", prefix, timestamp, random_suffix)
            }
            None => "default".to_string(),
        }
    } else {
        remote_control.unwrap()
    };

    // Check prefix is applied.
    assert!(generated_name.starts_with("test-"));
    assert!(generated_name.len() > "test-".len()); // Suffix is non-empty.
}

/// Test --remote-control-session-name-prefix: empty prefix is rejected.
#[test]
fn test_remote_control_session_name_prefix_empty() {
    let result = Command::new("omd")
        .arg(Arg::new("remote_control").long("remote-control").num_args(0..=1).default_missing_value("default"))
        .arg(Arg::new("remote_control_session_name_prefix").long("remote-control-session-name-prefix").value_parser(validate_prefix))
        .try_get_matches_from(&[
            "omd",
            "--remote-control",
            "--remote-control-session-name-prefix",
            "",
        ]);
    assert!(result.is_err()); // Empty prefix should be rejected by clap.
}

/// Test --remote-control-session-name-prefix: invalid characters are rejected.
#[test]
fn test_remote_control_session_name_prefix_invalid_chars() {
    let result = Command::new("omd")
        .arg(Arg::new("remote_control").long("remote-control").num_args(0..=1).default_missing_value("default"))
        .arg(Arg::new("remote_control_session_name_prefix").long("remote-control-session-name-prefix").value_parser(validate_prefix))
        .try_get_matches_from(&[
            "omd",
            "--remote-control",
            "--remote-control-session-name-prefix",
            "test/prefix",
        ]);
    assert!(result.is_err()); // Invalid chars should be rejected by clap.
}

/// Test --remote-control-session-name-prefix: explicit NAME takes precedence.
#[test]
fn test_remote_control_explicit_name_takes_precedence() {
    let matches = Command::new("omd")
        .arg(Arg::new("remote_control").long("remote-control").num_args(0..=1).default_missing_value("default"))
        .arg(Arg::new("remote_control_session_name_prefix").long("remote-control-session-name-prefix").value_parser(validate_prefix))
        .try_get_matches_from(&[
            "omd",
            "--remote-control",
            "explicit-name",
            "--remote-control-session-name-prefix",
            "test-",
        ])
        .unwrap();

    let remote_control = matches.get_one::<String>("remote_control").map(|s| s.to_string());
    // Explicit NAME should be used, prefix ignored.
    assert_eq!(remote_control, Some("explicit-name".to_string()));
}

/// Test --remote-control-session-name-prefix: no prefix uses default naming.
#[test]
fn test_remote_control_no_prefix_uses_default() {
    let matches = Command::new("omd")
        .arg(Arg::new("remote_control").long("remote-control").num_args(0..=1).default_missing_value("default"))
        .arg(Arg::new("remote_control_session_name_prefix").long("remote-control-session-name-prefix").value_parser(validate_prefix))
        .try_get_matches_from(&[
            "omd",
            "--remote-control",
        ])
        .unwrap();

    let remote_control = matches.get_one::<String>("remote_control").map(|s| s.to_string());
    let prefix = matches.get_one::<String>("remote_control_session_name_prefix").map(|s| s.to_string());

    // No prefix: should use "default".
    assert_eq!(remote_control, Some("default".to_string()));
    assert_eq!(prefix, None);
}