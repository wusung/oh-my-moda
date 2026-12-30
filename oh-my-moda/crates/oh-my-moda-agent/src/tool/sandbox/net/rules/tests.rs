//! 網路規則的單元測試（SA-336，FR-073-03）。

use super::*;
use std::net::{Ipv4Addr, Ipv6Addr};

fn host(raw: &str) -> Host {
    normalize_host(raw).expect("非空主機")
}

fn rules(allowed: &[&str], denied: &[&str]) -> Rules {
    Rules {
        allowed: allowed.iter().map(|s| s.to_string()).collect(),
        denied: denied.iter().map(|s| s.to_string()).collect(),
        permission_denied: vec![],
        granted: vec![],
        strict: false,
        managed_only: false,
    }
}

// ---- 網域寫法：每條一個符合與一個不符合 ----

#[test]
fn exact_name_matches_only_that_host() {
    assert!(pattern_matches("example.com", &host("example.com"), 443));
    assert!(!pattern_matches("example.com", &host("sub.example.com"), 443));
    assert!(!pattern_matches("example.com", &host("example.org"), 443));
}

#[test]
fn wildcard_matches_subdomain_but_not_apex() {
    assert!(pattern_matches("*.example.com", &host("api.example.com"), 443));
    assert!(pattern_matches("*.example.com", &host("a.b.example.com"), 443));
    assert!(!pattern_matches("*.example.com", &host("example.com"), 443));
    assert!(!pattern_matches("*.example.com", &host("evilexample.com"), 443));
}

#[test]
fn port_is_optional_and_restricts_when_given() {
    assert!(pattern_matches("example.com", &host("example.com"), 80));
    assert!(pattern_matches("example.com:443", &host("example.com"), 443));
    assert!(!pattern_matches("example.com:443", &host("example.com"), 80));
}

#[test]
fn ipv6_pattern_needs_brackets_for_port() {
    assert!(pattern_matches("[::1]", &host("[::1]"), 8080));
    assert!(pattern_matches("[::1]:8080", &host("[::1]"), 8080));
    assert!(!pattern_matches("[::1]:8080", &host("[::1]"), 81));
    assert!(!pattern_matches("[::2]", &host("[::1]"), 8080));
}

#[test]
fn star_elsewhere_matches_nothing() {
    assert!(!pattern_matches("*", &host("example.com"), 443));
    assert!(!pattern_matches("api.*.com", &host("api.x.com"), 443));
    assert!(!pattern_matches("example.*", &host("example.com"), 443));
}

#[test]
fn trailing_dot_in_pattern_is_ignored() {
    assert!(pattern_matches("example.com.", &host("example.com"), 443));
    assert!(pattern_matches("example.com", &host("example.com."), 443));
}

#[test]
fn empty_pattern_and_bad_port_match_nothing() {
    assert!(!pattern_matches("", &host("example.com"), 443));
    assert!(!pattern_matches("example.com:abc", &host("example.com"), 443));
}

// ---- 主機正規化 ----

#[test]
fn normalize_lowercases_and_strips_trailing_dot() {
    assert_eq!(host("Example.COM.").name, "example.com");
}

#[test]
fn normalize_ip_forms_to_canonical_address() {
    let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
    for raw in ["127.0.0.1", "127.1", "2130706433", "0x7f000001", "0177.0.0.1", "[::ffff:127.0.0.1]"] {
        assert_eq!(host(raw).ip, Some(loopback), "{raw}");
        assert_eq!(host(raw).name, "127.0.0.1", "{raw}");
    }
}

#[test]
fn normalize_rejects_names_longer_than_the_dns_limit() {
    let at_limit = format!("{}.test", "a".repeat(MAX_NAME_LEN - 5));
    assert_eq!(at_limit.len(), MAX_NAME_LEN);
    assert!(normalize_host(&at_limit).is_some());
    let over = format!("{}.test", "a".repeat(MAX_NAME_LEN));
    assert!(normalize_host(&over).is_none(), "超過 253 字元的名稱拒絕（SA-336 審查 2）");
}

