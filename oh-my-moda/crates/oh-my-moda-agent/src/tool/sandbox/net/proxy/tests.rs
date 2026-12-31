//! proxy 的單元測試（SA-336）：請求與上游設定的解析，以及只連本機 stub 的端到端測試（不連外部主機）。

use super::parse::{base64, parse_request, percent_decode, Request};
use super::*;
use oh_my_moda_config::settings::PermissionMode;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener as StdListener};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex as StdMutex;

// ---- 解析 ----

#[test]
fn upstream_parses_common_forms() {
    assert_eq!(Upstream::parse("proxy.test:3128").unwrap().port, 3128);
    let up = Upstream::parse("http://proxy.test:3128/").unwrap();
    assert_eq!((up.host.as_str(), up.port), ("proxy.test", 3128));
    let up = Upstream::parse("http://proxy.test").unwrap();
    assert_eq!((up.host.as_str(), up.port), ("proxy.test", 80));
    assert!(up.auth.is_none());
}

#[test]
fn upstream_rejects_https_and_unparseable_values() {
    assert!(Upstream::parse("https://proxy.test:443").is_err(), "https 上游不支援");
    assert!(Upstream::parse("").is_err());
    assert!(Upstream::parse("http://proxy.test:notaport").is_err());
    assert!(Upstream::parse("http://proxy.test:3128/path").is_err());
}

#[test]
fn upstream_userinfo_becomes_basic_auth_and_is_hidden_in_debug_and_errors() {
    let up = Upstream::parse("http://us%65r:p%40ss@proxy.test:3128").unwrap();
    assert_eq!(up.auth.as_deref(), Some(format!("Basic {}", base64(b"user:p@ss")).as_str()));
    let debug = format!("{up:?}");
    assert!(!debug.contains("p@ss") && !debug.contains("user"), "{debug}");
    // 錯誤訊息不得含輸入（含密碼）。
    let err = Upstream::parse("https://secret-user:secret-pass@proxy.test:443").unwrap_err();
    assert!(!err.contains("secret"), "{err}");
    let policy = Policy { rules: rules::Rules::default(), mode: PermissionMode::Manual, upstream: Some(up), no_proxy: vec![], judge: None, ticket: None };
    assert!(!format!("{policy:?}").contains("p@ss"), "Policy 的 Debug 不含密碼");
}

#[test]
fn base64_matches_rfc4648_vectors() {
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"fo"), "Zm8=");
    assert_eq!(base64(b"foo"), "Zm9v");
    assert_eq!(base64(b"user:pass"), "dXNlcjpwYXNz");
}

#[test]
fn percent_decode_handles_valid_and_invalid_escapes() {
    assert_eq!(percent_decode("a%40b"), "a@b");
    assert_eq!(percent_decode("100%"), "100%");
    assert_eq!(percent_decode("%zz"), "%zz");
    assert_eq!(percent_decode("é%41"), "éA", "多位元組字元不 panic");
}

#[test]
fn connect_target_is_parsed_with_port_and_ipv6() {
    assert_eq!(parse_request("CONNECT example.com:443 HTTP/1.1\r\nHost: example.com:443").unwrap(), Request::Connect { host: "example.com".into(), port: 443 });
    assert_eq!(parse_request("CONNECT [::1]:8443 HTTP/1.1").unwrap(), Request::Connect { host: "::1".into(), port: 8443 });
    assert!(parse_request("CONNECT example.com HTTP/1.1").is_err(), "CONNECT 必須有連接埠");
}

