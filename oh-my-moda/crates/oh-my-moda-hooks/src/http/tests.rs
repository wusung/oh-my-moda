//! 整個流程（設定檢查 → 白名單 → 位址 → 連線）的順序與結果；FR-305-10、12、15。
use super::test_support::{Reply, Server, call, calls, handler, net, ok, post};
use super::*;
use oh_my_moda_config::settings::HookMatcher;
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::time::{Duration, Instant};

const HINT: &str = "a link-local, cloud metadata or reserved address. Use 127.0.0.1 or ::1 for a local server.";

/// 每一類被禁止的位址一例。
const FORBIDDEN: &[&str] = &[
    "169.254.1.1",             // 連結本機
    "169.254.169.254",         // metadata
    "100.100.100.200",         // metadata（非連結本機）
    "0.0.0.0",                 // 未指定
    "240.0.0.1",               // 保留
    "[::]",                    // 未指定
    "[fe80::1]",               // 連結本機
    "[fd00:ec2::254]",         // metadata
    "[::ffff:169.254.1.1]",    // IPv4 對應
    "[::169.254.1.1]",         // IPv4 相容
    "[64:ff9b::169.254.1.1]",  // NAT64
    "0xa9fe0101",              // 十六進位
    "2851995905",              // 十進位
    "0251.0376.01.01",         // 八進位
];

/// H2、H3：直連、經 proxy、列在 `NO_PROXY` 三種情況都在任何網路動作之前擋下。
#[tokio::test]
async fn forbidden_literals_are_blocked_on_every_route() {
    let proxy = Server::start(|_| Reply::Tunnel).await;
    let address = format!("http://127.0.0.1:{}", proxy.port);
    for host in FORBIDDEN {
        let no_proxy = host.trim_matches(['[', ']']);
        for scheme in ["http", "https"] {
            for vars in [
                vec![],
                vec![("HTTP_PROXY", address.as_str())],
                vec![("HTTP_PROXY", address.as_str()), ("NO_PROXY", no_proxy)],
            ] {
                let net = net(&["127.0.0.1"], &vars);
                let detail = post(&net, &format!("{scheme}://{host}/")).await.unwrap_err();
                assert!(detail.starts_with("HTTP hook blocked: ") && detail.ends_with(HINT), "{host} {vars:?}: {detail}");
                assert_eq!(calls(&net), 0, "{host}");
            }
        }
    }
    assert!(proxy.heads().is_empty());
    let detail = post(&net(&[], &[]), "http://169.254.1.1/").await.unwrap_err();
    assert_eq!(detail, format!("HTTP hook blocked: 169.254.1.1 is {HINT}"));
}

/// AC-305-07：名稱解析到被禁止的位址；其中一個被禁止就整個擋下，不改連其他位址。
#[tokio::test]
async fn names_resolving_to_forbidden_addresses_are_blocked() {
    let server = Server::start(|_| ok("")).await;
    let url = format!("http://name.invalid:{}/", server.port);
    for ips in [
        &["169.254.169.254"][..],
        &["127.0.0.1", "169.254.1.1"],
        &["fe80::1", "127.0.0.1"],
        &["::ffff:169.254.1.1"],
        &["64:ff9b::a9fe:a9fe"],
        &["::"],
        &["100.100.100.200"],
    ] {
        let vars = [("HTTP_PROXY", "http://127.0.0.1:9"), ("NO_PROXY", "name.invalid")];
        for vars in [&[][..], &vars] {
            let net = net(ips, vars);
            let detail = post(&net, &url).await.unwrap_err();
            assert!(detail.starts_with("HTTP hook blocked: name.invalid resolves to ") && detail.ends_with(HINT), "{ips:?}: {detail}");
            assert_eq!(calls(&net), 1);
        }
    }
    assert!(server.heads().is_empty());
    // 檢查過的位址就是連線的位址：假名稱只存在於注入的解析結果。
    assert_eq!(post(&net(&["127.0.0.1"], &[]), &url).await, Ok(String::new()));
    assert_eq!(server.lines(), ["POST / HTTP/1.1"]);
}

