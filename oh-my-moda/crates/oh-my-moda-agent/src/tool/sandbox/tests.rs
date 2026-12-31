//! 執行前的拒絕判斷；檔案隔離的實測在 `oh-my-moda-cli/tests/it/sa093_sandbox_fs.rs`，網路的實測在 `sa336_sandbox_net.rs`。

use super::availability::{Availability, UNAVAILABLE_NOTICE};
use super::*;
use std::path::PathBuf;

fn settings() -> SandboxSettings {
    SandboxSettings { enabled: true, ..Default::default() }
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

/// 網路不再以命令文字判斷（SA-336）：任何命令文字都不在執行前拒絕。
#[test]
fn network_is_not_judged_by_command_text() {
    let s = settings();
    for command in ["curl https://evil.com", "wget http://evil.com:80/x", "env curl https://evil.com", "echo hi"] {
        assert_eq!(refusal(&s, &full()), None, "{command}");
    }
    assert_eq!(bash_deny_reason(&s), None);
}

#[test]
fn incomplete_sandbox_degrades_or_refuses() {
    let mut s = settings();
    assert_eq!(refusal(&s, &unavailable()), None, "未設 failIfUnavailable 時降級");
    s.fail_if_unavailable = true;
    for availability in [unavailable(), old()] {
        assert!(refusal(&s, &availability).unwrap().contains("sandbox.failIfUnavailable"));
    }
    assert_eq!(refusal(&s, &full()), None);
    s.enabled = false;
    assert_eq!(refusal(&s, &unavailable()), None);
    assert_eq!(bash_deny_reason(&s), None);
}

#[test]
fn warnings() {
    assert_eq!(full().warning(), None);
    assert!(unavailable().warning().unwrap().starts_with(UNAVAILABLE_NOTICE));
    assert!(UNAVAILABLE_NOTICE.contains("NO sandbox and NO path isolation"));
    let old = old().warning().unwrap();
    assert!(old.contains("--disable-userns") && !old.contains("NO sandbox"), "{old}");
}

/// 沒有帶入設定的呼叫（`/run`）直接執行。
#[test]
fn without_settings_the_command_runs_directly() {
    let (cmd, run) = shell_command("echo hi", false).unwrap();
    assert_eq!(cmd.get_program(), oh_my_moda_config::shell::current().path());
    assert!(run.is_none());
}