#[test]
fn absolute_form_defaults_port_80_and_keeps_path() {
    let req = parse_request("GET http://Example.com/a?b=1 HTTP/1.1\r\nUser-Agent: t").unwrap();
    match req {
        Request::Absolute { host, port, path, body_len, headers, .. } => {
            assert_eq!((host.as_str(), port), ("example.com", 80));
            assert_eq!(path, "/a?b=1");
            assert_eq!(body_len, 0);
            assert_eq!(headers, vec!["User-Agent: t".to_string()]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn authority_ends_at_slash_question_or_hash() {
    // SA-336 審查 1：`?` 與 `#` 結束主機；`http://example.com?x=1` 的路徑是 `/?x=1`。
    let req = parse_request("GET http://a.example.com?x=1 HTTP/1.1").unwrap();
    assert!(matches!(req, Request::Absolute { ref host, ref path, .. } if host == "a.example.com" && path == "/?x=1"), "{req:?}");
    let req = parse_request("GET http://evil.test?.example.com/ HTTP/1.1").unwrap();
    assert!(matches!(req, Request::Absolute { ref host, .. } if host == "evil.test"), "{req:?}");
    let req = parse_request("GET http://a.example.com/p#frag HTTP/1.1").unwrap();
    assert!(matches!(req, Request::Absolute { ref path, .. } if path == "/p"), "{req:?}");
}

#[test]
fn bare_cr_and_lf_are_rejected() {
    // SA-336 審查 2：裸換行不得在標頭中夾帶第二個請求。
    assert!(parse_request("GET http://a.example.com/ HTTP/1.1\r\nX: a\n\nGET http://evil.test/ HTTP/1.1").is_err());
    assert!(parse_request("GET http://a.example.com/ HTTP/1.1\rX: a").is_err());
    assert!(parse_request("GET http://a.example.com/ HTTP/1.1\r\nX:\ta").is_ok(), "tab 允許");
}

#[test]
fn rejected_request_shapes() {
    assert!(parse_request("GET https://example.com/ HTTP/1.1").is_err(), "https 必須用 CONNECT");
    assert!(parse_request("GET /relative HTTP/1.1").is_err(), "origin-form 無主機");
    assert!(parse_request("GET http://user@example.com/ HTTP/1.1").is_err(), "不可含使用者資訊");
    assert!(parse_request("GET http://example.com/ HTTP/2").is_err(), "版本");
    assert!(parse_request("GET http://example.com/ HTTP/1.1\r\nTransfer-Encoding: chunked").is_err(), "chunked 不支援");
    assert!(parse_request("GET http://example.com/ HTTP/1.1\r\nContent-Length: x").is_err(), "長度錯誤");
    assert!(parse_request("GET http://example.com/ HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2").is_err());
}

#[test]
fn name_charset_is_enforced_by_normalize_host() {
    for bad in ["a%00.test", "a\\b.test", "a#b.test", "a?b.test", "a b.test", "a\u{0}.test"] {
        assert!(rules::normalize_host(bad).is_none(), "{bad:?}");
    }
    for good in ["a.example.com", "a-b_c.test", "A.EXAMPLE.com."] {
        assert!(rules::normalize_host(good).is_some(), "{good:?}");
    }
}

// ---- 端到端（只連本機 stub）----

/// 收到的請求行（每個連線一筆）。
type Seen = Arc<StdMutex<Vec<String>>>;

/// 本機 HTTP stub：回 `hi`，記錄每個連線收到的第一行。
fn http_stub() -> (u16, Seen) {
    let listener = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen: Seen = Arc::new(StdMutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let head = read_raw_head(&mut stream);
            log.lock().unwrap().push(head.lines().next().unwrap_or_default().to_string());
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi");
        }
    });
    (port, seen)
}

/// 讀到 `\r\n\r\n`（stub 用，不處理本體）。
fn read_raw_head(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 512];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

/// 本機上游 proxy stub：記錄每個連線的完整請求標頭與連線數。`connect` 為真時回應 CONNECT 並 echo。
struct Upstream0 {
    port: u16,
    heads: Arc<StdMutex<Vec<String>>>,
    count: Arc<AtomicUsize>,
}

fn upstream_stub(connect: bool) -> Upstream0 {
    let listener = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let heads = Arc::new(StdMutex::new(Vec::new()));
    let count = Arc::new(AtomicUsize::new(0));
    let (h, c) = (Arc::clone(&heads), Arc::clone(&count));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            c.fetch_add(1, Ordering::SeqCst);
            let h = Arc::clone(&h);
            std::thread::spawn(move || {
                let mut stream = stream;
                let head = read_raw_head(&mut stream);
                h.lock().unwrap().push(head);
                if connect {
                    let _ = stream.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n");
                    let mut buf = [0u8; 256];
                    while let Ok(n) = stream.read(&mut buf) {
                        if n == 0 || stream.write_all(&buf[..n]).is_err() {
                            break;
                        }
                    }
                } else {
                    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi");
                }
            });
        }
    });
    Upstream0 { port, heads, count }
}

