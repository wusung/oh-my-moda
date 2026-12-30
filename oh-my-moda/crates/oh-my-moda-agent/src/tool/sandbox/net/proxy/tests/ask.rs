//! 未列入的主機等待使用者決定（SA-336 批次 2b）。

use super::*;
use crate::network_asks::{Answer as Choice, SessionRules};
use crate::tool::sandbox::consent::Consent;
use oh_my_moda_config::settings::sandbox::SandboxSettings;

fn asking() -> SessionRules {
    let rules = SessionRules::default();
    rules.asks.enable();
    rules.asks.begin_turn();
    rules
}

fn with(rules: &SessionRules, mode: PermissionMode) -> Arc<Policy> {
    let consent = Consent { granted: rules.network_domains(), ticket: rules.asks.ticket() };
    let mut policy = Policy::new(&SandboxSettings::default(), mode, None, consent).unwrap();
    let direct = Arc::get_mut(&mut policy).unwrap();
    direct.upstream = None; // 不受執行測試的環境變數影響
    policy
}

fn get(port: u16, target: u16) -> String {
    exchange(port, format!("GET http://127.0.0.1:{target}/ HTTP/1.1\r\n\r\n").as_bytes())
}

/// 立即以 403 拒絕並登記；允許之後的命令才連得到。
#[test]
fn an_unlisted_host_is_refused_at_once_and_reachable_after_consent() {
    let ((target, seen), rules, dir) = (http_stub(), asking(), tempfile::tempdir().unwrap());
    let (proxy, port) = proxy_port(with(&rules, PermissionMode::Manual));
    assert!(get(port, target).starts_with("HTTP/1.1 403"));
    assert_eq!(proxy.blocked()[0].reason, Reason::AwaitingUser);
    assert_eq!(rules.asks.current().as_deref(), Some("127.0.0.1"));
    assert!(seen.lock().unwrap().is_empty());
    rules.answer_network("127.0.0.1", Choice::Session, dir.path());
    assert!(get(port, target).starts_with("HTTP/1.1 403"), "執行中的命令維持啟動時的規則");
    let (_later, port) = proxy_port(with(&rules, PermissionMode::Manual));
    assert!(get(port, target).starts_with("HTTP/1.1 200"));
    assert_eq!(seen.lock().unwrap().len(), 1);
}

/// 等待決定的連線不佔住 proxy：同一個命令的其他連線照常進行。
#[test]
fn waiting_for_the_user_does_not_hold_other_connections() {
    let ((target, seen), rules, dir) = (http_stub(), asking(), tempfile::tempdir().unwrap());
    rules.asks.ticket().unwrap().offer("127.0.0.1");
    rules.answer_network("127.0.0.1", Choice::Session, dir.path());
    let (_proxy, port) = proxy_port(with(&rules, PermissionMode::Manual));
    let refused = exchange(port, b"GET http://waiting.test/ HTTP/1.1\r\n\r\n");
    assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
    assert_eq!(rules.asks.current().as_deref(), Some("waiting.test"), "還沒有回答");
    assert!(get(port, target).starts_with("HTTP/1.1 200"));
    assert_eq!(seen.lock().unwrap().len(), 1);
}

/// 只有會詢問的權限模式才登記。
#[test]
fn only_asking_modes_register_the_host() {
    use PermissionMode::{AcceptEdits, Auto, DontAsk, Manual, Plan};
    for (mode, asked) in [(Manual, true), (AcceptEdits, true), (Plan, true), (DontAsk, false), (Auto, false)] {
        let rules = asking();
        let (proxy, port) = proxy_port(with(&rules, mode));
        assert!(get(port, 9).starts_with("HTTP/1.1 403"), "{mode:?}");
        assert_eq!(rules.asks.current().is_some(), asked, "{mode:?}");
        let reason = if asked { Reason::AwaitingUser } else { Reason::NotAllowed };
        assert_eq!(proxy.blocked()[0].reason, reason, "{mode:?}");
    }
}

/// 大小寫、結尾點與連接埠不同的同一主機只問一次；IP 的各種寫法換成標準位址。
#[test]
fn spellings_of_one_host_are_one_question() {
    let rules = asking();
    let (_proxy, port) = proxy_port(with(&rules, PermissionMode::Manual));
    for target in ["A.test:81", "a.TEST.:82", "a.test"] {
        exchange(port, format!("GET http://{target}/ HTTP/1.1\r\n\r\n").as_bytes());
    }
    assert_eq!(rules.asks.close(), ["a.test"]);
    for target in ["127.1:81", "0x7f000001", "2130706433:82"] {
        exchange(port, format!("GET http://{target}/ HTTP/1.1\r\n\r\n").as_bytes());
    }
    assert_eq!(rules.asks.close(), ["127.0.0.1"]);
}
