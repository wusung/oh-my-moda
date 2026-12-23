use super::*;

/// 選到的 proxy 主機與 port；直接連線為 `None`。
fn pick(url: &str, vars: &[(&str, &str)]) -> Option<String> {
    let env = ProxyEnv::from_vars(|name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string()));
    match route(&Url::parse(url).unwrap(), &env).unwrap() {
        Route::Direct => None,
        Route::Proxy(url) => Some(format!("{}:{}", url.host_str().unwrap(), url.port_or_known_default().unwrap())),
    }
}

#[test]
fn chooses_the_variable_for_each_scheme() {
    let (http, https) = (("HTTP_PROXY", "http://a.invalid:1"), ("HTTPS_PROXY", "http://b.invalid:2"));
    for (url, vars, want) in [
        ("http://h.invalid/", vec![http, https], Some("a.invalid:1")),
        ("https://h.invalid/", vec![http, https], Some("b.invalid:2")),
        ("https://h.invalid/", vec![http], Some("a.invalid:1")), // P7
        ("http://h.invalid/", vec![https], None),
        ("http://h.invalid/", vec![("http_proxy", "c.invalid:3")], Some("c.invalid:3")),
        ("http://h.invalid/", vec![("HTTP_PROXY", " ")], None),
        ("http://h.invalid/", vec![("HTTP_PROXY", "https://d.invalid")], Some("d.invalid:443")),
        ("http://h.invalid/", vec![], None),
    ] {
        assert_eq!(pick(url, &vars).as_deref(), want, "{url} {vars:?}");
    }
}

#[test]
fn bypass_rules() {
    let direct = |url: &str, no_proxy: &str| pick(url, &[("HTTP_PROXY", "http://p.invalid"), ("NO_PROXY", no_proxy)]).is_none();
    for (url, no_proxy) in [
        ("http://localhost:1/", ""), ("http://LocalHost./", ""), ("http://127.9.9.9/", ""), ("http://[::1]/", ""),
        ("http://[::ffff:127.0.0.1]/", ""), ("http://h.invalid/", "*"), ("http://h.invalid./", "x, h.invalid"),
        ("http://a.h.invalid/", ".h.invalid"), ("http://10.1.2.3/", "10.0.0.0/8"), ("http://[fd12::1]/", "fd12::1"),
    ] {
        assert!(direct(url, no_proxy), "{url} {no_proxy}");
    }
    for (url, no_proxy) in [
        ("http://localhost.evil.invalid/", ""), ("http://10.1.2.3/", ""), ("http://nothh.invalid/", "h.invalid"),
        ("http://h.invalid/", "a.h.invalid"),
    ] {
        assert!(!direct(url, no_proxy), "{url} {no_proxy}");
    }
}

#[test]
fn basic_auth_decodes_the_url() {
    let auth = |url: &str| basic_auth(&Url::parse(url).unwrap()).map(|v| v.to_str().unwrap().to_string());
    assert_eq!(auth("http://h.invalid/"), None);
    assert_eq!(auth("http://us%40er:pa%3Ass@h.invalid/").as_deref(), Some("Basic dXNAZXI6cGE6c3M="));
    assert_eq!(auth("http://user@h.invalid/").as_deref(), Some("Basic dXNlcjo="));
}