/// 本機 echo stub（CONNECT 隧道測試）。
fn echo_stub() -> u16 {
    let listener = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut buf = [0u8; 256];
                while let Ok(n) = stream.read(&mut buf) {
                    if n == 0 || stream.write_all(&buf[..n]).is_err() {
                        break;
                    }
                }
            });
        }
    });
    port
}

fn policy(allowed: &[&str], mode: PermissionMode) -> Arc<Policy> {
    Arc::new(Policy {
        rules: rules::Rules { allowed: allowed.iter().map(|s| s.to_string()).collect(), ..Default::default() },
        mode,
        upstream: None,
        no_proxy: Vec::new(), judge: None, ticket: None,
    })
}

fn via_upstream(allowed: &[&str], port: u16, auth: Option<&str>, no_proxy: &[&str]) -> Arc<Policy> {
    let raw = match auth {
        Some(creds) => format!("http://{creds}@127.0.0.1:{port}"),
        None => format!("127.0.0.1:{port}"),
    };
    Arc::new(Policy {
        rules: rules::Rules { allowed: allowed.iter().map(|s| s.to_string()).collect(), ..Default::default() },
        mode: PermissionMode::Manual,
        upstream: Some(Upstream::parse(&raw).unwrap()),
        no_proxy: no_proxy.iter().map(|s| s.to_string()).collect(), judge: None, ticket: None,
    })
}

/// 送出原始位元組，讀到連線關閉為止。
fn exchange(proxy_port: u16, raw: &[u8]) -> String {
    let mut client = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, proxy_port)).unwrap();
    client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let _ = client.write_all(raw); // 對端可能已先回應後關閉
    client.shutdown(Shutdown::Write).ok();
    let mut out = Vec::new();
    let _ = client.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

fn proxy_port(policy: Arc<Policy>) -> (Proxy, u16) {
    let listener = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    (start(listener, policy).unwrap(), port)
}

