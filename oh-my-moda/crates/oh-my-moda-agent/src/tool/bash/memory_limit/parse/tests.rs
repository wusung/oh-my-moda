//! SA-191 第 3 段 V4、V5：上限與排除清單解析。

use super::*;

const MIB: u64 = 1 << 20;

#[test]
fn limit_accepts_bytes_and_binary_suffixes_in_any_case() {
    assert_eq!(limit("512"), Limit::Bytes(512));
    assert_eq!(limit("1k"), Limit::Bytes(1024));
    assert_eq!(limit("64M"), Limit::Bytes(64 * MIB));
    assert_eq!(limit("64m"), Limit::Bytes(64 * MIB));
    assert_eq!(limit("2G"), Limit::Bytes(2 << 30));
    assert_eq!(limit("1T"), Limit::Bytes(1 << 40));
    assert_eq!(limit("  32m  "), Limit::Bytes(32 * MIB));
}

#[test]
fn limit_off_words_and_zero_disable_the_limit() {
    for text in ["", "0", "0M", "off", "OFF", "false", "No", "none"] {
        assert_eq!(limit(text), Limit::Off, "{text:?}");
    }
}

#[test]
fn limit_unparseable_values_are_invalid() {
    for text in ["abc", "-1", "1.5G", "M", "1X", "64 M", "+5", "0x10", "16777216T", "99999999999999999999"] {
        assert_eq!(limit(text), Limit::Invalid, "{text:?}");
    }
}

#[test]
fn unset_exclude_list_excludes_every_kind() {
    let list = exclude(None);
    assert_eq!(list, exclude(Some("  ")));
    for kind in KINDS {
        assert!(list.excludes(Target::Kind(kind)), "{}", kind.name());
    }
    assert!(list.requested_but_unlimited().is_empty());
}

#[test]
fn explicit_list_excludes_only_named_kinds() {
    let list = exclude(Some("mcp,hooks"));
    assert!(list.excludes(Target::Kind(Kind::Mcp)));
    assert!(list.excludes(Target::Kind(Kind::Hooks)));
    assert!(!list.excludes(Target::Kind(Kind::Lsp)));
    assert_eq!(list.requested_but_unlimited(), vec![Kind::Lsp, Kind::Plugin, Kind::Helper, Kind::Agent]);
}

#[test]
fn unknown_names_are_ignored_and_reported() {
    let list = exclude(Some("mcp,hooks,bogus"));
    assert_eq!(list.unknown, vec!["bogus".to_string()]);
    assert!(list.excludes(Target::Kind(Kind::Mcp)));
    assert!(!list.excludes(Target::Kind(Kind::Helper)));
}

#[test]
fn names_are_case_insensitive_and_whitespace_tolerant() {
    let list = exclude(Some(" MCP , Hooks "));
    assert!(list.excludes(Target::Kind(Kind::Mcp)) && list.excludes(Target::Kind(Kind::Hooks)));
    assert!(list.unknown.is_empty());
}

#[test]
fn none_includes_every_kind_but_permission_gate_stays_excluded() {
    let list = exclude(Some("none"));
    for kind in KINDS {
        assert!(!list.excludes(Target::Kind(kind)), "{}", kind.name());
    }
    assert!(list.excludes(Target::PermissionGate));
    assert_eq!(list.requested_but_unlimited(), KINDS.to_vec());
}

#[test]
fn all_new_excludes_every_kind() {
    let list = exclude(Some("all-new"));
    assert!(KINDS.into_iter().all(|kind| list.excludes(Target::Kind(kind))));
    assert!(list.requested_but_unlimited().is_empty());
}

#[test]
fn permission_gate_is_excluded_in_every_configuration() {
    for text in [None, Some("mcp"), Some("none"), Some("all-new"), Some("bogus")] {
        assert!(exclude(text).excludes(Target::PermissionGate), "{text:?}");
    }
}
