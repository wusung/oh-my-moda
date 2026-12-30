//! SA-376（REQ-327 FR-327-07～10、OQ-1）：代理選擇整合測試。
//!
//! 對照表格見交接單「測試」一節（commit 1 整合測試，第 1～14 列）。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, Sandbox, Session, Stub, REPLY};
use serde_json::json;

/// `https` 端點 URL：把 Stub 的 `http://` 換成 `https://`。
fn https_url(endpoint: &Stub) -> String {
    endpoint.url().replace("http://", "https://")
}

/// 斷言：exit 1，stdout 空，stderr 含變數名與格式，兩個 stub 都沒有連線。
#[track_caller]
fn assert_blocked(name: &str, out: &Output, stubs: [&Stub; 2]) {
    assert_eq!(out.code, Some(1), "{name}：{}", out.stderr);
    assert!(out.stdout.is_empty(), "{name}：{}", out.stdout);
    for stub in stubs {
        assert!(stub.seen().is_empty(), "{name}：{:?}", stub.seen());
    }
}

/// 第 1 列（P1）：`https` 端點，只設 `HTTP_PROXY` → 代理收到 `CONNECT`，端點 0 連線，exit 1。
#[test]
fn p1_https_only_http_proxy() {
    let (endpoint, proxy) = (Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&https_url(&endpoint)).with("HTTP_PROXY", &proxy.url());
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert!(endpoint.seen().is_empty(), "endpoint：{:?}", endpoint.seen());
    assert!(!proxy.seen().is_empty(), "proxy 應收到 CONNECT");
    assert!(proxy.seen()[0].starts_with("CONNECT 127.0.0.1:"), "{:?}", proxy.seen());
}

/// 第 2 列（P2）：`http` 端點，只設 `HTTPS_PROXY` → exit 0，只有代理收到。
#[test]
fn p2_http_only_https_proxy() {
    let (endpoint, proxy) = (Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&endpoint.url()).with("HTTPS_PROXY", &proxy.url());
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains(REPLY), "{}", out.stdout);
    assert!(endpoint.seen().is_empty(), "endpoint：{:?}", endpoint.seen());
    assert!(!proxy.seen().is_empty(), "proxy");
}

/// 第 3 列（P3）：兩個都設，指向不同代理；`http`、`https` 端點各一次 → 只有 `HTTPS_PROXY` 的代理收到。
#[test]
fn p3_both_different_proxies() {
    let cases: &[(&str, &str)] = &[("http", "http"), ("https", "https")];
    for (scheme, _) in cases {
        let (endpoint, proxy_http, proxy_https) = (Stub::start(), Stub::start(), Stub::start());
        let url = if *scheme == "https" { https_url(&endpoint) } else { endpoint.url() };
        let sandbox = Sandbox::new(&url)
            .with("HTTP_PROXY", &proxy_http.url())
            .with("HTTPS_PROXY", &proxy_https.url());
        let out = sandbox.run(&["-p", "go"]);
        let what = format!("{scheme} 端點");
        assert_eq!(out.code, Some(0), "{what}：{}", out.stderr);
        assert!(proxy_https.seen().iter().any(|s| !s.is_empty()), "{what}：{:?}", proxy_https.seen());
        assert!(proxy_http.seen().is_empty(), "{what}：{:?}", proxy_http.seen());
        assert!(endpoint.seen().is_empty(), "{what}：{:?}", endpoint.seen());
    }
}

/// 第 4 列（P8、K9）：四個變數與 `ALL_PROXY` 各自大小寫都設不同代理 → 只有小寫的代理收到。
#[test]
fn p8_k9_case_insensitive_lowercase_wins() {
    let (endpoint, proxy_lower, proxy_upper) = (Stub::start(), Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&endpoint.url())
        .with("https_proxy", &proxy_lower.url())
        .with("HTTPS_PROXY", &proxy_upper.url())
        .with("http_proxy", &proxy_lower.url())
        .with("HTTP_PROXY", &proxy_upper.url())
        .with("all_proxy", &proxy_lower.url())
        .with("ALL_PROXY", &proxy_upper.url());
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains(REPLY), "{}", out.stdout);
    assert!(!proxy_lower.seen().is_empty(), "小寫代理：{:?}", proxy_lower.seen());
    assert!(proxy_upper.seen().is_empty(), "大寫代理：{:?}", proxy_upper.seen());
    assert!(endpoint.seen().is_empty(), "endpoint：{:?}", endpoint.seen());
}

/// 第 5 列（L3）：`ALL_PROXY` 與 `HTTP_PROXY`，`https` 端點 → 只有 `HTTP_PROXY` 的代理收到。
#[test]
fn l3_all_proxy_and_http_proxy_https() {
    let (endpoint, proxy_all, proxy_http) = (Stub::start(), Stub::start(), Stub::start());
    let url = https_url(&endpoint);
    let sandbox = Sandbox::new(&url)
        .with("ALL_PROXY", &proxy_all.url())
        .with("HTTP_PROXY", &proxy_http.url());
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(proxy_http.seen().iter().any(|s| !s.is_empty()), "{:?}", proxy_http.seen());
    assert!(proxy_all.seen().is_empty(), "{:?}", proxy_all.seen());
    assert!(endpoint.seen().is_empty(), "{:?}", endpoint.seen());
}

