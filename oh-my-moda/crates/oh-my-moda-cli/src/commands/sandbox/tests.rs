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
        },
        excluded_commands: vec!["docker".to_string()],
        fail_if_unavailable: true,
        os_sandbox_available: true,
        allow_unsandboxed_commands: false,
        certificate_masking: SandboxCertificateMasking {
            paths: vec![std::path::PathBuf::from("~/.aws/credentials")],
        },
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

#[test]
fn is_command_excluded_matches_listed() {
    let s = full_settings();
    assert!(is_command_excluded("docker", &s.excluded_commands));
    assert!(!is_command_excluded("touch", &s.excluded_commands));
    // "*" 排除全部。
    assert!(is_command_excluded("anything", &["*".to_string()]));
}

#[test]
fn is_domain_allowed_matches_and_wildcard() {
    let s = full_settings();
    let allowed = &s.network.allowed_domains;
    assert!(is_domain_allowed("example.com", allowed));
    assert!(is_domain_allowed("api.github.com", allowed)); // *.github.com 符合子網域
    assert!(!is_domain_allowed("github.com", allowed)); // *.github.com 不符合 apex 本身
    assert!(!is_domain_allowed("evil.com", allowed));
    // 空清單全拒絕。
    assert!(!is_domain_allowed("example.com", &[]));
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

#[test]
fn run_enable_prints_enabled() {
    let s = full_settings();
    // 僅斷言不 panic；輸出內容由 run 印出。
    run(SandboxArgs {
        enable: true,
        disable: false,
    });
}

#[test]
fn run_disable_prints_warning() {
    let _s = full_settings();
    run(SandboxArgs {
        enable: false,
        disable: true,
    });
}
