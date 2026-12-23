use super::*;

fn allowed(pattern: &str, url: &str) -> bool {
    permits(Some(&[pattern.to_string()]), &Url::parse(url).unwrap())
}

#[test]
fn accepted() {
    for (pattern, url) in [
        ("*", "https://any.invalid:8443/x?y"),
        ("http://LOCALHOST.:*", "http://localhost:19481/hook?x=1"), // CC 實測
        ("http://127.0.0.1:*", "http://127.0.0.1:1/"),
        ("http://127.0.0.1:*", "http://user:pw@127.0.0.1:1/x"),
        ("http://127.1:*", "http://2130706433:1/"),
        ("https://hooks.example/*", "https://HOOKS.example./a/b?c=d"),
        ("https://hooks.example/*", "https://hooks.example:443/"),
        ("https://hooks.example:443/*", "https://hooks.example/a"),
        ("https://hooks.example", "https://hooks.example/"),
        ("https://*.example/*", "https://a.b.example/x"),
        ("https://*", "https://any.invalid:8443/x"),
        ("*://h.example/a", "http://h.example/a"),
        ("http://h.example:80*/x", "http://h.example:8080/x"),
        ("http://h.example/a/*/c", "http://h.example/a/b/b/c"),
        ("http://h.example/a?k=*", "http://h.example/a?k=v"),
        ("http://h.example?k=*", "http://h.example/?k=v"),
        ("http://h.example/a", "http://h.example/a#frag"),
        ("http://[::1]:*", "http://[0:0:0:0:0:0:0:1]:8080/x"),
        ("http://[::1]/*", "http://[::1]/x"),
        ("http://user@h.example/*", "http://h.example/x"),
        ("https://bücher.example/*", "https://xn--bcher-kva.example/x"),
    ] {
        assert!(allowed(pattern, url), "{pattern} 應符合 {url}");
    }
}

#[test]
fn rejected() {
    for (pattern, url) in [
        ("http://127.0.0.1:*", "http://127.0.0.1:1@evil.invalid/"),
        ("http://127.0.0.1:*", "http://127.0.0.1@evil.invalid:80/"),
        ("http://127.0.0.1:*", "https://127.0.0.1:1/"),
        ("http://allowed.example*", "http://evil.invalid/allowed.example"),
        ("http://allowed.example/*", "http://allowed.example.evil.invalid/"),
        ("http://allowed.example/*", "http://evil.invalid/http://allowed.example/"),
        ("http://allowed.example/*", "http://evil.invalid\\@allowed.example/"),
        ("http://allowed.example/*", "http://evil.invalid?@allowed.example/"),
        ("http://allowed.example/*", "http://evil.invalid#@allowed.example/"),
        ("http://allowed.example/*", "http://allowed.example:8080/"),
        ("http://allowed.example/*", "http://allowed%2eexample.evil.invalid/"),
        ("https://*.example/*", "https://example/"),
        ("https://*.example/*", "https://evil.invalid/.example/"),
        ("https://*.example/*", "https://x.example@evil.invalid/"),
        ("http://h.example/hooks/*", "http://h.example/hooks/../admin"),
        ("http://h.example/hooks/*", "http://h.example/hooks/%2e%2e/admin"),
        ("http://h.example/hooks/*", "http://h.example/hooks/..%2fadmin"),
        ("http://h.example/hooks/*", "http://h.example/hooks/%252e%252e%252fadmin"),
        ("http://h.example/hooks/*", "http://h.example/hooks/..%5cadmin"),
        ("http://h.example/hooks/*", "http://h.example/hooks\\..\\admin"),
        ("http://h.example/a", "http://h.example/A"),
        ("http://h.example/a", "http://h.example/a?x"),
        ("http://h.example", "http://h.example/a"),
        ("h.example/*", "http://h.example/a"),
        ("http://", "http://h.example/"),
        ("", "http://h.example/"),
    ] {
        assert!(!allowed(pattern, url), "{pattern} 不應符合 {url}");
    }
}

#[test]
fn unset_allows_everything_and_empty_allows_nothing() {
    let url = Url::parse("http://127.0.0.1/").unwrap();
    assert!(permits(None, &url));
    assert!(!permits(Some(&[]), &url));
    assert!(permits(Some(&["http://x.invalid/*".to_string(), "http://127.0.0.1/*".to_string()]), &url));
}

#[test]
fn glob_is_anchored_at_both_ends() {
    for (pattern, text, want) in [
        ("a*b", "ab", true), ("a*b", "axxb", true), ("a*b", "abx", false), ("a*b*c", "a1b2c", true),
        ("a*bc", "abcbc", true), ("ab*ba", "aba", false), ("*a*", "bab", true), ("**", "", true), ("a", "ab", false),
    ] {
        assert_eq!(glob(pattern, text), want, "{pattern} {text}");
    }
}
