use super::*;

/// `H` 代表 `staging.example.com`。
fn check(rule: &str, hidden: &[&str], listed: &[&str]) {
    let full = |s: &str| s.replace('H', "staging.example.com");
    for (urls, want) in [(hidden, true), (listed, false)] {
        for url in urls {
            assert_eq!(url_matches(&full(rule), &full(url)), want, "規則 {rule} 對 {url}");
        }
    }
}

/// AC-115-10：含與不含 `*` 的規則對同一主機的各種寫法結果相同。
#[test]
fn ac115_10_same_target_spellings() {
    let hidden = [
        "https://H/api",
        "https://H:443/api",
        "https://H:0443/api",
        "https://H:/api",
        "https://H./api",
        "https://x@H/api",
        "https://x:y@H/api",
        "https://x:y@H.:443/api",
        "https://H/api?x=1",
        "https://H/api#f",
        "https://H/api/",
        "https://H/x/../api",
        "https://H/./api",
    ];
    let listed = ["https://H:8443/api", "http://H/api", "https://H@ok.test/api", "https://sub.H/api"];
    for rule in ["https://H/*", "https://H/api", "https://H/api/", "https://z@H/api", "https://H:443/api", "https://H./api"] {
        check(rule, &hidden, &listed);
    }
    // scheme、host 不分大小寫（不經 check：代號 `H` 會換掉 `HTTPS`）
    assert!(url_matches("https://staging.example.com/api", "HTTPS://STAGING.Example.com/api"));
    assert!(url_matches("HTTPS://STAGING.Example.com/*", "https://staging.example.com/api"));
    check("https://H/api", &[], &["https://H/api2", "https://H/api/v2", "https://H/API", "https://H//api", "https://H/%61pi"]);
}

#[test]
fn ac115_10_path_and_query() {
    // 沒有路徑：所有路徑；`/`：只有根路徑
    check("https://H", &["https://H", "https://H/", "https://H/api", "https://H/api/v2"], &["https://H:8443/api", "http://H"]);
    check("https://H/", &["https://H", "https://H/", "https://H/?x=1"], &["https://H/api"]);
    check("https://H/api?x=1", &["https://H/api?x=1"], &["https://H/api", "https://H/api?x=2"]);
    check("https://H/api/*", &["https://H/api/", "https://H/api/v2"], &["https://H/api", "https://H/api?x=1"]);
}

/// AC-115-18：主機變數為空字串時，規則比對該 scheme 的所有主機。
#[test]
fn ac115_18_empty_host_matches_every_host() {
    check("https:///*", &["https://H/api", "https://ok.test", "https://ok.test:8443/x?y=1"], &["http://H/api"]);
}

/// AC-295-13：白名單不忽略結尾的 `/` 與查詢字串；黑名單忽略。
#[test]
fn ac295_13_allowlist_paths_are_stricter() {
    let same = ["https://a.test/mcp", "https://u:p@a.test/mcp", "https://a.test:443/mcp"];
    let looser = ["https://a.test/mcp/", "https://a.test/mcp?x=1"];
    for url in same {
        assert!(url_allows("https://a.test/mcp", url), "{url}");
    }
    for url in looser {
        assert!(!url_allows("https://a.test/mcp", url), "{url}");
        assert!(url_matches("https://a.test/mcp", url), "{url}");
    }
    assert!(!url_allows("https://a.test/mcp/", "https://a.test/mcp"));
    for rule in ["https://a.test/*", "https://a.test"] {
        assert!(same.iter().chain(&looser).all(|url| url_allows(rule, url)), "{rule}");
    }
    assert!(url_allows("https://a.test/mcp?x=*", "https://a.test/mcp?x=1"));
    assert!(!url_allows("https://a.test/mcp?x=*", "https://a.test/mcp"));
}

#[test]
fn ac115_10_ports() {
    check(
        "https://*.example.com:8443/*",
        &["https://a.example.com:8443/api"],
        &["https://a.example.com/api", "https://a.example.com:9000/api"],
    );
    // OQ-6：明寫預設 port 等同沒寫，host 含 `*` 時比對所有 port
    for rule in ["https://*.example.com:443/*", "https://*.example.com/*"] {
        check(
            rule,
            &["https://a.example.com/api", "https://a.example.com:443/api", "https://a.example.com:8443/api"],
            &["http://a.example.com/api", "https://ok.test/api"],
        );
    }
    check("*://H/*", &["https://H/api", "http://H/api", "http://H:80/api"], &["http://H:443/api", "https://H:8443/api"]);
    check("*://H:*/*", &["https://H/api", "http://H:9/api", "https://H:8443/api"], &["https://ok.test/api"]);
    check("*://H:443/*", &["https://H/api", "http://H:443/api"], &["http://H/api"]);
    check("https://[::1]/*", &["https://[::1]:443/api"], &["https://[::1]:8443/api", "https://[::2]/api"]);
}

/// 變數未設時 host 為空，不得變成「比對全部」。
#[test]
fn empty_host_matches_nothing_real() {
    check("https:///*", &[], &["https://H/api", "https://ok.test/"]);
}

#[test]
fn dot_segments() {
    for (input, want) in [("/", "/"), ("/a/../b", "/b"), ("/../a", "/a"), ("/a/.", "/a/"), ("/a/b/..", "/a/"), ("//a", "//a"), ("/a/*", "/a/*")] {
        assert_eq!(simplify_dots(input), want, "{input}");
    }
}
