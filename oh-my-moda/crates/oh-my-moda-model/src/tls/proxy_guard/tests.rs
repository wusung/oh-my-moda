use super::*;

type Vars = [(&'static str, &'static str)];
const HTTP: [&str; 2] = ["HTTP_PROXY", "http_proxy"];
const HTTPS: [&str; 2] = ["HTTPS_PROXY", "https_proxy"];

fn env(vars: &Vars) -> impl Fn(&str) -> Option<OsString> {
    move |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.into())
}

/// (http 端點, https 端點) 的選擇。
fn pick(vars: &Vars) -> (Choice, Choice) {
    (choose(HTTP, &env(vars)), choose(HTTPS, &env(vars)))
}

fn both(url: &str) -> (Choice, Choice) {
    (Choice::Use(Url::parse(url).unwrap()), Choice::Use(Url::parse(url).unwrap()))
}

fn blocked(name: &'static str) -> Choice {
    Choice::Blocked(InvalidProxy(name))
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

/// 讀得懂時不接手，選擇規則維持 `reqwest` 的現況。
#[test]
fn takes_over_only_when_reqwest_would_misread() {
    let reads = |vars: &Vars| reqwest_reads_all(&env(vars));
    for value in ["", " ", "p", "p:8080", "http://u:s@p:8080", "https://p/", "socks5://p:1080"] {
        assert!(reads(&[("HTTP_PROXY", value)]), "{value:?}");
    }
    assert!(reads(&[("HTTPS_PROXY", "http://a:1"), ("https_proxy", ""), ("ALL_PROXY", "http://b:2")]));
    for value in [" http://p:80", "p:8080/", "http://u:a b@p:80", "http://u:a@b@p:80", "http://p:port", "ftp://p:21"] {
        assert!(!reads(&[("all_proxy", value)]), "{value:?}");
    }
    assert!(!reads(&[("HTTP_PROXY", ""), ("http_proxy", "http://p:80")]), "大寫為空值時仍要使用小寫");
}

#[test]
fn own_variable_wins_over_all_proxy() {
    let proxy = |url: &str| Choice::Use(Url::parse(url).unwrap());
    assert_eq!(pick(&[]), (Choice::Direct, Choice::Direct));
    assert_eq!(pick(&[("ALL_PROXY", "http://a:1"), ("http_proxy", "http://h:2")]), (proxy("http://h:2"), proxy("http://a:1")));
    assert_eq!(pick(&[("HTTPS_PROXY", " http://s:1 ")]), (Choice::Direct, proxy("http://s:1")));
    assert_eq!(pick(&[("HTTP_PROXY", "http://")]), (blocked("HTTP_PROXY"), Choice::Direct));
    assert_eq!(pick(&[("ALL_PROXY", "http://a:1"), ("all_proxy", "http://")]), both("http://a:1"));
}

/// `ALL_PROXY` 無法解析時依 FR-327-07 的順序，不分端點的協定。
#[test]
fn invalid_all_proxy_falls_back_in_order() {
    const BAD: (&str, &str) = ("ALL_PROXY", "http://a:port");
    assert_eq!(pick(&[BAD]), (blocked("ALL_PROXY"), blocked("ALL_PROXY")));
    assert_eq!(pick(&[("all_proxy", "http://")]), (blocked("all_proxy"), blocked("all_proxy")));
    assert_eq!(pick(&[BAD, ("HTTP_PROXY", "http://h:1")]), both("http://h:1"));
    assert_eq!(pick(&[BAD, ("HTTP_PROXY", "http://h:1"), ("HTTPS_PROXY", "http://s:2")]), both("http://s:2"));
    assert_eq!(pick(&[BAD, ("HTTPS_PROXY", " "), ("http_proxy", "http://h:1")]), both("http://h:1"));
    assert_eq!(pick(&[BAD, ("http_proxy", "http://")]), (blocked("http_proxy"), blocked("http_proxy")));
}

/// 讀得懂但會被 `reqwest` 略過的協定，不得變成直接連線；`socks5` 交給它回報不支援。
#[test]
fn ignored_schemes_are_blocked() {
    assert_eq!(pick(&[("ALL_PROXY", "ftp://p:21")]).0, blocked("ALL_PROXY"));
    assert_eq!(pick(&[("HTTP_PROXY", "socks5://p:1080")]).0, Choice::Use(Url::parse("socks5://p:1080").unwrap()));
}

/// 每個變數有自己的主機名稱，錯誤可從 `reqwest` 取回。
#[tokio::test]
async fn blocked_requests_report_the_variable() {
    for name in STARTUP_PROXY_VARS.into_iter().chain(ALL_VARS) {
        for (scheme, build) in [("http", Proxy::http as fn(String) -> _), ("https", Proxy::https)] {
            let client = reqwest::Client::builder()
                .use_preconfigured_tls(crate::tls::client_config().as_ref().clone())
                .dns_resolver(Arc::new(Resolver::default()))
                .proxy(blocked(name).proxy(build).unwrap())
                .build()
                .unwrap();
            let error = client.get(format!("{scheme}://127.0.0.1:9/")).send().await.unwrap_err();
            assert_eq!(invalid_proxy(&error), Some(InvalidProxy(name)), "{scheme} {error:?}");
            assert!(describe_error(&error).starts_with(name));
        }
    }
}

/// D-290：格式正確、但代理主機無法解析（DNS 失敗）時，錯誤要含變數名與格式、不含主機與帳號密碼，
/// 並且不是 `TransportError`，因此不進入重試。這裡走「明確設定代理」的分支；`reqwest` 自行讀取環境變數的
/// 分支（ALL_PROXY 格式正確時）由 CLI 測試 `d245_invalid_all_proxy` 端到端驗證。
#[tokio::test]
async fn unresolvable_proxy_host_is_reported_without_retry() {
    // 主機名稱含大寫：`Url` 會正規化為小寫，reqwest 傳入的仍是原大小寫（D-290 退回原因）。
    const PROXY: &str = "http://fakeuser:fakepass@NoHost-D290.invalid:3128";
    // `HTTP_PROXY` 無效使 `reqwest` 讀不懂，改由這裡選擇代理；https 端點只會用到第一個變數。
    for (name, vars) in [
        ("ALL_PROXY", [("ALL_PROXY", PROXY), ("HTTP_PROXY", "http://")]),
        ("HTTPS_PROXY", [("HTTPS_PROXY", PROXY), ("HTTP_PROXY", "http://")]),
    ] {
        let endpoint = "https://127.0.0.1:9/";
        let client = apply_with(
            reqwest::Client::builder().use_preconfigured_tls(crate::tls::client_config().as_ref().clone()),
            &env(&vars),
        )
        .build()
        .unwrap();
        let error = client.get(endpoint).send().await.unwrap_err();
        let what = format!("{name} {endpoint}");
        assert_eq!(invalid_proxy(&error), Some(InvalidProxy(name)), "{what}");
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
