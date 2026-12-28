use super::*;

#[test]
fn host_is_lowercase_without_port_trailing_dot_or_userinfo() {
    assert_eq!(host_of("https://Example.COM:8443/a").as_deref(), Some("example.com"));
    assert_eq!(host_of("https://example.com./x").as_deref(), Some("example.com"));
    assert_eq!(host_of("https://trusted@evil.example/").as_deref(), Some("evil.example"));
    assert_eq!(host_of("http://127.0.0.1:9/").as_deref(), Some("127.0.0.1"));
}

#[test]
fn unresolvable_or_hostless_urls_have_no_host() {
    for url in ["", "not a url", "file:///etc/hosts", "data:text/plain,x"] {
        assert_eq!(host_of(url), None, "{url:?}");
    }
}

#[test]
fn plain_domain_matches_only_itself() {
    assert!(matches("x.com", "x.com"));
    assert!(!matches("x.com", "a.x.com"));
    assert!(!matches("x.com", "evilx.com"));
}

#[test]
fn wildcard_matches_subdomains_only() {
    assert!(matches("*.x.com", "a.x.com"));
    assert!(matches("*.x.com", "a.b.x.com"));
    assert!(!matches("*.x.com", "x.com"));
    assert!(!matches("*.x.com", "evilx.com"));
    assert!(!matches("*.x.com", "a.x.com.evil"));
}

#[test]
fn pattern_is_normalized() {
    assert_eq!(domain_pattern("domain:X.com.").as_deref(), Some("x.com"));
    assert_eq!(domain_pattern("Bash(ls)"), None);
}

#[test]
fn rule_host_uses_the_same_normalization_as_the_url() {
    assert_eq!(domain_pattern("domain:例子.tw").as_deref(), Some("xn--fsqu00a.tw"));
    assert_eq!(domain_pattern("domain:*").as_deref(), Some("*"));
    assert!(matches(&domain_pattern("domain:*").unwrap(), "anything.example"));
    assert_eq!(domain_pattern("domain:*.例子.tw").as_deref(), Some("*.xn--fsqu00a.tw"));
    assert_eq!(host_of("https://[::1]/").as_deref(), domain_pattern("domain:[0:0:0:0:0:0:0:1]").as_deref());
}
