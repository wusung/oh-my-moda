//! 單元測試：沙箱執行階段強制（REQ-073 / FR-073-01～08）。
//! 全部純函式，無 I/O 與 OS 隔離依賴，可在任何平台穩定執行。

use super::*;
use oh_my_moda_config::settings::sandbox::{
    SandboxCertificateMasking, SandboxFilesystem, SandboxNetwork, SandboxSettings,
};
use std::path::PathBuf;

fn fs_empty() -> SandboxFilesystem {
    SandboxFilesystem {
        allow_write: vec![],
        deny_write: vec![],
        deny_read: vec![],
    }
}

fn net_empty() -> SandboxNetwork {
    SandboxNetwork {
        proxy: None,
        allowed_domains: vec![],
    }
}

fn sb(enabled: bool, fs: SandboxFilesystem, net: SandboxNetwork) -> SandboxSettings {
    SandboxSettings {
        enabled,
        filesystem: fs,
        network: net,
        excluded_commands: vec![],
        fail_if_unavailable: false,
        os_sandbox_available: true,
        allow_unsandboxed_commands: false,
        certificate_masking: SandboxCertificateMasking { paths: vec![] },
    }
}

fn cwd() -> PathBuf {
    PathBuf::from("/home/user/project")
}

fn home() -> PathBuf {
    PathBuf::from("/home/user")
}

#[test]
fn disabled_no_enforcement() {
    let s = sb(false, fs_empty(), net_empty());
    let c = cwd();
    let h = home();
    // 沙箱停用時，寫入家目錄與非允許網域皆不攔截（FR-073-08）。
    assert!(enforce_sandbox("touch $HOME/test-sandbox-escape", &s, &c, Some(&h)).is_ok());
    assert!(enforce_sandbox("curl https://evil.com", &s, &c, Some(&h)).is_ok());
}

#[test]
fn write_home_escape_denied() {
    // AC-073-01：$HOME/test-sandbox-escape 被拒絕，且不會實際建立檔案（閘門攔截）。
    let s = sb(true, fs_empty(), net_empty());
    let c = cwd();
    let h = home();
    let res = enforce_sandbox("touch $HOME/test-sandbox-escape", &s, &c, Some(&h));
    assert!(res.is_err(), "期待拒絕，實際：{res:?}");
    let msg = res.unwrap_err();
    assert!(msg.contains("sandbox.filesystem"), "訊息應含設定鍵：{msg}");
    assert!(msg.contains("/home/user/test-sandbox-escape") || msg.contains("$HOME"), "訊息應含目標：{msg}");
}

#[test]
fn write_in_cwd_allowed() {
    // AC-073-01：工作目錄內寫入成功。
    let s = sb(true, fs_empty(), net_empty());
    let c = cwd();
    let h = home();
    assert!(enforce_sandbox("touch ./ok.txt", &s, &c, Some(&h)).is_ok());
    assert!(enforce_sandbox("touch ok.txt", &s, &c, Some(&h)).is_ok());
}

#[test]
fn write_under_tmp_allowed() {
    let s = sb(true, fs_empty(), net_empty());
    let c = cwd();
    let h = home();
    // 預設系統暫存目錄可寫。
    assert!(enforce_sandbox("touch /tmp/scratch.txt", &s, &c, Some(&h)).is_ok());
}

#[test]
fn deny_write_priority_overrides_allow_write() {
    // denyWrite 優先：即使在 allowWrite 內也拒絕（FR-073-02、NFR-073-04）。
    let fs = SandboxFilesystem {
        allow_write: vec!["/home/user/secrets".to_string()],
        deny_write: vec!["/home/user/secrets".to_string()],
        deny_read: vec![],
    };
    let s = sb(true, fs, net_empty());
    let c = cwd();
    let h = home();
    let res = enforce_sandbox("touch /home/user/secrets/key", &s, &c, Some(&h));
    assert!(res.is_err());
    let msg = res.unwrap_err();
    assert!(msg.contains("denyWrite"), "訊息應含 denyWrite：{msg}");
}

#[test]
fn allow_write_extends_scope() {
    // allowWrite 擴充允許寫入（FR-073-02）。
    let fs = SandboxFilesystem {
        allow_write: vec!["/tmp/allowed".to_string()],
        deny_write: vec![],
        deny_read: vec![],
    };
    let s = sb(true, fs, net_empty());
    let c = cwd();
    let h = home();
    assert!(enforce_sandbox("touch /tmp/allowed/extra", &s, &c, Some(&h)).is_ok());
}

#[test]
fn network_not_allowed_denied() {
    // AC-073-02：未列入 allowedDomains 的網域被拒絕。
    let s = sb(true, fs_empty(), net_empty());
    let c = cwd();
    let h = home();
    let res = enforce_sandbox("curl https://example.com", &s, &c, Some(&h));
    assert!(res.is_err());
    let msg = res.unwrap_err();
    assert!(msg.contains("allowedDomains"), "訊息應含 allowedDomains：{msg}");
    assert!(msg.contains("example.com"), "訊息應含網域：{msg}");
}

#[test]
fn network_allowed_when_listed() {
    // AC-073-02：列入 allowedDomains 後成功。
    let net = SandboxNetwork {
        proxy: None,
        allowed_domains: vec!["example.com".to_string()],
    };
    let s = sb(true, fs_empty(), net);
    let c = cwd();
    let h = home();
    assert!(enforce_sandbox("curl https://example.com", &s, &c, Some(&h)).is_ok());
}