/// 第 6 列：`NO_PROXY` 為 `"a.test 127.0.0.1"`、`"a.test,127.0.0.1"`、`"*"` → 代理 0 個且 exit 0；
/// 對照 `"a.test b.test"` → 代理收到。
#[test]
fn p4_no_proxy_forms() {
    for (no_proxy, expect_proxy) in [
        ("a.test 127.0.0.1", false),
        ("a.test,127.0.0.1", false),
        ("*", false),
        ("a.test b.test", true),
    ] {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let sandbox = Sandbox::new(&endpoint.url()).with("HTTP_PROXY", &proxy.url()).with("NO_PROXY", no_proxy);
        let out = sandbox.run(&["-p", "go"]);
        let what = format!("NO_PROXY={no_proxy:?}");
        assert_eq!(out.code, Some(0), "{what}：{}", out.stderr);
        if expect_proxy {
            assert!(!proxy.seen().is_empty(), "{what}：{:?}", proxy.seen());
        } else {
            assert!(proxy.seen().is_empty(), "{what}：{:?}", proxy.seen());
        }
        assert!(endpoint.seen().is_empty(), "{what}：{:?}", endpoint.seen());
    }
}

/// 第 7 列：端點 `http://localhost:<埠>`；有無 `NO_PROXY=localhost` → 沒有 → 代理收到；有 → 代理 0 個。
#[test]
fn l1_localhost_no_proxy() {
    // 沒有 NO_PROXY → 代理收到
    let (endpoint, proxy) = (Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&format!("http://localhost:{}", endpoint.port)).with("HTTP_PROXY", &proxy.url());
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(!proxy.seen().is_empty(), "{:?}", proxy.seen());

    // 有 NO_PROXY=localhost → 代理 0 個
    let (endpoint2, proxy2) = (Stub::start(), Stub::start());
    let url2 = format!("http://localhost:{}", endpoint2.port);
    let sandbox2 = Sandbox::new(&url2)
        .with("HTTP_PROXY", &proxy2.url())
        .with("NO_PROXY", "localhost");
    let out2 = sandbox2.run(&["-p", "go"]);
    assert_eq!(out2.code, Some(0), "{}", out2.stderr);
    assert!(proxy2.seen().is_empty(), "{:?}", proxy2.seen());
}

/// 第 8 列：`ALL_PROXY`、`all_proxy` 為 `socks5://`、`SOCKS5://`、`ftp://` → exit 0，端點直接收到；
/// stderr 含變數名的警告恰好一行。
#[test]
fn k1_k2_k10_unsupported_protocol_ignored() {
    for (name, value) in [("ALL_PROXY", "socks5://p:1080"), ("all_proxy", "SOCKS5://p:1080"), ("ALL_PROXY", "ftp://p:21")] {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let sandbox = Sandbox::new(&endpoint.url()).with(name, value);
        let out = sandbox.run(&["-p", "go"]);
        let what = format!("{name}={value}");
        assert_eq!(out.code, Some(0), "{what}：{}", out.stderr);
        assert!(out.stdout.contains(REPLY), "{what}：{}", out.stdout);
        assert!(endpoint.seen().iter().any(|s| !s.is_empty()), "{what}：{:?}", endpoint.seen());
        assert!(proxy.seen().is_empty(), "{what}：{:?}", proxy.seen());
        // stderr 恰好一行警告，含變數名
        let warning_lines: Vec<&str> = out.stderr.lines().filter(|l| l.contains("warning")).collect();
        assert_eq!(warning_lines.len(), 1, "{what}：{:?}", warning_lines);
        assert!(warning_lines[0].contains(name), "{what}：{:?}", warning_lines);
        // 訊息不含變數的值
        assert!(!out.stderr.contains("socks5://p:1080") && !out.stderr.contains("SOCKS5://p:1080") && !out.stderr.contains("ftp://p:21"), "{what}：{}", out.stderr);
    }
}

/// 第 9 列（K4）：`ALL_PROXY=socks5://`，另設 `HTTP_PROXY` → 只有該代理收到。
#[test]
fn k4_all_proxy_socks_plus_http_proxy() {
    let (endpoint, proxy_http) = (Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&endpoint.url())
        .with("ALL_PROXY", "socks5://p:1080")
        .with("HTTP_PROXY", &proxy_http.url());
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains(REPLY), "{}", out.stdout);
    assert!(!proxy_http.seen().is_empty(), "{:?}", proxy_http.seen());
    assert!(endpoint.seen().is_empty(), "{:?}", endpoint.seen());
}

