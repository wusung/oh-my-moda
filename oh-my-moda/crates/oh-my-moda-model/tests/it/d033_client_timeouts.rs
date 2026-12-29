//! D-033：模型 client 不再以總時限切斷回應；後端不回應時在閒置讀取逾時後失敗。
//!
//! 以注入的小逾時值（閒置讀取 1 秒）代替正式值，讓「總耗時遠超過閒置逾時但資料持續
//! 抵達」的情境在數秒內跑完：舊的總時限（`.timeout()`）下這些請求必定失敗。

use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ClientTimeouts};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const READ_TIMEOUT: Duration = Duration::from_secs(1);
/// 每段資料的間隔：小於閒置逾時，但累計總耗時遠大於閒置逾時。
const GAP: Duration = Duration::from_millis(400);
const PIECES: usize = 6;

fn model(addr: std::net::SocketAddr) -> AnthropicModel {
    AnthropicModel::with_timeouts(
        format!("http://{}", addr),
        Some("test-key".to_string()),
        "test-model".to_string(),
        ClientTimeouts {
            connect: Duration::from_secs(1),
            read: READ_TIMEOUT,
            ..Default::default()
        },
    )
    .with_default_max_tokens(32_000) // D-060：固定預設，不抓模型清單（stub 只收一個請求）
}

/// 讀完 HTTP 請求（標頭＋Content-Length 本體）。
async fn read_request(sock: &mut TcpStream) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = sock.read(&mut tmp).await.unwrap();
        assert!(n > 0, "client closed before sending request");
        buf.extend_from_slice(&tmp[..n]);
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
            let len = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .map(|v| v.trim().parse::<usize>().unwrap())
                .unwrap_or(0);
            while buf.len() < end + 4 + len {
                let n = sock.read(&mut tmp).await.unwrap();
                assert!(n > 0);
                buf.extend_from_slice(&tmp[..n]);
            }
            return;
        }
    }
}

/// 啟動假伺服器：先回標頭，再把 `body` 切成 `PIECES` 段、每段間隔 `GAP` 寫出。
async fn spawn_slow_server(content_type: &'static str, body: String) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        read_request(&mut sock).await;
        let head = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            content_type,
            body.len()
        );
        sock.write_all(head.as_bytes()).await.unwrap();
        let bytes = body.into_bytes();
        let step = bytes.len().div_ceil(PIECES);
        for piece in bytes.chunks(step) {
            tokio::time::sleep(GAP).await;
            sock.write_all(piece).await.unwrap();
            sock.flush().await.unwrap();
        }
    });
    addr
}

#[tokio::test]
async fn non_streaming_response_slower_than_read_timeout_in_total_succeeds() {
    let body = serde_json::json!({
        "content": [{"type": "text", "text": "critique feedback ".repeat(20)}],
        "usage": {"input_tokens": 3, "output_tokens": 5}
    })
    .to_string();
    let addr = spawn_slow_server("application/json", body).await;
    let started = Instant::now();
    let generation = model(addr).generate("hi", None).await.expect("generate");
    assert!(
        started.elapsed() > READ_TIMEOUT * 2,
        "test must exceed the idle timeout in total, took {:?}",
        started.elapsed()
    );
    assert!(generation.text.starts_with("critique feedback"));
}

#[tokio::test]
async fn streaming_response_slower_than_read_timeout_in_total_is_not_cut() {
    let mut body = String::new();
    for i in 0..PIECES {
        body.push_str(&format!(
            "event: content_block_delta\ndata: {}\n\n",
            serde_json::json!({"type": "content_block_delta", "index": 0,
                "delta": {"type": "text_delta", "text": format!("part{} ", i)}})
        ));
    }
    body.push_str("event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n");
    let addr = spawn_slow_server("text/event-stream", body).await;
    let started = Instant::now();
    let mut sink = |_: serde_json::Value| {};
    let generation = model(addr)
        .generate_with_events("hi", None, &mut sink)
        .await
        .expect("stream");
    assert!(started.elapsed() > READ_TIMEOUT * 2);
    assert!(
        generation.text.contains("part0"),
        "text: {}",
        generation.text
    );
    assert!(
        generation.text.contains("part5"),
        "text: {}",
        generation.text
    );
}

#[tokio::test]
async fn silent_backend_fails_with_read_timeout_instead_of_hanging() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        read_request(&mut sock).await;
        // 不回任何資料、保持連線（模擬 litellm 卡住）。
        tokio::time::sleep(Duration::from_secs(60)).await;
        drop(sock);
    });
    let started = Instant::now();
    let result = tokio::time::timeout(Duration::from_secs(10), model(addr).generate("hi", None))
        .await
        .expect("must not hang past the read timeout");
    let err = result.expect_err("silent backend must fail").to_string();
    assert!(err.contains("read timeout"), "error: {}", err);
    assert!(
        err.contains("OMMD_MODEL_READ_TIMEOUT_SECS"),
        "error: {}",
        err
    );
    assert!(started.elapsed() >= READ_TIMEOUT);
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn defaults_are_connect_10s_read_120s() {
    let t = ClientTimeouts::default();
    assert_eq!(t.connect, Duration::from_secs(10));
    assert_eq!(t.read, Duration::from_secs(120));
}

/// describe() 應把 error source 鏈逐層揭露，不只顯示最外層泛用連線錯誤（D-083）。
#[tokio::test]
async fn describe_reveals_error_source_chain() {
    let timeouts = ClientTimeouts {
        connect: Duration::from_secs(10),
        read: Duration::from_secs(120),
        ..Default::default()
    };
    let err = reqwest::Client::new()
        .get("http://127.0.0.1:1/")
        .send()
        .await
        .unwrap_err();
    let msg = timeouts
        .describe("request to", "http://127.0.0.1:1/", &err)
        .to_string();
    assert!(
        msg.contains("error sending request") || msg.contains("connection refused"),
        "msg: {}",
        msg
    );
    // source 鏈應被逐層揭露。
    assert!(
        msg.contains(" <- ") || msg.contains("connection refused"),
        "msg: {}",
        msg
    );
}