/// H3：白名單沒通過時，stub、proxy 與名稱解析都是 0 次。
#[tokio::test]
async fn allowlist_failure_has_no_network_activity() {
    let server = Server::start(|_| ok("")).await;
    let address = format!("http://127.0.0.1:{}", server.port);
    let limits = HttpHookLimits { urls: Some(vec!["https://ok.invalid/*".to_string()]), env_vars: None };
    for vars in [&[][..], &[("HTTP_PROXY", address.as_str())]] {
        for url in ["http://name.invalid/p?q=1", &address, "http://169.254.1.1/"] {
            let net = net(&["127.0.0.1"], vars);
            let detail = call(&net, &handler(url), &limits).await.unwrap_err();
            assert!(detail.ends_with(" does not match any pattern in allowedHttpHookUrls"), "{detail}");
            assert!(!detail.contains("q=1"), "{detail}");
            assert_eq!(calls(&net), 0);
        }
    }
    assert!(server.heads().is_empty());
}

#[tokio::test]
async fn unsupported_protocol_fails_before_anything_else() {
    let net = net(&["127.0.0.1"], &[]);
    assert_eq!(post(&net, "ftp://name.invalid/").await, Err("Unsupported protocol ftp:".to_string()));
    assert_eq!(calls(&net), 0);
}

/// FR-305-15：名稱以 CONNECT 交給 proxy 而不在本機解析；loopback 與 `NO_PROXY` 直接連線。
#[tokio::test]
async fn proxy_receives_connect_and_loopback_bypasses_it() {
    let proxy = Server::start(|head| if head.starts_with("CONNECT") { Reply::Tunnel } else { ok("") }).await;
    let server = Server::start(|_| ok("")).await;
    let address = format!("http://us%40er:pa%3Ass@127.0.0.1:{}", proxy.port);
    let vars = [("http_proxy", address.as_str()), ("NO_PROXY", "direct.invalid")];

    let routed = net(&["127.0.0.1"], &vars);
    assert_eq!(post(&routed, "http://metadata.google.internal/x?y=1").await, Ok(String::new()));
    assert_eq!(calls(&routed), 0, "名稱由 proxy 解析");
    assert_eq!(proxy.lines(), ["CONNECT metadata.google.internal:80 HTTP/1.1", "POST /x?y=1 HTTP/1.1"]);
    // base64("us@er:pa:ss")
    assert!(proxy.heads()[0].contains("Proxy-Authorization: Basic dXNAZXI6cGE6c3M=\r\n"), "{}", proxy.heads()[0]);
    assert!(!proxy.heads()[1].to_lowercase().contains("proxy-"), "帳密只給 proxy");

    for host in ["127.0.0.1", "localhost", "LOCALHOST.", "direct.invalid", "sub.direct.invalid"] {
        let url = format!("http://{host}:{}/", server.port);
        assert_eq!(post(&net(&["127.0.0.1"], &vars), &url).await, Ok(String::new()), "{host}");
    }
    assert_eq!((server.heads().len(), proxy.heads().len()), (5, 2));
}

/// proxy 失敗不得改為直接連線，訊息不含 proxy 設定。
#[tokio::test]
async fn proxy_failure_never_falls_back_to_direct() {
    let server = Server::start(|_| ok("")).await;
    let deny = Server::start(|_| Reply::Close(b"HTTP/1.1 403 Forbidden\r\n\r\n".to_vec())).await;
    let garbage = Server::start(|_| Reply::Close(b"hello\r\n\r\n".to_vec())).await;
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let at = |port: u16| format!("http://MARK-user:MARK-pass@127.0.0.1:{port}");
    for (proxy, want) in [
        (at(deny.port), "proxy refused the connection (HTTP 403)"),
        (at(closed), "proxy refused the connection"),
        (at(garbage.port), "proxy sent an invalid response"),
        ("socks5://MARK-user:MARK-pass@127.0.0.1:1".to_string(), "unsupported proxy protocol socks5:"),
        ("http://MARK user@:bad".to_string(), "invalid proxy URL in HTTP_PROXY or HTTPS_PROXY"),
    ] {
        let net = net(&["127.0.0.1"], &[("HTTP_PROXY", &proxy)]);
        let url = format!("http://name.invalid:{}/", server.port);
        assert_eq!(post(&net, &url).await, Err(want.to_string()));
        assert_eq!(calls(&net), 0);
    }
    assert!(server.heads().is_empty());
}

