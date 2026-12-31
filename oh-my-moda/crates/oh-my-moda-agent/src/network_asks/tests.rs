//! 等待使用者決定的主機：何時登記、同意的範圍與存檔。

use super::*;

const RULE_A: &str = "SandboxNetworkAccess(domain:a.test)";

/// 已啟用詢問、回合進行中的會話規則。
fn asking() -> SessionRules {
    let rules = SessionRules::default();
    rules.asks.enable();
    rules.asks.begin_turn();
    rules
}

fn offer(rules: &SessionRules, host: &str) -> bool {
    rules.asks.ticket().is_some_and(|ticket| ticket.offer(host))
}

fn saved(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(".claude/settings.local.json")).ok()
}

#[test]
fn only_an_enabled_session_registers_hosts() {
    let rules = SessionRules::default();
    rules.asks.begin_turn();
    assert!(rules.asks.ticket().is_none(), "沒有互動介面時不登記");
    rules.asks.enable();
    rules.asks.begin_turn();
    assert!(offer(&rules, "a.test"), "對照：啟用後會登記");
    assert_eq!(rules.asks.current().as_deref(), Some("a.test"));
}

/// 移到背景的命令在回合結束後才連線：不得在使用者閒置或下一回合時冒出詢問。
#[test]
fn a_command_that_outlives_its_turn_cannot_ask() {
    let rules = asking();
    let ticket = rules.asks.ticket().unwrap();
    assert!(ticket.offer("a.test"), "對照：同一回合內可以");
    rules.asks.settle();
    assert!(!ticket.offer("b.test"), "已開始詢問");
    rules.asks.begin_turn();
    assert!(!ticket.offer("b.test"), "下一回合");
    assert!(offer(&rules, "b.test"), "對照：下一回合的命令可以");
}

#[test]
fn hosts_are_asked_once_each_latest_first_and_capped() {
    let rules = asking();
    for host in ["a.test", "b.test", "a.test"] {
        assert!(offer(&rules, host));
    }
    assert_eq!(rules.asks.current().as_deref(), Some("b.test"));
    for i in 2..MAX_HOSTS {
        assert!(offer(&rules, &format!("h{i}.test")));
    }
    assert!(!offer(&rules, "one-too-many.test"));
    assert!(offer(&rules, "a.test"), "已登記的不受上限影響");
    assert_eq!(rules.asks.close().len(), MAX_HOSTS);
    assert_eq!(rules.asks.current(), None);
}

#[test]
fn deny_adds_nothing_and_does_not_tell_the_model() {
    let (rules, dir) = (asking(), tempfile::tempdir().unwrap());
    offer(&rules, "a.test");
    let shown = rules.answer_network("a.test", Answer::Deny, dir.path());
    assert!(shown.contains("Blocked a.test"), "{shown}");
    assert!(rules.network_domains().is_empty() && rules.asks.take_notices().is_empty());
    assert_eq!(saved(dir.path()), None);
    assert!(offer(&rules, "a.test"), "重新執行時再詢問");
}

#[test]
fn session_answer_is_not_saved_and_ends_with_the_session() {
    let (rules, dir) = (asking(), tempfile::tempdir().unwrap());
    offer(&rules, "a.test");
    let shown = rules.answer_network("a.test", Answer::Session, dir.path());
    assert!(shown.contains("Allowed a.test for this session"), "{shown}");
    assert_eq!(rules.clone().network_domains(), ["a.test"], "子代理共用同一份");
    assert_eq!(rules.asks.take_notices().len(), 1);
    assert_eq!(saved(dir.path()), None);
    rules.add("Bash(ls)");
    rules.forget_session_network();
    assert!(rules.network_domains().is_empty());
    assert_eq!(rules.rules(), ["Bash(ls)"], "其他規則不受影響");
}

#[test]
fn always_answer_is_saved_and_survives_a_new_conversation() {
    let (rules, dir) = (asking(), tempfile::tempdir().unwrap());
    offer(&rules, "a.test");
    let shown = rules.answer_network("a.test", Answer::Always, dir.path());
    assert!(shown.contains("Always allowed a.test in this project"), "{shown}");
    assert!(saved(dir.path()).unwrap().contains(RULE_A));
    rules.forget_session_network();
    assert_eq!(rules.network_domains(), ["a.test"]);
}

/// 無法存檔時只在本次會話允許，畫面不得宣稱永久。
#[test]
fn a_failed_save_is_reported_as_session_only() {
    let (rules, dir) = (asking(), tempfile::tempdir().unwrap());
    std::fs::create_dir(dir.path().join(".claude")).unwrap();
    std::fs::write(dir.path().join(".claude/settings.local.json"), "not json").unwrap();
    offer(&rules, "a.test");
    let shown = rules.answer_network("a.test", Answer::Always, dir.path());
    assert!(shown.contains("for this session") && !shown.contains("Always"), "{shown}");
    assert_eq!(saved(dir.path()).as_deref(), Some("not json"));
    rules.forget_session_network();
    assert!(rules.network_domains().is_empty());
}

#[test]
fn an_answer_for_a_host_that_is_not_waiting_is_ignored() {
    let (rules, dir) = (asking(), tempfile::tempdir().unwrap());
    offer(&rules, "a.test");
    assert_eq!(rules.answer_network("b.test", Answer::Always, dir.path()), "");
    assert!(rules.network_domains().is_empty());
    assert_eq!(rules.asks.current().as_deref(), Some("a.test"));
}

/// 畫面上的文字與規則涵蓋的範圍一致；規則都能通過存檔前的檢查。
#[test]
fn the_question_names_what_the_rule_covers() {
    let cases = [
        ("a.test", "Allow a.test in the sandbox?", "a.test"),
        ("localhost", "Allow all local ports in the sandbox?", "localhost"),
        ("127.0.0.1", "Allow all ports of 127.0.0.1 in the sandbox?", "127.0.0.1"),
        ("0.0.0.0", "Allow all ports of 0.0.0.0 in the sandbox?", "0.0.0.0"),
        ("::1", "Allow all ports of [::1] in the sandbox?", "[::1]"),
        ("10.1.2.3", "Allow 10.1.2.3 in the sandbox?", "10.1.2.3"),
    ];
    for (host, text, domain) in cases {
        let (rules, dir) = (asking(), tempfile::tempdir().unwrap());
        assert_eq!(question(host), text);
        offer(&rules, host);
        rules.answer_network(host, Answer::Always, dir.path());
        assert_eq!(rules.network_domains(), [domain]);
        assert!(saved(dir.path()).is_some_and(|s| s.contains(domain)), "{host}");
    }
    assert!(!question("a\x1b[2Jb").contains('\x1b'));
}

/// WebFetch 的「不再詢問」在本次會話內不放寬沙箱網路。
#[test]
fn web_fetch_rules_do_not_open_the_sandbox() {
    let rules = SessionRules::default();
    rules.add("WebFetch(domain:a.test)");
    assert!(rules.network_domains().is_empty());
    rules.add(RULE_A);
    assert_eq!(rules.network_domains(), ["a.test"]);
}
