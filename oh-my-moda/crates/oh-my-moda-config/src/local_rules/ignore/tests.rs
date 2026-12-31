use super::pick_home;
use std::path::PathBuf;

#[test]
fn settings_home_takes_precedence_over_system_home() {
    assert_eq!(
        pick_home(Some("/srv/settings-home"), Some(PathBuf::from("/home/system"))),
        Some(PathBuf::from("/srv/settings-home")),
    );
}

#[test]
fn system_home_is_used_without_settings_home() {
    assert_eq!(pick_home(None, Some(PathBuf::from("/home/system"))), Some(PathBuf::from("/home/system")));
}

#[test]
fn no_home_when_neither_source_is_available() {
    assert_eq!(pick_home(None, None), None);
}
