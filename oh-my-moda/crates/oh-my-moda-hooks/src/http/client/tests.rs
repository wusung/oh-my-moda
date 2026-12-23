//! 回應大小、連線錯誤與 TLS。
use crate::http::test_support::{Reply, Server, call, handler, net, ok, post, tls_server};
use oh_my_moda_config::settings::{HookTimeout, HttpHookLimits};
use oh_my_moda_model::tls::client_config_with_roots;
use std::time::{Duration, Instant};

use super::MAX_BODY;

fn body_of(len: usize) -> String {
    let body = format!("{{\"a\":\"{}\"}}", "x".repeat(len - 8));
    assert_eq!(body.len(), len);
    body
}

/// H5：剛好 1 MiB 可以，多 1 位元組就失敗；有無 `Content-Length` 都相同。
#[tokio::test]
async fn body_limit_is_exact() {
    for (len, fits) in [(MAX_BODY, true), (MAX_BODY + 1, false)] {
        for head in [format!("HTTP/1.1 200 OK\r\ncontent-length: {len}\r\n\r\n"), "HTTP/1.1 200 OK\r\n\r\n".to_string()] {
            let bytes = format!("{head}{}", body_of(len)).into_bytes();
            let server = Server::start(move |_| Reply::Close(bytes.clone())).await;
            let got = post(&net(&[], &[]), &format!("http://127.0.0.1:{}/", server.port)).await;
            match fits {
                true => assert_eq!(got.unwrap().len(), len),
                false => assert_eq!(got, Err("HTTP hook response body is larger than 1 MiB".to_string())),
            }
        }
    }
}

/// H5：`Content-Length` 不實與無限串流都會結束。
#[tokio::test]
async fn lying_and_endless_bodies_terminate() {
    let head = |extra: &str| format!("HTTP/1.1 200 OK\r\n{extra}\r\n").into_bytes();
    let chunk = [b"10000\r\n".to_vec(), vec![b' '; 0x10000], b"\r\n".to_vec()].concat();
    let endless = Server::start({
        let start = head("");
        move |_| Reply::Forever(start.clone(), vec![b' '; 8192])
    })
    .await;
    let chunked = Server::start({
        let start = head("transfer-encoding: chunked\r\n");
        move |_| Reply::Forever(start.clone(), chunk.clone())
    })
    .await;
    // 宣稱 2 個位元組卻一直送：只讀宣稱的部分。
    let short = Server::start({
        let start = [head("content-length: 2\r\n"), b"{}".to_vec()].concat();
        move |_| Reply::Forever(start.clone(), vec![b'x'; 8192])
    })
    .await;
    // 宣稱很多卻提早關閉。
    let long = Server::start({
        let bytes = [head("content-length: 999\r\n"), b"{}".to_vec()].concat();
        move |_| Reply::Close(bytes.clone())
    })
    .await;
    let start = Instant::now();
    let run = |port: u16| async move { post(&net(&[], &[]), &format!("http://127.0.0.1:{port}/")).await };
    for port in [endless.port, chunked.port] {
        assert_eq!(run(port).await, Err("HTTP hook response body is larger than 1 MiB".to_string()));
    }
    assert_eq!(run(short.port).await, Ok("{}".to_string()));
    assert!(run(long.port).await.unwrap_err().starts_with("HTTP request failed: "));

    // 慢慢送也受總時間限制。
    let mut hook = handler(&format!("http://127.0.0.1:{}/", Server::start(|_| Reply::Hold(b"HTTP/1.1 200 OK\r\n\r\n{".to_vec())).await.port));
    hook.timeout = HookTimeout::After(Duration::from_millis(300));
    assert_eq!(call(&net(&[], &[]), &hook, &HttpHookLimits::default()).await, Err("timed out".to_string()));
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[tokio::test]
async fn connection_errors_and_statuses() {
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let url = |port: u16| format!("http://u:p@127.0.0.1:{port}/a?b=c");
    let got = post(&net(&[], &[]), &url(closed)).await;
    assert_eq!(got, Err(format!("connect ECONNREFUSED 127.0.0.1:{closed}")));
    assert_eq!(post(&net(&[], &[]), "http://name.invalid/").await, Err("could not resolve host name.invalid".to_string()));
    for status in [301, 307, 403, 500] {
        let server = Server::start(move |_| {
            Reply::Close(format!("HTTP/1.1 {status} X\r\nlocation: /next\r\ncontent-length: 2\r\n\r\n{{}}").into_bytes())
        })
        .await;
        let want = format!("HTTP {status} from http://127.0.0.1:{}/a", server.port);
        assert_eq!(post(&net(&[], &[]), &url(server.port)).await, Err(want));
        assert_eq!(server.heads().len(), 1, "不跟隨轉址");
    }
}

/// 第一個位址連不上時改試下一個（全部都已通過檢查）。
#[tokio::test]
async fn tries_the_next_checked_address() {
    let server = Server::start(|_| ok("{}")).await;
    let got = post(&net(&["::1", "127.0.0.1"], &[]), &format!("http://name.invalid:{}/", server.port)).await;
    assert_eq!(got, Ok("{}".to_string()));
    let head = server.heads().remove(0).to_lowercase();
    assert!(head.contains(&format!("\r\nhost: name.invalid:{}\r\n", server.port)), "{head}");
    assert!(head.contains("\r\nconnection: close\r\n") && !head.contains("accept-encoding"), "{head}");
}

/// H8：以主機名稱（不是 IP）驗證憑證；不受信任或名稱不符都是失敗，請求沒有送出。
#[tokio::test]
async fn tls_verifies_ca_and_host_name() {
    let (root, config) = tls_server("hook.invalid");
    let server = Server::start_tls(config, |_| ok("{}")).await;
    let with = |trusted: bool| {
        let mut net = net(&["127.0.0.1"], &[]);
        let other = tls_server("hook.invalid").0;
        net.tls = Some(client_config_with_roots(vec![if trusted { root.clone() } else { other }]));
        net
    };
    let url = |host: &str| format!("https://{host}:{}/", server.port);
    assert_eq!(post(&with(true), &url("hook.invalid")).await, Ok("{}".to_string()));
    assert_eq!(server.heads().len(), 1);
    for (net, host) in [(with(false), "hook.invalid"), (with(true), "other.invalid"), (with(true), "127.0.0.1")] {
        let error = post(&net, &url(host)).await.unwrap_err();
        assert!(error.starts_with("TLS error: "), "{host}: {error}");
    }
    assert_eq!(server.heads().len(), 1);
}

/// 經 proxy 的 `https`：TLS 在通道內進行，驗證的仍是目的主機。
#[tokio::test]
async fn tls_through_a_proxy_tunnel() {
    let (root, config) = tls_server("hook.invalid");
    let server = Server::start_tls(config, |_| ok("{}")).await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy = format!("http://{}", listener.local_addr().unwrap());
    let port = server.port;
    let relay = tokio::spawn(async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let (mut client, _) = listener.accept().await.unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(client.read_u8().await.unwrap());
        }
        client.write_all(b"HTTP/1.1 200 OK\r\nvia: test\r\n\r\n").await.unwrap();
        let mut upstream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
        String::from_utf8(head).unwrap()
    });
    let mut net = net(&[], &[("HTTPS_PROXY", &proxy)]);
    net.tls = Some(client_config_with_roots(vec![root]));
    assert_eq!(post(&net, "https://hook.invalid/x").await, Ok("{}".to_string()));
    assert!(relay.await.unwrap().starts_with("CONNECT hook.invalid:443 HTTP/1.1\r\n"));
    assert_eq!(server.lines(), ["POST /x HTTP/1.1"]);
}