#[test]
fn network_wildcard_subdomain() {
    let net = SandboxNetwork {
        proxy: None,
        allowed_domains: vec!["*.github.com".to_string()],
    };
    let s = sb(true, fs_empty(), net);
    let c = cwd();
    let h = home();
    assert!(enforce_sandbox("curl https://api.github.com", &s, &c, Some(&h)).is_ok());
    // apex 本身不符合 *.github.com。
    let res = enforce_sandbox("curl https://github.com", &s, &c, Some(&h));
    assert!(res.is_err());
}

#[test]
fn non_network_command_untouched() {
    // 非網路命令不受 allowedDomains 影響。
    let s = sb(true, fs_empty(), net_empty());
    let c = cwd();
    let h = home();
    assert!(enforce_sandbox("echo hello", &s, &c, Some(&h)).is_ok());
    assert!(enforce_sandbox("ls -la", &s, &c, Some(&h)).is_ok());
}

#[test]
fn excluded_command_bypasses_sandbox() {
    // AC-073-05：excludedCommands 列入者不進沙箱，其他命令仍受限。
    let mut s = sb(true, fs_empty(), net_empty());
    s.excluded_commands = vec!["docker".to_string()];
    let c = cwd();
    let h = home();
    // docker 不受寫入限制攔截。
    assert!(enforce_sandbox("docker ps", &s, &c, Some(&h)).is_ok());
    // 非列入者仍受限（寫入家目錄被拒）。
    let res = enforce_sandbox("touch $HOME/x", &s, &c, Some(&h));
    assert!(res.is_err());
    // "*" 排除全部。
    let mut s2 = sb(true, fs_empty(), net_empty());
    s2.excluded_commands = vec!["*".to_string()];
    assert!(enforce_sandbox("touch $HOME/anything", &s2, &c, Some(&h)).is_ok());
}

#[test]
fn error_names_target_and_config_key() {
    // NFR-073-04 / FR-073-07：錯誤可行動，指出目標與設定鍵。
    let s = sb(true, fs_empty(), net_empty());
    let c = cwd();
    let h = home();
    let msg = enforce_sandbox("touch /etc/passwd", &s, &c, Some(&h)).unwrap_err();
    assert!(msg.contains("/etc/passwd"), "錯誤應含被拒目標：{msg}");
    assert!(msg.contains("sandbox.filesystem"), "錯誤應含設定鍵：{msg}");
}

#[test]
fn is_command_excluded_matches() {
    assert!(is_command_excluded("docker ps", &["docker".to_string()]));
    assert!(!is_command_excluded("touch /tmp/x", &["docker".to_string()]));
    assert!(is_command_excluded("anything", &["*".to_string()]));
    assert!(!is_command_excluded("curl https://x", &[]));
}

#[test]
fn is_domain_allowed_matches_and_wildcard() {
    let allowed = vec!["example.com".to_string(), "*.github.com".to_string()];
    assert!(is_domain_allowed("example.com", &allowed));
    assert!(is_domain_allowed("api.github.com", &allowed)); // *.github.com 符合子網域
    assert!(!is_domain_allowed("github.com", &allowed)); // 不符合 apex 本身
    assert!(!is_domain_allowed("evil.com", &allowed));
    assert!(!is_domain_allowed("example.com", &[])); // 空清單全拒絕
}

#[test]
fn unavailable_degrades_without_refusal() {
    // FR-073-08：OS 層沙箱不可用且 failIfUnavailable=false → 不攔截（降級運行）。
    let mut s = sb(true, fs_empty(), net_empty());
    s.os_sandbox_available = false;
    let c = cwd();
    let h = home();
    assert!(bash_deny_reason("touch $HOME/test-sandbox-escape", &s, &c, Some(&h)).is_none());
    assert!(bash_deny_reason("curl https://example.com", &s, &c, Some(&h)).is_none());
}

#[test]
fn unavailable_with_fail_if_unavailable_refuses_all() {
    // AC-073-04：沙箱初始化失敗且 failIfUnavailable=true → 拒絕所有 shell 命令，
    // 錯誤訊息指出設定鍵與被拒目標。
    let mut s = sb(true, fs_empty(), net_empty());
    s.os_sandbox_available = false;
    s.fail_if_unavailable = true;
    let c = cwd();
    let h = home();
    let msg = bash_deny_reason("echo hi", &s, &c, Some(&h)).unwrap();
    assert!(msg.contains("sandbox.failIfUnavailable"), "{msg}");
    assert!(msg.contains("echo hi"), "{msg}");
}

#[test]
fn fail_if_unavailable_does_not_apply_when_disabled() {
    // FR-073-08：enabled=false 時行為等同未啟用。
    let mut s = sb(false, fs_empty(), net_empty());
    s.os_sandbox_available = false;
    s.fail_if_unavailable = true;
    assert!(bash_deny_reason("echo hi", &s, &cwd(), Some(&home())).is_none());
}

#[test]
fn available_enforces_rules_with_fail_if_unavailable() {
    // failIfUnavailable=true 但 OS 層沙箱可用時，仍套用一般寫入／網路規則而非一律拒絕。
    let mut s = sb(true, fs_empty(), net_empty());
    s.os_sandbox_available = true;
    s.fail_if_unavailable = true;
    let c = cwd();
    let h = home();
    assert!(bash_deny_reason("touch ./ok.txt", &s, &c, Some(&h)).is_none());
    assert!(bash_deny_reason("touch $HOME/escape", &s, &c, Some(&h)).is_some());
    assert!(bash_deny_reason("curl https://example.com", &s, &c, Some(&h)).is_some());
}

#[test]
fn unavailable_notice_contains_required_phrase() {
    // AC-073-08：啟動警告可測試，斷言輸出含 "NO sandbox and NO path isolation"。
    assert!(super::SANDBOX_UNAVAILABLE_NOTICE.contains("NO sandbox and NO path isolation"));
}
