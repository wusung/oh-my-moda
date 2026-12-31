//! 工具結果說明的單元測試（SA-336 審查 3：每種原因一個測試，建議要對應原因）。

use super::*;

fn blocked(host: &str, reason: Reason) -> Blocked {
    Blocked { host: host.to_string(), port: 443, reason }
}

#[test]
fn nothing_blocked_means_no_note() {
    assert_eq!(note(&[]), None);
}

#[test]
fn each_reason_gets_its_own_hint_and_setting_key() {
    for reason in [Reason::Denied, Reason::NotAllowed, Reason::AwaitingUser, Reason::Strict, Reason::ManagedOnly, Reason::LoopbackName] {
        let text = note(&[blocked("a.test", reason)]).unwrap();
        assert!(text.contains(reason.key()), "{reason:?}: {text}");
        assert!(text.contains(hint(reason)), "{reason:?}: {text}");
    }
}

#[test]
fn strict_hint_does_not_suggest_adding_to_allowed_domains_alone() {
    let text = note(&[blocked("a.test", Reason::Strict)]).unwrap();
    assert!(text.contains("strictAllowlist") && text.contains("--settings"), "{text}");
}

#[test]
fn managed_hint_says_only_managed_settings_can_add_the_host() {
    let text = note(&[blocked("a.test", Reason::ManagedOnly)]).unwrap();
    assert!(text.contains("managed"), "{text}");
}

#[test]
fn loopback_hint_explains_the_localhost_rule() {
    let text = note(&[blocked("evil.test", Reason::LoopbackName)]).unwrap();
    assert!(text.contains("localhost") && text.contains("回送"), "{text}");
}

#[test]
fn duplicates_are_listed_once_and_more_than_five_are_counted() {
    let mut list = vec![blocked("a.test", Reason::NotAllowed); 3];
    for i in 0..7 {
        list.push(blocked(&format!("h{i}.test"), Reason::NotAllowed));
    }
    let text = note(&list).unwrap();
    assert_eq!(text.matches("a.test:443").count(), 1, "{text}");
    // 去重後共 8 筆：列出 5 筆，另 3 筆。
    assert!(text.contains("另 3 筆"), "{text}");
}
