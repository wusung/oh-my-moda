//! D-115：重新導向判斷的純函式測試。

use super::*;

fn url(s: &str) -> Url {
    Url::parse(s).unwrap()
}

fn follows(origin: &str, next: &str) -> bool {
    may_follow(&url(origin), &url(next))
}

#[test]
fn same_origin_is_followed() {
    assert!(follows("https://api.example/v1/messages", "https://api.example/other?x=1"));
    assert!(follows("http://127.0.0.1:4000/a", "http://127.0.0.1:4000/b"));
    assert!(follows("http://[::1]:4000/a", "http://[::1]:4000/b"));
}

#[test]
fn host_case_and_explicit_default_port_are_equivalent() {
    assert!(follows("https://API.Example/a", "https://api.example/a"));
    assert!(follows("https://api.example/a", "https://api.example:443/a"));
    assert!(follows("http://api.example:80/a", "http://api.example/a"));
}

#[test]
fn different_host_or_port_is_refused() {
    assert!(!follows("https://api.example/a", "https://evil.example/a"));
    assert!(!follows("https://api.example/a", "https://sub.api.example/a"));
    assert!(!follows("https://api.example/a", "https://api.example@evil.example/a"));
    assert!(!follows("http://127.0.0.1:4000/a", "http://127.0.0.1:4001/a"));
    assert!(!follows("https://api.example/a", "https://api.example:8443/a"));
}

#[test]
fn https_upgrade_is_followed_and_downgrade_is_refused() {
    assert!(follows("http://api.example/a", "https://api.example/a"));
    assert!(follows("http://api.example:8080/a", "https://api.example:8080/a"));
    assert!(!follows("http://api.example:8080/a", "https://api.example/a"));
    assert!(!follows("http://api.example/a", "https://api.example:8443/a"));
    assert!(!follows("http://api.example/a", "https://evil.example/a"));
    assert!(!follows("https://api.example/a", "http://api.example/a"));
    assert!(!follows("https://api.example:8443/a", "http://api.example:8443/a"));
    assert!(!follows("https://api.example/a", "ftp://api.example:443/a"));
}

#[test]
fn every_hop_is_compared_with_the_original_request() {
    // http:80 → https:443 → https:443 可跟隨；第二跳換埠則以原始請求判定並拒絕。
    let chain = [url("http://api.example/a"), url("https://api.example/b")];
    assert_eq!(check(&chain, &url("https://api.example/c")), Ok(()));
    let refused = check(&chain, &url("https://api.example:8443/c")).unwrap_err();
    assert_eq!(
        refused,
        RedirectRefused::CrossOrigin {
            from: "http://api.example:80".into(),
            to: "https://api.example:8443".into(),
        }
    );
}

#[test]
fn hop_limit_is_kept() {
    let next = url("https://api.example/loop");
    assert_eq!(check(&vec![next.clone(); MAX_REDIRECTS], &next), Ok(()));
    assert_eq!(
        check(&vec![next.clone(); MAX_REDIRECTS + 1], &next),
        Err(RedirectRefused::TooMany { host: "https://api.example:443".into() })
    );
}

#[test]
fn message_shows_only_scheme_host_and_port() {
    let origin = url("https://user:pw@api.example/v1?key=secret-a");
    let next = url("https://u2:pw2@evil.example/steal?token=secret-b");
    let text = check(&[origin], &next).unwrap_err().to_string();
    assert!(text.contains("https://evil.example:443"), "{text}");
    for hidden in ["pw", "secret", "steal", "user"] {
        assert!(!text.contains(hidden), "{text}");
    }
}
