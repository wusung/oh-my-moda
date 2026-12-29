//! proxy 的單元測試（SA-336）：請求解析，以及只連本機 stub 的端到端測試（不連外部主機）。

use super::parse::{parse_request, Request};
use super::*;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener as StdListener};
use oh_my_moda_config::settings::PermissionMode;
use std::sync::Mutex as StdMutex;

// ---- 解析 ----

#[test]
fn upstream_parses_common_forms() {
    assert_eq!(Upstream::parse("proxy.test:3128"), Some(Upstream { host: "proxy.test".into(), port: 3128 }));
    assert_eq!(Upstream::parse("http://proxy.test:3128/"), Some(Upstream { host: "proxy.test".into(), port: 3128 }));
    assert_eq!(Upstream::parse("http://proxy.test"), Some(Upstream { host: "proxy.test".into(), port: 80 }));
    assert_eq!(Upstream::parse(""), None);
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
        Request::Absolute { host, port, authority, path, body_len, headers, .. } => {
            assert_eq!((host.as_str(), port), ("example.com", 80));
            assert_eq!(authority, "example.com");
            assert_eq!(path, "/a?b=1");
            assert_eq!(body_len, 0);
            assert_eq!(headers, vec!["User-Agent: t".to_string()]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn absolute_form_with_port_and_content_length() {
    let req = parse_request("POST http://127.0.0.1:8080 HTTP/1.1\r\nContent-Length: 5").unwrap();
    match req {
        Request::Absolute { authority, path, body_len, .. } => {
            assert_eq!(authority, "127.0.0.1:8080");
            assert_eq!(path, "/");
            assert_eq!(body_len, 5);
        }
        other => panic!("{other:?}"),
    }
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
            let mut buf = Vec::new();
            let mut chunk = [0u8; 512];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            }
            let first = String::from_utf8_lossy(&buf).lines().next().unwrap_or_default().to_string();
            log.lock().unwrap().push(first);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi");
        }
    });
    (port, seen)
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
        no_proxy: Vec::new(),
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
    let raw = format!(
        "GET http://127.0.0.1:{stub_port}/first HTTP/1.1\r\n\r\nGET http://evil.invalid/second HTTP/1.1\r\n\r\n"
    );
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
    // localhost 類以外的名稱解析到回送位址：即使列入允許清單也拒絕（不需要真的 DNS：用 evil 名稱與 lookup 結果）。
    let r = rules::Rules { allowed: vec!["evil.invalid".into()], ..Default::default() };
    let host = rules::normalize_host("evil.invalid").unwrap();
    let verdict = rules::decide(&r, PermissionMode::Manual, &host, 80, &[IpAddr::V4(Ipv4Addr::LOCALHOST)]);
    assert_eq!(verdict, Verdict::Deny(Reason::LoopbackName));
}
