use super::*;

type Vars = [(&'static str, &'static str)];
const HTTP: [&str; 2] = ["HTTP_PROXY", "http_proxy"];
const HTTPS: [&str; 2] = ["HTTPS_PROXY", "https_proxy"];

fn env(vars: &Vars) -> impl Fn(&str) -> Option<OsString> {
    move |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.into())
}

fn use_url(url: &str, var: &'static str) -> Choice {
    Choice::Use(Url::parse(url).unwrap(), var)
}

fn blocked_url(name: &'static str) -> Choice {
    Choice::Blocked(InvalidProxy { name, reason: Reason::Url })
}

fn blocked_proto(name: &'static str) -> Choice {
    Choice::Blocked(InvalidProxy { name, reason: Reason::Protocol })
}

#[test]
fn accepted_values() {
    for (value, url) in [
        ("http://p:8080", "http://p:8080/"),
        ("https://u:s@p:8080/", "https://u:s@p:8080/"),
        ("p:8080", "http://p:8080/"),
        ("p", "http://p/"),
        (" p:8080/ ", "http://p:8080/"),
        ("http://u:a b@p:80", "http://u:a%20b@p/"),
        ("[::1]:3128", "http://[::1]:3128/"),
        ("socks5://p:1080", "socks5://p:1080"),
    ] {
        assert_eq!(parse(Some(OsStr::new(value))), Value::Usable(Url::parse(url).unwrap()), "{value}");
    }
    for value in ["", " ", "\t"] {
        assert_eq!(parse(Some(OsStr::new(value))), Value::Unset, "{value:?}");
    }
}

#[test]
fn rejected_values() {
    let values = ["http://", "http://p:port", "p:99999", "http://[::1", "http://a b:80", "http:/p:8080", "://p", "file:///p", ":8080"];
    for value in values {
        assert!(is_invalid_proxy_url(value), "{value}");
    }
}

#[cfg(unix)]
#[test]
fn a_value_that_is_not_utf8_is_rejected() {
    use std::os::unix::ffi::OsStrExt;
    assert_eq!(parse(Some(OsStr::from_bytes(b"http://p\xff"))), Value::Invalid);
}

