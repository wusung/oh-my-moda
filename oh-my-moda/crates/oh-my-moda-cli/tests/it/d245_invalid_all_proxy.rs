//! D-245（REQ-327 AC-327-09 的 K5、K5b、K5c）：`ALL_PROXY` 無法解析時，只有要經過它的請求失敗。
#![cfg(target_os = "linux")]

use crate::network_support::{Sandbox, Session, Stub, REPLY};
use serde_json::json;
use crate::network_support;

const NAMES: [&str; 2] = ["ALL_PROXY", "all_proxy"];
const FORMAT: &str = "http://proxy.example.com:8080";

fn broken(proxy: &Stub) -> String {
    format!("http://fakeuser:fakepass@127.0.0.1:{}x", proxy.port)
}

fn endpoint_url(scheme: &str, endpoint: &Stub) -> String {
    format!("{scheme}://127.0.0.1:{}", endpoint.port)
}

/// K5：不改為直接連線，也不重試。`--verbose` 會印出網路套件的追蹤訊息，一併檢查外洩。
#[test]
fn requests_through_it_fail_without_retry() {
    for name in NAMES {
        for scheme in ["http", "https"] {
            for extra in [&["--output-format", "text"][..], &["--output-format", "stream-json"], &["--verbose"]] {
                let (endpoint, proxy) = (Stub::start(), Stub::start());
                let sandbox = Sandbox::new(&endpoint_url(scheme, &endpoint)).with(name, &broken(&proxy));
                let out = sandbox.run(&[extra, &["-p", "go"]].concat());
                let what = format!("{name} {scheme} {extra:?}");
                let all = format!("{}{}", out.stdout, out.stderr);
                assert_eq!(out.code, Some(1), "{what}：{all}");
                assert!(all.contains(&format!("{name} is not a valid proxy URL")) && all.contains(FORMAT), "{what}：{all}");
                assert!(!all.to_lowercase().contains("retrying"), "{what}：{all}");
                assert!(endpoint.seen().is_empty() && proxy.seen().is_empty(), "{what}");
            }
        }
    }
}

/// D-290：格式正確但代理主機無法解析（DNS 失敗）：訊息含變數名與格式、不含主機與帳號密碼、不重試。
#[test]
fn unresolvable_proxy_host_fails_without_retry() {
    // 主機名稱含大寫（退回原因）：比對須不分大小寫。
    let proxy = "http://fakeuser:fakepass@NoHost-D290.invalid:3128";
    for name in NAMES {
        let endpoint = Stub::start();
        let sandbox = Sandbox::new(&endpoint.url()).with(name, proxy);
        let out = sandbox.run(&["-p", "go"]);
        let all = format!("{}{}", out.stdout, out.stderr);
        assert_eq!(out.code, Some(1), "{name}：{all}");
        assert!(all.contains(&format!("{name} is not a valid proxy URL")) && all.contains(FORMAT), "{name}：{all}");
        let lower = all.to_lowercase();
        for secret in ["nohost-d290", "fakeuser", "fakepass"] {
            assert!(!lower.contains(secret), "{name}：{all}");
        }
        assert!(!all.to_lowercase().contains("retrying"), "{name}：{all}");
        assert!(endpoint.seen().is_empty(), "{name}");
    }
}

#[test]
fn interactive_session_survives_the_error() {
    let (endpoint, proxy) = (Stub::start(), Stub::start());
    let sandbox = Sandbox::new(&endpoint.url()).with("ALL_PROXY", &broken(&proxy));
    let mut session = Session::start(&sandbox);
    session.wait_prompt();
    session.send("go", "ALL_PROXY is not a valid proxy URL");
    session.send("/usage", "Plan usage");
    session.screen();
    sandbox.assert_files_clean();
    assert!(endpoint.seen().is_empty() && proxy.seen().is_empty());
}

/// K5b：`NO_PROXY` 涵蓋端點時直接連線。
#[test]
fn no_proxy_still_connects_directly() {
    for name in NAMES {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let sandbox = Sandbox::new(&endpoint.url()).with(name, &broken(&proxy)).with("NO_PROXY", "127.0.0.1");
        let out = sandbox.run(&["-p", "go"]);
        assert_eq!(out.code, Some(0), "{}", out.stderr);
        assert!(out.stdout.contains(REPLY) && proxy.seen().is_empty(), "{}", out.stdout);
    }
}

/// K5c：另有可用的變數時使用它，不分端點的協定。
#[test]
fn a_valid_proxy_is_used_instead() {
    for name in ["https_proxy", "HTTPS_PROXY", "http_proxy", "HTTP_PROXY"] {
        for scheme in ["http", "https"] {
            let (endpoint, proxy) = (Stub::start(), Stub::start());
            let sandbox = Sandbox::new(&endpoint_url(scheme, &endpoint))
                .with("ALL_PROXY", &broken(&proxy))
                .with(name, &proxy.url());
            let out = sandbox.run(&["-p", "go"]);
            let what = format!("{name} {scheme}：{}", out.stderr);
            let seen = proxy.seen();
            assert!(!seen.is_empty() && endpoint.seen().is_empty(), "{what}");
            // stub 拒絕 CONNECT，因此 https 端點的請求失敗；這裡只看請求送到哪裡。
            let connect = format!("CONNECT 127.0.0.1:{} ", endpoint.port);
            assert_eq!(seen.iter().all(|head| head.starts_with(&connect)), scheme == "https", "{what} {seen:?}");
            assert_eq!(out.code, Some(if scheme == "https" { 1 } else { 0 }), "{what}");
        }
    }
}

/// 其他 client 的請求同樣失敗，並說明原因。
#[test]
fn other_requests_explain_the_failure() {
    let cases: &[&[&str]] = &[
        &["--list-models"],
        &["auth", "login", "--method", "device"],
        &["install"],
        &["mcp", "list"],
        &["mcp", "login", "remote", "--no-browser"],
        &["plugin", "install", "<url>/p.zip"],
        &["update"],
        &["usage"],
    ];
    for case in cases {
        let (endpoint, proxy) = (Stub::start(), Stub::start());
        let url = endpoint.url();
        let sandbox = Sandbox::new(&url)
            .with("ALL_PROXY", &broken(&proxy))
            .with("OMMD_INSTALL_ENDPOINT", &url)
            .with("OMMD_UPDATE_ENDPOINT", &url)
            .with("OMMD_USAGE_ENDPOINT", &url);
        sandbox.write("managed.json", json!({"inferenceIdpOidc": url}));
        sandbox.write("home/.claude.json", json!({"mcpServers": {"remote": {"type": "http", "url": url}}}));
        let args: Vec<String> = case.iter().map(|a| a.replace("<url>", &url)).collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = sandbox.run(&args);
        let all = format!("{}{}", out.stdout, out.stderr);
        assert!(all.contains("ALL_PROXY is not a valid proxy URL"), "{case:?}：{all}");
        assert!(endpoint.seen().is_empty() && proxy.seen().is_empty(), "{case:?}");
    }
}