#[test]
fn normalize_rejects_out_of_range_ip_forms() {
    // 255.255.255.256 的最後一段超出一個位元組，不是 IP，當成名稱。
    assert_eq!(host("255.255.255.256").ip, None);
    assert_eq!(normalize_host("  "), None);
}

#[test]
fn normalize_ipv6_literal() {
    let v6 = IpAddr::V6(Ipv6Addr::LOCALHOST);
    assert_eq!(host("[::1]").ip, Some(v6));
}

#[test]
fn ip_pattern_matches_ip_target_only() {
    assert!(pattern_matches("127.0.0.1", &host("2130706433"), 80));
    assert!(!pattern_matches("127.0.0.1", &host("localhost"), 80));
}

// ---- 判斷順序 ----

fn decide_with(r: &Rules, mode: PermissionMode, name: &str, resolved: &[IpAddr]) -> Verdict {
    decide(r, mode, &host(name), 443, resolved)
}

#[test]
fn denied_wins_over_allowed() {
    let r = rules(&["example.com"], &["example.com"]);
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "example.com", &[]), Verdict::Deny(Reason::Denied));
}

#[test]
fn listed_host_allowed_in_every_mode() {
    let r = rules(&["example.com"], &[]);
    for mode in [PermissionMode::Manual, PermissionMode::Plan, PermissionMode::DontAsk, PermissionMode::Auto] {
        assert_eq!(decide_with(&r, mode, "example.com", &[]), Verdict::Allow, "{mode:?}");
    }
}

#[test]
fn unlisted_host_follows_the_mode() {
    let r = rules(&[], &[]);
    for mode in [
        PermissionMode::Manual,
        PermissionMode::Plan,
        PermissionMode::AcceptEdits,
        PermissionMode::Accept,
    ] {
        assert_eq!(decide_with(&r, mode, "stub.test", &[]), Verdict::Ask, "{mode:?}");
    }
    assert_eq!(decide_with(&r, PermissionMode::DontAsk, "stub.test", &[]), Verdict::Deny(Reason::NotAllowed));
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "stub.test", &[]), Verdict::Allow);
}

/// 使用者的同意在各模式都有效，但不能越過拒絕清單、strict 與 managed 的限制。
#[test]
fn consent_never_overrides_a_restriction() {
    let granted = || Rules { granted: vec!["stub.test".to_string()], ..rules(&[], &[]) };
    let blocked = |r: &Rules, reason| {
        for mode in [PermissionMode::Manual, PermissionMode::BypassPermissions] {
            assert_eq!(decide_with(r, mode, "stub.test", &[]), Verdict::Deny(reason), "{mode:?}");
        }
    };
    for mode in [PermissionMode::Manual, PermissionMode::Plan, PermissionMode::Auto, PermissionMode::DontAsk] {
        assert_eq!(decide_with(&granted(), mode, "stub.test", &[]), Verdict::Allow, "{mode:?}");
        assert_ne!(decide_with(&granted(), mode, "sub.stub.test", &[]), Verdict::Allow, "只含這一台主機");
    }
    blocked(&Rules { denied: vec!["stub.test".to_string()], ..granted() }, Reason::Denied);
    blocked(&Rules { permission_denied: vec!["stub.test".to_string()], ..granted() }, Reason::PermissionDenied);
    blocked(&Rules { strict: true, ..granted() }, Reason::Strict);
    blocked(&Rules { managed_only: true, ..granted() }, Reason::ManagedOnly);
}