/// `choose` 的表格測試，涵蓋 P1、P2、P3、P8、L3、K4、K5c、K6、K8、K9、K11、
/// SOCKS5:// 大寫、all_proxy=socks5:// 加 ALL_PROXY=http://、all_proxy 無效加可用的 ALL_PROXY、
/// ALL_PROXY=ftp:// → Direct。
#[test]
fn choose_table() {
    let cases: &[(&[(&str, &str)], Choice)] = &[
        // P1：https 端點，只設 HTTP_PROXY
        (&[("HTTP_PROXY", "http://p:8080")], use_url("http://p:8080/", "HTTP_PROXY")),
        // P2：http 端點，只設 HTTPS_PROXY
        (&[("HTTPS_PROXY", "http://p:8080")], use_url("http://p:8080/", "HTTPS_PROXY")),
        // P3：兩個都設，指向不同代理 → HTTPS_PROXY 勝
        (&[("HTTP_PROXY", "http://h:1"), ("HTTPS_PROXY", "http://s:2")], use_url("http://s:2/", "HTTPS_PROXY")),
        // P8：大小寫都設 → 小寫勝
        (&[("http_proxy", "http://l:1"), ("HTTP_PROXY", "http://u:2")], use_url("http://l:1/", "http_proxy")),
        // L3：ALL_PROXY 與 HTTP_PROXY 都設，https 端點 → HTTP_PROXY
        (&[("ALL_PROXY", "http://a:1"), ("HTTP_PROXY", "http://h:2")], use_url("http://h:2/", "HTTP_PROXY")),
        // K4：ALL_PROXY=socks5://，另設 HTTP_PROXY → HTTP_PROXY
        (&[("ALL_PROXY", "socks5://p:1080"), ("HTTP_PROXY", "http://h:2")], use_url("http://h:2/", "HTTP_PROXY")),
        // K5c：ALL_PROXY 無效，另設可用的 HTTP_PROXY → HTTP_PROXY
        (&[("ALL_PROXY", "http://a:port"), ("HTTP_PROXY", "http://h:2")], use_url("http://h:2/", "HTTP_PROXY")),
        // K6：HTTPS_PROXY=socks5:// → Blocked(Protocol)
        (&[("HTTPS_PROXY", "socks5://p:1080")], blocked_proto("HTTPS_PROXY")),
        // K8：HTTPS_PROXY=socks5://，另設可用的 ALL_PROXY → Blocked(Protocol)，不改用 ALL_PROXY
        (&[("HTTPS_PROXY", "socks5://p:1080"), ("ALL_PROXY", "http://a:1")], blocked_proto("HTTPS_PROXY")),
        // K9：all_proxy 與 ALL_PROXY 都設 → 小寫
        (&[("all_proxy", "http://l:1"), ("ALL_PROXY", "http://u:2")], use_url("http://l:1/", "all_proxy")),
        // K11：HTTP_PROXY=socks5:// → Blocked(Protocol)
        (&[("HTTP_PROXY", "socks5://p:1080")], blocked_proto("HTTP_PROXY")),
        // SOCKS5:// 大寫
        (&[("HTTP_PROXY", "SOCKS5://p:1080")], blocked_proto("HTTP_PROXY")),
        // all_proxy=socks5://，另設可用的 ALL_PROXY=http:// → 用 ALL_PROXY
        (&[("all_proxy", "socks5://p:1080"), ("ALL_PROXY", "http://a:1")], use_url("http://a:1/", "ALL_PROXY")),
        // all_proxy 無效，另設可用的 ALL_PROXY → 用 ALL_PROXY
        (&[("all_proxy", "http://a:port"), ("ALL_PROXY", "http://a:1")], use_url("http://a:1/", "ALL_PROXY")),
        // ALL_PROXY=ftp:// → Direct（協定不支援，略過）
        (&[("ALL_PROXY", "ftp://p:21")], Choice::Direct),
        // 沒有設定 → Direct
        (&[], Choice::Direct),
    ];
    for (vars, expected) in cases {
        assert_eq!(choose(&env(vars)), *expected, "{vars:?}");
    }
}

/// 空值與只有空白視為沒有設定；STARTUP_PROXY_VARS 的第一個非空值勝，ALL_PROXY 被忽略。
#[test]
fn own_variable_wins_over_all_proxy() {
    assert_eq!(choose(&env(&[])), Choice::Direct);
    assert_eq!(
        choose(&env(&[("ALL_PROXY", "http://a:1"), ("http_proxy", "http://h:2")])),
        use_url("http://h:2/", "http_proxy")
    );
    assert_eq!(
        choose(&env(&[("HTTPS_PROXY", " http://s:1 ")])),
        use_url("http://s:1/", "HTTPS_PROXY")
    );
    assert_eq!(choose(&env(&[("HTTP_PROXY", "http://")])), blocked_url("HTTP_PROXY"));
    assert_eq!(
        choose(&env(&[("ALL_PROXY", "http://a:1"), ("all_proxy", "http://")])),
        use_url("http://a:1/", "ALL_PROXY")
    );
}

