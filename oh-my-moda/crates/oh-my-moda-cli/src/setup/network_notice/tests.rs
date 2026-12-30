use super::*;

#[test]
fn no_warnings_when_clean_env() {
    let env: fn(&str) -> Option<OsString> = |_| None;
    assert_eq!(network_notice(env), None);
}

#[test]
fn skipped_all_proxy_warning() {
    let env: fn(&str) -> Option<OsString> = |name| {
        if name == "all_proxy" {
            Some("socks5://p:1080".into())
        } else {
            None
        }
    };
    let out = network_notice(env).unwrap();
    assert!(out.contains("all_proxy"));
    assert!(out.contains("unsupported proxy protocol"));
    assert!(!out.contains("socks5://p:1080")); // 訊息不含變數的值
}

#[test]
fn node_tls_reject_unauthorized_zero_warning() {
    let env: fn(&str) -> Option<OsString> = |name| {
        if name == "NODE_TLS_REJECT_UNAUTHORIZED" {
            Some("0".into())
        } else {
            None
        }
    };
    let out = network_notice(env).unwrap();
    assert!(out.contains("NODE_TLS_REJECT_UNAUTHORIZED=0 is not supported"));
}

#[test]
fn node_tls_reject_unauthorized_one_no_warning() {
    let env: fn(&str) -> Option<OsString> = |name| {
        if name == "NODE_TLS_REJECT_UNAUTHORIZED" {
            Some("1".into())
        } else {
            None
        }
    };
    assert_eq!(network_notice(env), None);
}

#[test]
fn only_once_per_process() {
    let env: fn(&str) -> Option<OsString> = |name| {
        if name == "all_proxy" {
            Some("socks5://p:1080".into())
        } else {
            None
        }
    };
    assert!(network_notice(env).is_some());
    assert_eq!(network_notice(env), None);
}
