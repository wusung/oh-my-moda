//! 執行前的拒絕判斷；檔案隔離的實測在 `oh-my-moda-cli/tests/sa093_sandbox_fs.rs`。

use super::availability::{Availability, UNAVAILABLE_NOTICE};
use super::*;
use std::path::PathBuf;

fn settings(domains: &[&str]) -> SandboxSettings {
    let network = SandboxNetwork { proxy: None, allowed_domains: domains.iter().map(|d| d.to_string()).collect(), ..Default::default() };
    SandboxSettings { enabled: true, network, ..Default::default() }
}

fn full() -> Availability {
    Availability::Full(PathBuf::from("/usr/bin/bwrap"))
}

fn old() -> Availability {
    Availability::NestedUserns(PathBuf::from("/usr/bin/bwrap"))
}

fn unavailable() -> Availability {
    Availability::Unavailable("找不到 bwrap".to_string())
}

#[test]
fn network_is_checked_by_text() {
    let s = settings(&["example.com", "*.github.com"]);
    for allowed in ["curl https://example.com", "curl https://api.github.com/x", "echo hello", "touch /etc/x"] {
        assert_eq!(deny_reason(allowed, &s, &full()), None, "{allowed}");
    }
    for denied in ["curl https://evil.com", "curl https://github.com", "wget http://evil.com:80/x"] {
        assert!(deny_reason(denied, &s, &full()).unwrap().contains("sandbox.network.allowedDomains"), "{denied}");
    }
    assert!(deny_reason("curl https://evil.com", &settings(&[]), &old()).is_some());
}

#[test]
fn excluded_commands_skip_the_network_check_only_as_a_whole() {
    let mut s = settings(&[]);
    s.excluded_commands = vec!["curl *".to_string()];
    assert_eq!(deny_reason("curl https://evil.com", &s, &full()), None);
    assert!(deny_reason("curl https://evil.com; touch x", &s, &full()).is_some());
}

#[test]
fn incomplete_sandbox_degrades_or_refuses() {
    let mut s = settings(&[]);
    assert_eq!(deny_reason("curl https://evil.com", &s, &unavailable()), None);
    s.fail_if_unavailable = true;
    s.excluded_commands = vec!["*".to_string()];
    for availability in [unavailable(), old()] {
        assert!(deny_reason("echo hi", &s, &availability).unwrap().contains("sandbox.failIfUnavailable"));
    }
    assert_eq!(deny_reason("echo hi", &s, &full()), None);
    s.enabled = false;
    assert_eq!(refusal(&s, &unavailable()), None);
    assert_eq!(bash_deny_reason("curl https://evil.com", &s), None);
}

#[test]
fn warnings() {
    assert_eq!(full().warning(), None);
    assert!(unavailable().warning().unwrap().starts_with(UNAVAILABLE_NOTICE));
    assert!(UNAVAILABLE_NOTICE.contains("NO sandbox and NO path isolation"));
    let old = old().warning().unwrap();
    assert!(old.contains("--disable-userns") && !old.contains("NO sandbox"), "{old}");
}

#[test]
fn wildcard_domains_do_not_match_the_apex() {
    let allowed = ["example.com".to_string(), "*.github.com".to_string()];
    assert!(is_domain_allowed("example.com", &allowed) && is_domain_allowed("api.github.com", &allowed));
    assert!(!is_domain_allowed("github.com", &allowed) && !is_domain_allowed("example.com", &[]));
}

/// 沒有帶入設定的呼叫（`/run`）直接執行。
#[test]
fn without_settings_the_command_runs_directly() {
    let (cmd, run) = shell_command("echo hi").unwrap();
    assert_eq!(cmd.get_program(), oh_my_moda_config::shell::current().path());
    assert!(run.is_none());
}