/// auto 模式只有未列入的主機交給分類器；拒絕清單、strict、managed 的限制先判斷。
#[test]
fn auto_mode_judges_only_hosts_no_rule_decides() {
    let auto = |r: &Rules| decide_with(r, PermissionMode::Auto, "stub.test", &[]);
    assert_eq!(auto(&rules(&[], &[])), Verdict::Judge);
    assert_eq!(auto(&rules(&["stub.test"], &[])), Verdict::Allow);
    assert_eq!(auto(&rules(&[], &["stub.test"])), Verdict::Deny(Reason::Denied));
    let blocked = Rules { permission_denied: vec!["stub.test".to_string()], ..rules(&[], &[]) };
    assert_eq!(auto(&blocked), Verdict::Deny(Reason::PermissionDenied));
    assert_eq!(auto(&Rules { strict: true, ..rules(&[], &[]) }), Verdict::Deny(Reason::Strict));
    assert_eq!(auto(&Rules { managed_only: true, ..rules(&[], &[]) }), Verdict::Deny(Reason::ManagedOnly));
}

#[test]
fn strict_beats_bypass_for_unlisted_host() {
    let mut r = rules(&[], &[]);
    r.strict = true;
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "stub.test", &[]), Verdict::Deny(Reason::Strict));
}

#[test]
fn strict_does_not_block_listed_host() {
    let mut r = rules(&["example.com"], &[]);
    r.strict = true;
    assert_eq!(decide_with(&r, PermissionMode::Manual, "example.com", &[]), Verdict::Allow);
}

#[test]
fn managed_only_is_reported_separately_from_strict() {
    let mut r = rules(&[], &[]);
    r.managed_only = true;
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "stub.test", &[]), Verdict::Deny(Reason::ManagedOnly));
}

#[test]
fn denied_reason_differs_from_strict_reason() {
    let mut r = rules(&[], &["stub.test"]);
    r.strict = true;
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "stub.test", &[]), Verdict::Deny(Reason::Denied));
    assert_ne!(Reason::Denied.key(), Reason::Strict.key());
    assert_ne!(Reason::Denied.text(), Reason::Strict.text());
}

#[test]
fn name_resolving_to_loopback_is_denied_unless_bypass() {
    let r = rules(&["evil.test"], &[]);
    let loop_addr = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
    assert_eq!(decide_with(&r, PermissionMode::Manual, "evil.test", &loop_addr), Verdict::Deny(Reason::LoopbackName));
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "evil.test", &loop_addr), Verdict::Allow);
}

#[test]
fn unspecified_and_mixed_resolution_are_denied() {
    let r = rules(&["evil.test"], &[]);
    let mixed = [IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34)), IpAddr::V4(Ipv4Addr::UNSPECIFIED)];
    assert_eq!(decide_with(&r, PermissionMode::Manual, "evil.test", &mixed), Verdict::Deny(Reason::LoopbackName));
}

#[test]
fn localhost_class_names_may_resolve_to_loopback() {
    let r = rules(&["localhost", "svc.localhost"], &[]);
    let loop_addr = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
    assert_eq!(decide_with(&r, PermissionMode::Manual, "localhost", &loop_addr), Verdict::Allow);
    assert_eq!(decide_with(&r, PermissionMode::Manual, "svc.localhost", &loop_addr), Verdict::Allow);
}

#[test]
fn ip_literal_target_skips_name_resolution_check() {
    let r = rules(&["127.0.0.1"], &[]);
    assert_eq!(decide_with(&r, PermissionMode::Manual, "127.0.0.1", &[]), Verdict::Allow);
}

#[test]
fn reasons_map_to_setting_keys() {
    assert_eq!(Reason::Denied.key(), "sandbox.network.deniedDomains");
    assert_eq!(Reason::NotAllowed.key(), "sandbox.network.allowedDomains");
    assert_eq!(Reason::Strict.key(), "sandbox.network.strictAllowlist");
    assert_eq!(Reason::ManagedOnly.key(), "sandbox.network.allowManagedDomainsOnly");
}