#[test]
fn allowed_ip_target_is_forwarded_in_origin_form() {
    let (stub_port, seen) = http_stub();
    let (proxy, port) = proxy_port(policy(&["127.0.0.1"], PermissionMode::Manual));
    let reply = exchange(port, format!("GET http://127.0.0.1:{stub_port}/x HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert!(reply.ends_with("hi"), "{reply}");
    assert_eq!(seen.lock().unwrap().as_slice(), ["GET /x HTTP/1.1"]);
    assert!(proxy.blocked().is_empty());
}

#[test]
fn unlisted_target_is_refused_with_reason_and_recorded() {
    let (stub_port, seen) = http_stub();
    let (proxy, port) = proxy_port(policy(&[], PermissionMode::Manual));
    let reply = exchange(port, format!("GET http://127.0.0.1:{stub_port}/ HTTP/1.1\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 403"), "{reply}");
    assert!(reply.contains("X-Proxy-Error: blocked-by-allowlist"), "{reply}");
    assert!(reply.contains("sandbox.network.allowedDomains"), "{reply}");
    assert!(seen.lock().unwrap().is_empty(), "stub 不應收到請求");
    let blocked = proxy.blocked();
    assert_eq!(blocked.len(), 1);
    assert_eq!(blocked[0].host, "127.0.0.1");
    assert_eq!(blocked[0].port, stub_port);
    assert_eq!(blocked[0].reason, Reason::NotAllowed);
}

#[test]
fn bypass_lets_unlisted_target_through() {
    let (stub_port, seen) = http_stub();
    let (_proxy, port) = proxy_port(policy(&[], PermissionMode::BypassPermissions));
    let reply = exchange(port, format!("GET http://127.0.0.1:{stub_port}/ HTTP/1.1\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn pipelined_second_request_is_never_forwarded() {
    // 一連線只處理一個請求：第二個請求（不同主機）不得送達。
    let (stub_port, seen) = http_stub();
    let (_proxy, port) = proxy_port(policy(&["127.0.0.1"], PermissionMode::Manual));
    let raw = format!("GET http://127.0.0.1:{stub_port}/first HTTP/1.1\r\n\r\nGET http://evil.invalid/second HTTP/1.1\r\n\r\n");
    let reply = exchange(port, raw.as_bytes());
    assert_eq!(reply.matches("HTTP/1.1 200").count(), 1, "{reply}");
    assert_eq!(seen.lock().unwrap().as_slice(), ["GET /first HTTP/1.1"]);
}

#[test]
fn connect_tunnel_carries_bytes_to_allowed_target() {
    let echo = echo_stub();
    let (_proxy, port) = proxy_port(policy(&["127.0.0.1"], PermissionMode::Manual));
    let mut client = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    client.write_all(format!("CONNECT 127.0.0.1:{echo} HTTP/1.1\r\n\r\n").as_bytes()).unwrap();
    let mut head = [0u8; 39];
    client.read_exact(&mut head).unwrap();
    assert!(String::from_utf8_lossy(&head).starts_with("HTTP/1.1 200"), "{head:?}");
    client.write_all(b"ping").unwrap();
    let mut echoed = [0u8; 4];
    client.read_exact(&mut echoed).unwrap();
    assert_eq!(&echoed, b"ping");
}

#[test]
fn connect_to_unlisted_target_is_refused() {
    let echo = echo_stub();
    let (proxy, port) = proxy_port(policy(&[], PermissionMode::DontAsk));
    let reply = exchange(port, format!("CONNECT 127.0.0.1:{echo} HTTP/1.1\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 403"), "{reply}");
    assert_eq!(proxy.blocked().len(), 1);
}

#[test]
fn oversized_head_is_rejected_with_431() {
    let (_proxy, port) = proxy_port(policy(&[], PermissionMode::Manual));
    // 剛好超過上限一個位元組，沒有多餘的未讀資料，避免連線被 RST 而讀不到回應。
    let raw = vec![b'a'; HEAD_LIMIT + 1];
    let reply = exchange(port, &raw);
    assert!(reply.starts_with("HTTP/1.1 431"), "{reply}");
}

#[test]
fn dropping_proxy_stops_listening() {
    let listener = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let proxy = start(listener, policy(&[], PermissionMode::Manual)).unwrap();
    drop(proxy);
    std::thread::sleep(Duration::from_millis(100));
    assert!(std::net::TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_millis(500)).is_err());
}

#[test]
fn name_that_resolves_only_to_loopback_is_refused_for_listed_name() {
    let r = rules::Rules { allowed: vec!["evil.invalid".into()], ..Default::default() };
    let host = rules::normalize_host("evil.invalid").unwrap();
    let verdict = rules::decide(&r, PermissionMode::Manual, &host, 80, &[IpAddr::V4(Ipv4Addr::LOCALHOST)]);
    assert_eq!(verdict, Verdict::Deny(Reason::LoopbackName));
}

/// 可計數的解析函式：每次呼叫都遞增計數，回傳文件用位址，不做真實 DNS 查詢。
fn counting_resolve() -> (Arc<dyn Fn(String, u16) -> Vec<SocketAddr> + Send + Sync>, Arc<AtomicUsize>) {
    let count = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&count);
    let f: Arc<dyn Fn(String, u16) -> Vec<SocketAddr> + Send + Sync> =
        Arc::new(move |_, port| {
            c.fetch_add(1, Ordering::SeqCst);
            vec![SocketAddr::from(([203, 0, 113, 1], port))]
        });
    (f, count)
}

fn check_blocked(reason: Reason, blocked: &StdMutex<Vec<Blocked>>) {
    let list = blocked.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(list.len(), 1, "應記錄一筆被擋連線：{list:?}");
    assert_eq!(list[0].reason, reason, "阻塞原因不符：{list:?}");
}

#[tokio::test]
async fn denied_host_does_not_resolve_dns() {
    let (resolve, count) = counting_resolve();
    let blocked = StdMutex::new(Vec::new());
    let verdict = decide_with(
        &Arc::new(Policy {
            rules: rules::Rules { denied: vec!["evil.test".into()], ..Default::default() },
            mode: PermissionMode::Manual,
            upstream: None,
            no_proxy: Vec::new(), judge: None, ticket: None,
        }),
        &blocked,
        "evil.test",
        443,
        move |name, port| {
            let r = Arc::clone(&resolve);
            async move { r(name, port) }
        },
    )
    .await;
    assert_eq!(count.load(Ordering::SeqCst), 0, "被拒絕的主機不應查 DNS");
    assert!(matches!(verdict, Err(refusal) if refusal.status == 403), "被拒絕應回 403");
    check_blocked(Reason::Denied, &blocked);
}

#[tokio::test]
async fn unlisted_host_does_not_resolve_dns() {
    let (resolve, count) = counting_resolve();
    let blocked = StdMutex::new(Vec::new());
    let verdict = decide_with(
        &Arc::new(Policy {
            rules: rules::Rules::default(),
            mode: PermissionMode::Manual,
            upstream: None,
            no_proxy: Vec::new(), judge: None, ticket: None,
        }),
        &blocked,
        "stub.test",
        443,
        move |name, port| {
            let r = Arc::clone(&resolve);
            async move { r(name, port) }
        },
    )
    .await;
    assert_eq!(count.load(Ordering::SeqCst), 0, "未列入的主機不應查 DNS");
    assert!(matches!(verdict, Err(refusal) if refusal.status == 403), "未列入應回 403");
    check_blocked(Reason::NotAllowed, &blocked);
}

#[tokio::test]
async fn strict_allowlist_does_not_resolve_dns() {
    let mut r = rules::Rules::default();
    r.strict = true;
    let (resolve, count) = counting_resolve();
    let blocked = StdMutex::new(Vec::new());
    let verdict = decide_with(
        &Arc::new(Policy { rules: r, mode: PermissionMode::Manual, upstream: None, no_proxy: Vec::new(), judge: None, ticket: None }),
        &blocked,
        "stub.test",
        443,
        move |name, port| {
            let r = Arc::clone(&resolve);
            async move { r(name, port) }
        },
    )
    .await;
    assert_eq!(count.load(Ordering::SeqCst), 0, "strictAllowlist 下未列入的主機不應查 DNS");
    assert!(matches!(verdict, Err(refusal) if refusal.status == 403), "strictAllowlist 應回 403");
    check_blocked(Reason::Strict, &blocked);
}

#[tokio::test]
async fn allowed_host_resolves_once() {
    let (resolve, count) = counting_resolve();
    let verdict = decide_with(
        &Arc::new(Policy {
            rules: rules::Rules { allowed: vec!["allowed.test".into()], ..Default::default() },
            mode: PermissionMode::Manual,
            upstream: None,
            no_proxy: Vec::new(), judge: None, ticket: None,
        }),
        &StdMutex::new(Vec::new()),
        "allowed.test",
        443,
        move |name, port| {
            let r = Arc::clone(&resolve);
            async move { r(name, port) }
        },
    )
    .await;
    assert_eq!(count.load(Ordering::SeqCst), 1, "允許的主機應查 1 次 DNS");
    assert!(matches!(verdict, Ok(_)), "允許的主機應放行");
}

#[tokio::test]
async fn allowed_host_resolving_to_loopback_is_loopback_name() {
    let count = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&count);
    let resolve: Arc<dyn Fn(String, u16) -> Vec<SocketAddr> + Send + Sync> =
        Arc::new(move |_, _| {
            c.fetch_add(1, Ordering::SeqCst);
            vec![std::net::SocketAddr::new(
                std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                443,
            )]
        });
    let blocked = StdMutex::new(Vec::new());
    let verdict = decide_with(
        &Arc::new(Policy {
            rules: rules::Rules { allowed: vec!["evil.test".into()], ..Default::default() },
            mode: PermissionMode::Manual,
            upstream: None,
            no_proxy: Vec::new(), judge: None, ticket: None,
        }),
        &blocked,
        "evil.test",
        443,
        move |name, port| {
            let r = Arc::clone(&resolve);
            async move { r(name, port) }
        },
    )
    .await;
    assert_eq!(count.load(Ordering::SeqCst), 1, "允許的主機應查 1 次 DNS");
    assert!(matches!(verdict, Err(refusal) if refusal.status == 403), "解析到回送位址仍應拒絕");
    check_blocked(Reason::LoopbackName, &blocked);
}

// ---- 上游 proxy（只連本機 stub）----

const UPSTREAM_HOST: &str = "a.example.com";

#[test]
fn allowed_target_is_tunneled_through_upstream_with_connect() {
    let up = upstream_stub(true);
    let (_proxy, port) = proxy_port(via_upstream(&["*.example.com"], up.port, None, &[]));
    let mut client = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    client.write_all(format!("CONNECT {UPSTREAM_HOST}:443 HTTP/1.1\r\n\r\n").as_bytes()).unwrap();
    let mut head = [0u8; 39];
    client.read_exact(&mut head).unwrap();
    assert!(String::from_utf8_lossy(&head).starts_with("HTTP/1.1 200"));
    client.write_all(b"ping").unwrap();
    let mut echoed = [0u8; 4];
    client.read_exact(&mut echoed).unwrap();
    assert_eq!(&echoed, b"ping");
    let heads = up.heads.lock().unwrap();
    assert!(heads[0].starts_with(&format!("CONNECT {UPSTREAM_HOST}:443 HTTP/1.1")), "{}", heads[0]);
    assert_eq!(up.count.load(Ordering::SeqCst), 1);
}

#[test]
fn allowed_target_is_forwarded_through_upstream_in_absolute_form() {
    let up = upstream_stub(false);
    let (_proxy, port) = proxy_port(via_upstream(&["*.example.com"], up.port, None, &[]));
    let reply = exchange(port, format!("GET http://{UPSTREAM_HOST}/x HTTP/1.1\r\nHost: {UPSTREAM_HOST}\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    let heads = up.heads.lock().unwrap();
    assert!(heads[0].starts_with(&format!("GET http://{UPSTREAM_HOST}/x HTTP/1.1")), "{}", heads[0]);
    assert!(heads[0].contains("Connection: close"), "{}", heads[0]);
    assert_eq!(up.count.load(Ordering::SeqCst), 1, "對照組：正常主機經上游 1 次");
}

#[test]
fn smuggling_and_spelling_variants_never_reach_upstream() {
    let up = upstream_stub(false);
    let (proxy, port) = proxy_port(via_upstream(&["*.example.com"], up.port, None, &[]));
    let bad = [
        format!("GET http://{UPSTREAM_HOST}%00.evil.test/ HTTP/1.1\r\n\r\n"),
        format!("GET http://{UPSTREAM_HOST}\\.evil.test/ HTTP/1.1\r\n\r\n"),
        format!("GET http://{UPSTREAM_HOST}%2e/ HTTP/1.1\r\n\r\n"),
        format!("GET http://{UPSTREAM_HOST}/ HTTP/1.1\r\nX: a\n\nGET http://evil.test/ HTTP/1.1\r\n\r\n"),
        format!("CONNECT {UPSTREAM_HOST}%0a:443 HTTP/1.1\r\n\r\n"),
    ];
    for raw in bad {
        let _ = exchange(port, raw.as_bytes());
    }
    assert_eq!(up.count.load(Ordering::SeqCst), 0, "非法寫法不得送到上游");
    // `evil.test?.example.com` 的主機是 evil.test，不符合允許清單，同樣不得送到上游。
    let reply = exchange(port, format!("GET http://evil.test?.{UPSTREAM_HOST}/ HTTP/1.1\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 403"), "{reply}");
    assert_eq!(up.count.load(Ordering::SeqCst), 0);
    assert_eq!(proxy.blocked().len(), 1);
    // 對照組：正常寫法經上游 1 次。
    let reply = exchange(port, format!("GET http://{UPSTREAM_HOST}/ HTTP/1.1\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(up.count.load(Ordering::SeqCst), 1);
}

#[test]
fn localhost_targets_skip_the_upstream_and_connect_directly() {
    let up = upstream_stub(false);
    let (stub_port, seen) = http_stub();
    let (_proxy, port) = proxy_port(via_upstream(&["localhost"], up.port, None, &[]));
    let reply = exchange(port, format!("GET http://localhost:{stub_port}/ HTTP/1.1\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(seen.lock().unwrap().len(), 1);
    assert_eq!(up.count.load(Ordering::SeqCst), 0);
}

#[test]
fn no_proxy_hosts_skip_the_upstream() {
    let up = upstream_stub(false);
    // `.invalid` 不會解析成任何位址，測試不會因直接連線而碰到外部主機；重點是不經上游。
    let host = "nx-test.invalid";
    let (_proxy, port) = proxy_port(via_upstream(&[host], up.port, None, &[host]));
    let _ = exchange(port, format!("GET http://{host}/ HTTP/1.1\r\n\r\n").as_bytes());
    assert_eq!(up.count.load(Ordering::SeqCst), 0);
}

#[test]
fn upstream_receives_proxy_authorization_and_client_cannot_inject_it() {
    let up = upstream_stub(false);
    let (_proxy, port) = proxy_port(via_upstream(&["*.example.com"], up.port, Some("user:pass"), &[]));
    let reply = exchange(
        port,
        format!("GET http://{UPSTREAM_HOST}/ HTTP/1.1\r\nProxy-Authorization: Basic AAAA\r\n\r\n").as_bytes(),
    );
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    let heads = up.heads.lock().unwrap();
    let head = &heads[0];
    assert!(head.contains("Proxy-Authorization: Basic dXNlcjpwYXNz\r\n"), "{head}");
    assert!(!head.contains("AAAA"), "沙箱內送來的 Proxy-Authorization 不得轉送: {head}");
}

#[test]
fn bare_newline_in_upstream_request_is_refused_before_dial() {
    let up = upstream_stub(false);
    let (_proxy, port) = proxy_port(via_upstream(&["*.example.com"], up.port, None, &[]));
    let reply = exchange(port, format!("GET http://{UPSTREAM_HOST}/ HTTP/1.1\r\nX: a\nY: b\r\n\r\n").as_bytes());
    assert!(reply.starts_with("HTTP/1.1 400"), "{reply}");
    assert_eq!(up.count.load(Ordering::SeqCst), 0);
}

#[test]
fn policy_new_rejects_unparseable_settings_proxy() {
    let mut settings = oh_my_moda_config::settings::sandbox::SandboxSettings::default();
    settings.network.proxy = Some("https://user:pw@proxy.test:443".to_string());
    let err = Policy::new(&settings, PermissionMode::Manual, None, Default::default()).unwrap_err();
    assert!(err.contains("sandbox.network.proxy"), "{err}");
    assert!(!err.contains("pw"), "{err}");
}

// ---- 位址依序嘗試（SA-336 審查 5）----

#[tokio::test]
async fn connect_first_falls_back_to_next_address() {
    let closed = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let closed_addr = closed.local_addr().unwrap();
    drop(closed); // 這個埠沒有人聽，連線會被拒絕
    let open = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let open_addr = open.local_addr().unwrap();
    let stream = connect_first(&[closed_addr, open_addr], Instant::now() + Duration::from_secs(5)).await;
    let stream = stream.expect("第二個位址應成功");
    assert_eq!(stream.peer_addr().unwrap(), open_addr);
}

#[test]
fn attempt_budget_splits_remaining_time_across_untried_addresses() {
    // 第一個位址不得吃掉全部時限：剩餘時間平分給尚未嘗試的位址。
    assert_eq!(attempt_budget(Duration::from_secs(10), 2), Duration::from_secs(5));
    assert_eq!(attempt_budget(Duration::from_secs(9), 3), Duration::from_secs(3));
    assert_eq!(attempt_budget(Duration::from_secs(10), 1), Duration::from_secs(10));
    assert_eq!(attempt_budget(Duration::from_secs(10), 0), Duration::from_secs(10), "0 視為 1");
    assert_eq!(attempt_budget(Duration::ZERO, 3), Duration::ZERO);
}

#[tokio::test]
async fn connect_first_gives_up_when_every_address_fails() {
    let closed = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = closed.local_addr().unwrap();
    drop(closed);
    assert!(connect_first(&[addr], Instant::now() + Duration::from_secs(5)).await.is_none());
}

mod ask;
mod judge;
