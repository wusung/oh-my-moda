use super::*;

#[test]
fn accepts_cc_values_and_deprecated_aliases() {
    assert_eq!(PermissionPrompts::from_str_value("host").unwrap(), PermissionPrompts::User);
    assert_eq!(PermissionPrompts::from_str_value("NONE").unwrap(), PermissionPrompts::Deny);
    assert_eq!(PermissionPrompts::from_str_value("user").unwrap(), PermissionPrompts::User);
    assert_eq!(PermissionPrompts::from_str_value("deny").unwrap(), PermissionPrompts::Deny);
    assert_eq!(PermissionPrompts::from_str_value("Auto").unwrap(), PermissionPrompts::Auto);
}

#[test]
fn invalid_value_lists_host_and_none() {
    let err = PermissionPrompts::from_str_value("bogus").unwrap_err();
    assert!(err.contains("host") && err.contains("none"), "{err}");
}

#[test]
fn deprecation_only_for_legacy_values() {
    assert!(PermissionPrompts::deprecation("host").is_none());
    assert!(PermissionPrompts::deprecation("none").is_none());
    assert!(PermissionPrompts::deprecation("deny").unwrap().contains("--permission-prompts none"));
    assert!(PermissionPrompts::deprecation("user").unwrap().contains("host"));
    assert!(PermissionPrompts::deprecation("auto").unwrap().contains("--permission-mode bypassPermissions"));
}

#[test]
fn default_is_host_and_settings_accept_new_values() {
    assert_eq!(PermissionPrompts::default().as_str(), "host");
    let p: PermissionPrompts = serde_json::from_str("\"none\"").unwrap();
    assert_eq!(p, PermissionPrompts::Deny);
    assert!(NONE_DENIED_MESSAGE.contains("denied automatically"));
}