/// `ALL_PROXY` 無法解析時依 FR-327-07 的順序，不分端點的協定。
#[test]
fn invalid_all_proxy_falls_back_in_order() {
    const BAD: (&str, &str) = ("ALL_PROXY", "http://a:port");
    assert_eq!(choose(&env(&[BAD])), blocked_url("ALL_PROXY"));
    assert_eq!(choose(&env(&[("all_proxy", "http://")])), blocked_url("all_proxy"));
    assert_eq!(choose(&env(&[BAD, ("HTTP_PROXY", "http://h:1")])), use_url("http://h:1/", "HTTP_PROXY"));
    assert_eq!(
        choose(&env(&[BAD, ("HTTP_PROXY", "http://h:1"), ("HTTPS_PROXY", "http://s:2")])),
        use_url("http://s:2/", "HTTPS_PROXY")
    );
    assert_eq!(
        choose(&env(&[BAD, ("HTTPS_PROXY", " "), ("http_proxy", "http://h:1")])),
        use_url("http://h:1/", "http_proxy")
    );
    assert_eq!(choose(&env(&[BAD, ("http_proxy", "http://")])), blocked_url("http_proxy"));
}

/// 讀得懂但會被 `reqwest` 略過的協定（socks* 等），不得變成直接連線；封鎖。
#[test]
fn ignored_schemes_are_blocked() {
    assert_eq!(choose(&env(&[("ALL_PROXY", "ftp://p:21")])), Choice::Direct);
    assert_eq!(choose(&env(&[("HTTP_PROXY", "socks5://p:1080")])), blocked_proto("HTTP_PROXY"));
}

/// `NO_PROXY` 的重組：以逗號或任何空白分隔，去掉空項目後以 `,` 重組。
#[test]
fn no_proxy_recombination() {
    let cases: &[(&str, Option<&str>)] = &[
        ("a.test 127.0.0.1", Some("a.test,127.0.0.1")),
        ("a.test,127.0.0.1", Some("a.test,127.0.0.1")),
        ("a.test , 127.0.0.1", Some("a.test,127.0.0.1")),
        ("a.test\n127.0.0.1", Some("a.test,127.0.0.1")),
        ("*", Some("*")),
        ("", None),
        ("   ", None),
    ];
    for (value, expected) in cases {
        let env = |name: &str| if name == "NO_PROXY" { Some(value.into()) } else { None };
        assert_eq!(no_proxy(&env), expected.map(|s| s.to_string()), "{value:?}");
    }
    // 小寫 no_proxy 優先
    let env = |name: &str| match name {
        "no_proxy" => Some("lower.test".into()),
        "NO_PROXY" => Some("UPPER.test".into()),
        _ => None,
    };
    assert_eq!(no_proxy(&env), Some("lower.test".to_string()));
    // `no_proxy` 為空白時，改看 `NO_PROXY`
    let env = |name: &str| match name {
        "no_proxy" => Some(" ".into()),
        "NO_PROXY" => Some("a.test".into()),
        _ => None,
    };
    assert_eq!(no_proxy(&env), Some("a.test".to_string()));
}

/// 每個變數有自己的主機名稱，錯誤可從 `reqwest` 取回。兩種原因都跑。
#[tokio::test]
async fn blocked_requests_report_the_variable() {
    for name in STARTUP_PROXY_VARS.into_iter().chain(ALL_VARS) {
        // Reason::Url
        for (scheme, build) in [("http", Proxy::http as fn(String) -> _), ("https", Proxy::https)] {
            let client = reqwest::Client::builder()
                .use_preconfigured_tls(crate::tls::client_config().as_ref().clone())
                .dns_resolver(Arc::new(Resolver::default()))
                .proxy(blocked_url(name).proxy(build).unwrap())
                .build()
                .unwrap();
            let error = client.get(format!("{scheme}://127.0.0.1:9/")).send().await.unwrap_err();
            assert_eq!(invalid_proxy(&error), Some(InvalidProxy { name, reason: Reason::Url }), "{scheme} {error:?}");
            assert!(describe_error(&error).starts_with(name));
        }
        // Reason::Protocol
        for (scheme, build) in [("http", Proxy::http as fn(String) -> _), ("https", Proxy::https)] {
            let client = reqwest::Client::builder()
                .use_preconfigured_tls(crate::tls::client_config().as_ref().clone())
                .dns_resolver(Arc::new(Resolver::default()))
                .proxy(blocked_proto(name).proxy(build).unwrap())
                .build()
                .unwrap();
            let error = client.get(format!("{scheme}://127.0.0.1:9/")).send().await.unwrap_err();
            assert_eq!(
                invalid_proxy(&error),
                Some(InvalidProxy { name, reason: Reason::Protocol }),
                "{scheme} {error:?}"
            );
            assert!(describe_error(&error).starts_with(name));
        }
    }
}