/// `timeout` 涵蓋整個過程，逾時與一般失敗分開回報；future 被丟棄時立即結束。
#[tokio::test]
async fn timeout_covers_connect_reply_and_body() {
    let silent = Server::start(|_| Reply::Hold(Vec::new())).await;
    let half = Server::start(|_| Reply::Hold(b"HTTP/1.1 200 OK\r\ncontent-length: 99\r\n\r\n{".to_vec())).await;
    for port in [silent.port, half.port] {
        let mut hook = handler(&format!("http://127.0.0.1:{port}/"));
        hook.timeout = oh_my_moda_config::settings::HookTimeout::After(Duration::from_millis(300));
        let start = Instant::now();
        assert_eq!(call(&net(&[], &[]), &hook, &HttpHookLimits::default()).await, Err("timed out".to_string()));
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}

fn hooks(event: &str, handlers: Value) -> crate::Hooks {
    let mut settings = Settings::default();
    let group: HookMatcher = serde_json::from_value(json!({"hooks": handlers})).unwrap();
    settings.hooks.hooks.insert(event.to_string(), vec![group.clone(), group]);
    crate::Hooks::new(settings)
}

/// FR-305-03、12：三個事件都會送出，相同的 handler 只送一次；`Stop` 失敗不阻擋。
#[tokio::test]
async fn every_event_posts_once_per_distinct_handler() {
    use crate::{InterruptSource, PreToolUseDecision, StopDecision};
    let server = Server::start(|_| ok("")).await;
    let url = format!("http://127.0.0.1:{}/", server.port);
    let same = json!({"type": "http", "url": url});
    let handlers = json!([
        same, same,
        {"type": "http", "url": url, "timeout": 7},
        {"type": "http", "url": url, "headers": {"X-A": "1"}},
        {"type": "http", "url": url, "onFailure": "block"}
    ]);
    let outcome = hooks("PreToolUse", handlers.clone()).run_pre_tool_use("bash", &json!({}), "s", "/tmp", None).await;
    assert_eq!((outcome.decision, server.heads().len()), (PreToolUseDecision::Unset, 4));
    assert_eq!(hooks("Stop", handlers.clone()).run_stop("s", "/tmp", None).await, StopDecision::Allow);
    assert_eq!(server.heads().len(), 8);
    hooks("Interrupt", handlers).run_interrupt("s", "/tmp", InterruptSource::Person { channel: None }, None).await;
    assert_eq!(server.heads().len(), 12);

    let failing = json!([{"type": "http", "url": "http://169.254.1.1/", "onFailure": "block"}]);
    assert_eq!(hooks("Stop", failing).run_stop("s", "/tmp", None).await, StopDecision::Allow);
}

/// command hook 的重複執行行為不變。
#[test]
fn dedup_only_touches_http() {
    let command: HookCommand = serde_json::from_value(json!({"command": "x"})).unwrap();
    let http = handler("http://127.0.0.1/");
    let list = vec![command.clone(), http.clone(), command.clone(), http.clone()];
    assert_eq!(dedup(list), [command.clone(), http, command]);
}

/// `label` 是訊息與日誌唯一的來源，不含帳密、查詢字串與片段。
#[test]
fn label_hides_credentials_and_query() {
    let shown = label(&handler("https://MARK-user:MARK-pass@h.invalid:8443/a%1b?MARK=1#MARK"));
    assert_eq!(shown, "https://h.invalid:8443/a%1b");
    assert_eq!(label(&handler("not a url MARK")), "http");
}