/// 第 10 列（K6、K8、K11）：四個變數各為 `socks5://`、`SOCKS5://`，另設可用的 `ALL_PROXY` → exit 1；
/// 端點與代理都 0 個；訊息含變數名與 `unsupported proxy protocol`；沒有 `retrying`。
#[test]
fn k6_k8_k11_all_socks5_fails() {
    for (name, value) in [
        ("HTTPS_PROXY", "socks5://p:1080"),
        ("HTTP_PROXY", "SOCKS5://p:1080"),
    ] {
        let (endpoint, proxy_all) = (Stub::start(), Stub::start());
        let url = https_url(&endpoint);
        let sandbox = Sandbox::new(&url)
            .with(name, value)
            .with("ALL_PROXY", &proxy_all.url());
        let out = sandbox.run(&["-p", "go"]);
        let what = format!("{name}={value}");
        assert_eq!(out.code, Some(1), "{what}：{}", out.stderr);
        assert!(endpoint.seen().is_empty(), "{what}：{:?}", endpoint.seen());
        assert!(proxy_all.seen().is_empty(), "{what}：{:?}", proxy_all.seen());
        let all = format!("{}{}", out.stdout, out.stderr);
        assert!(all.contains(name), "{what}：{all}");
        assert!(all.contains("unsupported proxy protocol"), "{what}：{all}");
        assert!(!all.to_lowercase().contains("retrying"), "{what}：{all}");
    }
}

/// 第 11 列（K7）：第 10 項加 `NO_PROXY` 涵蓋端點 → exit 0，直接連線。
#[test]
fn k7_no_proxy_covers_endpoint() {
    let (endpoint, proxy_all) = (Stub::start(), Stub::start());
    let url = https_url(&endpoint);
    let sandbox = Sandbox::new(&url)
        .with("HTTPS_PROXY", "socks5://p:1080")
        .with("ALL_PROXY", &proxy_all.url())
        .with("NO_PROXY", "127.0.0.1");
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(endpoint.seen().iter().any(|s| !s.is_empty()), "{:?}", endpoint.seen());
    assert!(proxy_all.seen().is_empty(), "{:?}", proxy_all.seen());
}

/// 第 12 列：`HTTPS_PROXY=socks5://`：`--version`；互動模式啟動到提示框 → 正常，沒有錯誤。
#[test]
fn k12_https_proxy_socks5_version_and_interactive() {
    // --version 不送請求，應正常
    let sandbox = Sandbox::new("http://127.0.0.1:1/").with("HTTPS_PROXY", "socks5://p:1080");
    let out = sandbox.run(&["--version"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);

    // 互動模式啟動到提示框，不報錯
    let (endpoint, _) = (Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&endpoint.url()).with("HTTPS_PROXY", "socks5://p:1080");
    let mut session = Session::start(&sandbox);
    session.wait_prompt();
    let screen = session.screen();
    assert!(!screen.contains("error"), "{}", screen);
    assert!(!screen.contains("unsupported"), "{}", screen);
}

/// 第 13 列：`NODE_TLS_REJECT_UNAUTHORIZED` 為 `0`、`1` → 只有 `0` 有一行警告，兩者 exit 0。
#[test]
fn k13_node_tls_reject_unauthorized() {
    for (value, expect_warning) in [("0", true), ("1", false)] {
        let (endpoint, _) = (Stub::start(), Stub::start());
        let sandbox = Sandbox::new(&endpoint.url()).with("NODE_TLS_REJECT_UNAUTHORIZED", value);
        let out = sandbox.run(&["-p", "go"]);
        let what = format!("NODE_TLS_REJECT_UNAUTHORIZED={value}");
        assert_eq!(out.code, Some(0), "{what}：{}", out.stderr);
        let warning_lines: Vec<&str> = out.stderr.lines().filter(|l| l.contains("NODE_TLS_REJECT_UNAUTHORIZED")).collect();
        if expect_warning {
            assert_eq!(warning_lines.len(), 1, "{what}：{:?}", warning_lines);
        } else {
            assert_eq!(warning_lines.len(), 0, "{what}：{:?}", warning_lines);
        }
    }
}

/// 第 14 列：使用者層 `env` 設 `HTTP_PROXY`，`https` 端點 → 代理收到 `CONNECT`。
#[test]
fn l4_user_env_http_proxy_https() {
    let (endpoint, proxy) = (Stub::start(), Stub::start());
    let url = https_url(&endpoint);
    let sandbox = Sandbox::new(&url);
    let path = sandbox.write("home/.claude/settings.json", json!({"env": {"HTTP_PROXY": proxy.url()}}));
    let out = sandbox.run(&["--settings", path.to_str().unwrap(), "-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(!proxy.seen().is_empty(), "{:?}", proxy.seen());
    assert!(proxy.seen()[0].starts_with("CONNECT 127.0.0.1:"), "{:?}", proxy.seen());
    assert!(endpoint.seen().is_empty(), "{:?}", endpoint.seen());
}
