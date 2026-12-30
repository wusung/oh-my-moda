use super::*;

#[test]
fn no_warnings_when_clean_env() {
    let env: fn(&str) -> Option<OsString> = |_| None;
    assert_eq!(notices(env), Vec::<String>::new());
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
    let out = notices(env);
    assert_eq!(out.len(), 1);
    assert!(out[0].contains("all_proxy"));
    assert!(out[0].contains("unsupported proxy protocol"));
    assert!(!out[0].contains("socks5://p:1080")); // 訊息不含變數的值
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
    let out = notices(env);
    assert_eq!(out.len(), 1);
    assert!(out[0].contains("NODE_TLS_REJECT_UNAUTHORIZED=0 is not supported"));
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
    assert_eq!(notices(env), Vec::<String>::new());
}

#[test]
fn both_warnings() {
    let env: fn(&str) -> Option<OsString> = |name| match name {
        "all_proxy" => Some("socks5://p:1080".into()),
        "NODE_TLS_REJECT_UNAUTHORIZED" => Some("0".into()),
        _ => None,
    };
    let out = notices(env);
    assert_eq!(out.len(), 2);
    assert!(out[0].contains("all_proxy"));
    assert!(out[1].contains("NODE_TLS_REJECT_UNAUTHORIZED=0 is not supported"));
}