#[test]
fn aaaa_mapped_loopback_is_denied_for_listed_name() {
    // lead 審查 1：AAAA 記錄 ::ffff:127.0.0.1 必須視為回送位址。
    let r = rules(&["evil.test"], &[]);
    for raw in ["::ffff:127.0.0.1", "::ffff:0.0.0.0", "::1", "127.5.5.5", "0.0.0.0"] {
        let addr: IpAddr = raw.parse().expect("位址");
        assert_eq!(decide_with(&r, PermissionMode::Manual, "evil.test", &[addr]), Verdict::Deny(Reason::LoopbackName), "{raw}");
    }
    let public: IpAddr = "93.184.216.34".parse().expect("位址");
    assert_eq!(decide_with(&r, PermissionMode::Manual, "evil.test", &[public]), Verdict::Allow);
}

#[test]
fn bypass_does_not_relax_loopback_check_under_strict() {
    // lead 審查 2：strictAllowlist 生效時，bypass 不放寬回送檢查。
    let mut r = rules(&["evil.test"], &[]);
    r.strict = true;
    let loop_addr = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "evil.test", &loop_addr), Verdict::Deny(Reason::LoopbackName));
}

#[test]
fn bypass_does_not_relax_loopback_check_under_managed_only() {
    let mut r = rules(&["evil.test"], &[]);
    r.managed_only = true;
    let loop_addr = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
    assert_eq!(decide_with(&r, PermissionMode::BypassPermissions, "evil.test", &loop_addr), Verdict::Deny(Reason::LoopbackName));
}

#[test]
fn inet_aton_parts_reject_sign_characters() {
    // lead 審查 3：`0x+7f`、`0+17` 不是 IP；含 `+` 的字串也不是合法主機名稱（SA-336 審查 1），因此拒絕。
    assert!(normalize_host("0x+7f").is_none());
    assert!(normalize_host("0+17").is_none());
    assert!(normalize_host("0+17.0.0.1").is_none());
    assert_eq!(host("0x7f.0.0.1").ip, Some(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))));
}

#[test]
fn host_listed_ignores_port_and_keeps_wildcard_rules() {
    // `ommd sandbox` 的狀態顯示用（沒有連接埠）：萬用字元不符合 apex，規則的連接埠被忽略。
    let allowed = ["example.com".to_string(), "*.github.com".to_string(), "api.test:8443".to_string()];
    assert!(host_listed(&allowed, "example.com"));
    assert!(host_listed(&allowed, "api.github.com"));
    assert!(!host_listed(&allowed, "github.com"));
    assert!(!host_listed(&allowed, "evil.com"));
    assert!(host_listed(&allowed, "API.test"), "規則的連接埠不影響列出判斷");
    assert!(!host_listed(&[], "example.com"));
}

#[test]
fn rules_from_settings_read_trusted_flags_not_raw_network_flags() {
    let mut s = SandboxSettings::default();
    s.network.allowed_domains = vec!["a.test".into()];
    s.network.strict_allow_list = true; // 原始值不採用，只看 trusted
    let r = Rules::from_settings(&s);
    assert!(!r.strict);
    s.trusted.strict_allowlist = true;
    assert!(Rules::from_settings(&s).strict);
}

#[test]
fn permission_denied_wins_over_allowed() {
    let mut r = rules(&["example.com"], &[]);
    r.permission_denied = vec!["example.com".to_string()];
    assert_eq!(
        decide(&r, PermissionMode::BypassPermissions, &host("example.com"), 443, &[]),
        Verdict::Deny(Reason::PermissionDenied)
    );
    assert_eq!(Reason::PermissionDenied.key(), "permissions.deny");
}

#[test]
fn permission_denied_star_denies_all_hosts() {
    // `domain:*` 正規化後為 `*`，拒絕所有主機（pattern_matches 本身不符合 `*`，故單獨處理）。
    let mut r = rules(&["example.com"], &[]);
    r.permission_denied = vec!["*".to_string()];
    assert_eq!(
        decide(&r, PermissionMode::BypassPermissions, &host("example.com"), 443, &[]),
        Verdict::Deny(Reason::PermissionDenied)
    );
    assert_eq!(
        decide(&r, PermissionMode::BypassPermissions, &host("anything.test"), 443, &[]),
        Verdict::Deny(Reason::PermissionDenied)
    );
}
