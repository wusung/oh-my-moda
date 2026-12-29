//! Unit tests for `ommd sandbox` (REQ-073 / FR-073-01～08).

use super::*;
use oh_my_moda_config::settings::sandbox::{
    SandboxCertificateMasking, SandboxFilesystem, SandboxNetwork, SandboxSettings,
};

fn fs_settings(allow_write: Vec<&str>, deny_write: Vec<&str>, deny_read: Vec<&str>) -> SandboxFilesystem {
    SandboxFilesystem {
        allow_write: allow_write.into_iter().map(|s| s.to_string()).collect(),
        deny_write: deny_write.into_iter().map(|s| s.to_string()).collect(),
        deny_read: deny_read.into_iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    }
}

fn full_settings() -> SandboxSettings {
    SandboxSettings {
        enabled: true,
        filesystem: fs_settings(
            vec!["/tmp/allowed"],
            vec!["/home/user/secrets"],
            vec!["~/.ssh"],
        ),
        network: SandboxNetwork {
            proxy: Some("127.0.0.1:8080".to_string()),
            allowed_domains: vec!["example.com".to_string(), "*.github.com".to_string()],
            ..Default::default()
        },
        excluded_commands: vec!["docker".to_string()],
        fail_if_unavailable: true,
        allow_unsandboxed_commands: false,
        certificate_masking: SandboxCertificateMasking {
            paths: vec![std::path::PathBuf::from("~/.aws/credentials")],
        },
        ..Default::default()
    }
}

#[test]
fn sandbox_status_reflects_settings() {
    let s = full_settings();
    let st = sandbox_status(&s);
    assert!(st.enabled);
    assert!(st.fail_if_unavailable);
    assert!(!st.allow_unsandboxed_commands);
    assert!(st.excluded_commands.contains(&"docker".to_string()));
    assert!(st.allowed_domains.contains(&"example.com".to_string()));
    assert_eq!(st.proxy.as_deref(), Some("127.0.0.1:8080"));
    assert_eq!(st.cert_masking_paths.len(), 1);
}

/// 狀態顯示與 proxy 使用同一個比對函式（SA-336 審查 1 之後只留一個）。
#[cfg(target_os = "linux")]
#[test]
fn host_listed_matches_and_wildcard() {
    use oh_my_moda_agent::tool::sandbox::host_listed;
    let s = full_settings();
    let allowed = &s.network.allowed_domains;
    assert!(host_listed(allowed, "example.com"));
    assert!(host_listed(allowed, "api.github.com")); // *.github.com 符合子網域
    assert!(!host_listed(allowed, "github.com")); // *.github.com 不符合 apex 本身
    assert!(!host_listed(allowed, "evil.com"));
    // 空清單全拒絕。
    assert!(!host_listed(&[], "example.com"));
}

#[test]
fn status_never_shows_proxy_password() {
    // SA-336 審查 1：帳密隱藏；無法解析時不印原值。
    let mut s = full_settings();
    s.network.proxy = Some("http://someone:hunter2@proxy.test:3128".to_string());
    let shown = sandbox_status(&s).proxy.unwrap();
    assert!(!shown.contains("hunter2") && !shown.contains("someone"), "{shown}");
    assert_eq!(shown, "<帳密已隱藏>@proxy.test:3128");
    s.network.proxy = Some("https://someone:hunter2@proxy.test:443".to_string());
    let shown = sandbox_status(&s).proxy.unwrap();
    assert!(!shown.contains("hunter2") && !shown.contains("someone"), "{shown}");
    assert!(shown.contains("無法解析"), "{shown}");
}

#[test]
fn status_reports_network_flags_from_trusted_layers() {
    let mut s = full_settings();
    s.network.denied_domains = vec!["bad.example".to_string()];
    s.network.allow_all_unix_sockets = true;
    s.trusted.strict_allowlist = true;
    let st = sandbox_status(&s);
    assert_eq!(st.denied_domains, ["bad.example"]);
    assert!(st.allow_all_unix_sockets);
    assert!(st.strict_allowlist);
    assert!(!st.managed_domains_only);
}

#[test]
fn is_write_allowed_defaults_and_overrides() {
    let s = full_settings();
    let fs = &s.filesystem;
    let cwd = "/home/user/project";
    let tmp = "/home/user/tmp";
    // 工作目錄與暫存目錄預設可寫。
    assert!(is_write_allowed("/home/user/project/ok.txt", cwd, tmp, fs));
    assert!(is_write_allowed("/home/user/tmp/scratch", cwd, tmp, fs));
    // allowWrite 擴充。
    assert!(is_write_allowed("/tmp/allowed/extra", cwd, tmp, fs));
    // denyWrite 優先：即使在 allowWrite 內也拒絕。
    let deny_also_allow = SandboxFilesystem {
        allow_write: vec!["/home/user/secrets".to_string()],
        deny_write: vec!["/home/user/secrets".to_string()],
        deny_read: vec![],
        ..Default::default()
    };
    assert!(!is_write_allowed("/home/user/secrets/key", cwd, tmp, &deny_also_allow));
    // 其他路徑拒絕。
    assert!(!is_write_allowed("/etc/passwd", cwd, tmp, fs));
    assert!(!is_write_allowed("$HOME/test-sandbox-escape", cwd, tmp, fs));
}

#[test]
fn is_read_allowed_defaults_and_deny() {
    let s = full_settings();
    let fs = &s.filesystem;
    // 預設允許讀取。
    assert!(is_read_allowed("/home/user/project/ok.txt", fs));
    assert!(is_read_allowed("/etc/hostname", fs));
    // denyRead 命中即拒絕（REQ-073 denyRead）。
    assert!(is_read_allowed("/home/user/secrets/key", fs));
    assert!(!is_read_allowed("~/.ssh/id_rsa", fs));
    // deny_read 清空時全允許。
    let open = SandboxFilesystem {
        allow_write: vec![],
        deny_write: vec![],
        deny_read: vec![],
        ..Default::default()
    };
    assert!(is_read_allowed("/etc/passwd", &open));
}

#[test]
fn mask_certificate_is_deterministic_and_session_bound() {
    let v1 = mask_certificate("AKIAIOSFODNN7EXAMPLE", "sess-1");
    let v2 = mask_certificate("AKIAIOSFODNN7EXAMPLE", "sess-1");
    let v3 = mask_certificate("AKIAIOSFODNN7EXAMPLE", "sess-2");
    assert_eq!(v1, v2);
    assert_ne!(v1, v3);
    assert!(v1.starts_with("__OMMD_SANDBOX_CERT_"));
    assert!(v1.ends_with("__"));
    // 真值不洩漏進佔位符。
    assert!(!v1.contains("AKIAIOSFODNN7EXAMPLE"));
}
