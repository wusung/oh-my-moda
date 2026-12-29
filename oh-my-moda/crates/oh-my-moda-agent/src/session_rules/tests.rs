//! SA-355 c-2a：會話規則的共用與併入方式。

use super::*;
use oh_my_moda_config::settings::Settings;

#[test]
fn clones_share_one_rule_set_and_duplicates_are_ignored() {
    let rules = SessionRules::default();
    let copy = rules.clone();
    copy.add("WebFetch(domain:x.com)");
    rules.add("WebFetch(domain:x.com)");
    let applied = rules.applied_to(&Settings::default()).expect("有會話規則");
    assert_eq!(applied.permissions.allow, vec!["WebFetch(domain:x.com)".to_string()]);
}

#[test]
fn empty_session_leaves_settings_untouched() {
    assert!(SessionRules::default().applied_to(&Settings::default()).is_none());
}