/// D-290：格式正確、但代理主機無法解析（DNS 失敗）時，錯誤要含變數名與格式、不含主機與帳號密碼，
/// 並且不是 `TransportError`，因此不進入重試。改為只設該變數（不再靠無效的 HTTP_PROXY 觸發）。
#[tokio::test]
async fn unresolvable_proxy_host_is_reported_without_retry() {
    // 主機名稱含大寫：`Url` 會正規化為小寫，reqwest 傳入的仍是原大小寫（D-290 退回原因）。
    const PROXY: &str = "http://fakeuser:fakepass@NoHost-D290.invalid:3128";
    for name in ["ALL_PROXY", "HTTPS_PROXY"] {
        let endpoint = "https://127.0.0.1:9/";
        let vars = [(name, PROXY)];
        let client = apply_with(
            reqwest::Client::builder().use_preconfigured_tls(crate::tls::client_config().as_ref().clone()),
            &env(&vars),
        )
        .build()
        .unwrap();
        let error = client.get(endpoint).send().await.unwrap_err();
        let what = format!("{name} {endpoint}");
        assert_eq!(invalid_proxy(&error), Some(InvalidProxy { name, reason: Reason::Url }), "{what}");
        let message = describe_error(&error);
        assert!(message.contains(name) && message.contains("http://proxy.example.com:8080"), "{what}：{message}");
        let lower = message.to_lowercase();
        for secret in ["nohost-d290", "fakeuser", "fakepass"] {
            assert!(!lower.contains(secret), "{what}：{message}");
        }
        let wrapped = crate::client_timeouts::ClientTimeouts::from_env().describe("request to", "127.0.0.1", &error);
        assert!(wrapped.downcast_ref::<crate::error::TransportError>().is_none(), "{what}");
        assert!(wrapped.downcast_ref::<InvalidProxy>().is_some(), "{what}");
    }
}

/// 整合：用 ommd 實際建立的 client（`client_builder()` → `apply_with`），
/// ALL_PROXY 指向 DNS 無法解析的主機。錯誤要回 `InvalidProxy`（不重試），
/// 訊息含變數名與正確格式，不含主機與帳密（D-245 K5）。
#[tokio::test]
async fn dns_unresolvable_all_proxy_reports_variable_without_retry() {
    unsafe { std::env::set_var("ALL_PROXY", "http://u245:pw245@nohost-d245.invalid:3128") };
    let client = crate::tls::client_builder().build().unwrap();
    let error = client.get("http://127.0.0.1:9/").send().await.unwrap_err();
    assert_eq!(
        invalid_proxy(&error),
        Some(InvalidProxy { name: "ALL_PROXY", reason: Reason::Url })
    );
    let message = describe_error(&error);
    assert!(message.contains("ALL_PROXY"), "訊息應含變數名：{message}");
    assert!(
        message.contains("http://proxy.example.com:8080"),
        "訊息應含正確格式：{message}"
    );
    let wrapped = crate::client_timeouts::ClientTimeouts::from_env().describe("request to", "127.0.0.1", &error);
    assert!(wrapped.downcast_ref::<InvalidProxy>().is_some(), "{message}");
    assert!(
        wrapped.downcast_ref::<crate::error::TransportError>().is_none(),
        "{message}"
    );
    let lower = message.to_lowercase();
    for secret in ["nohost-d245", "u245", "pw245"] {
        assert!(!lower.contains(secret), "{message}");
    }
    unsafe { std::env::remove_var("ALL_PROXY") };
}
