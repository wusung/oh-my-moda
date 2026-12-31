//! SA-332（REQ-303 B 節）：`API_TIMEOUT_MS` 只限制等待回應標頭，閒置逾時另計。

use oh_my_moda_model::client_timeouts::ApiTimeout;
use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, ModaModel, RetryPolicy};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const NO_RETRY: RetryPolicy = RetryPolicy {
    max_retries: 0,
    base_delay: Duration::ZERO,
    max_delay: Duration::from_secs(32),
    overloaded_base_delay: Duration::from_millis(500),
    overloaded_max_delay: Duration::from_secs(32),
};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// 讀完一個請求，回是否為 POST。
async fn read_request(sock: &mut TcpStream) -> bool {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 4096]);
    loop {
        let n = sock.read(&mut tmp).await.unwrap_or(0);
        if n == 0 {
            return false;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post");
        }
    }
}

/// POST：等 `header_delay` 後送標頭，再每隔 `gap` 送一段本體；GET（模型清單）回 404。
async fn serve(content_type: &'static str, header_delay: Duration, gap: Duration, pieces: Vec<String>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            if !read_request(&mut sock).await {
                let _ = sock.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").await;
                continue;
            }
            tokio::time::sleep(header_delay).await;
            let head = format!("HTTP/1.1 200 OK\r\ncontent-type: {content_type}\r\nconnection: close\r\n\r\n");
            let _ = sock.write_all(head.as_bytes()).await;
            for piece in &pieces {
                tokio::time::sleep(gap).await;
                let _ = sock.write_all(piece.as_bytes()).await;
            }
        }
    });
    format!("http://{addr}")
}

/// 4 段文字加 `message_stop`，共 5 段。
fn sse() -> Vec<String> {
    let delta = serde_json::json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "x"}});
    let mut pieces = vec![format!("event: content_block_delta\ndata: {delta}\n\n"); 4];
    pieces.push("event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n".to_string());
    pieces
}

/// 以串流路徑送一次請求；回文字或錯誤訊息。
async fn anthropic(url: String, api_timeout: Option<ApiTimeout>, read: Duration) -> Result<String, String> {
    let timeouts = ClientTimeouts { connect: ms(2000), read, api_timeout };
    let model = AnthropicModel::with_timeouts(url, Some("k".into()), "m".into(), timeouts)
        .with_default_max_tokens(32_000)
        .with_retry_policy(NO_RETRY);
    model.generate("hi", None).await.map(|g| g.text).map_err(|e| e.to_string())
}

/// AC-303-09：標頭逾時的時間與訊息。
#[tokio::test]
async fn header_wait_is_limited() {
    let url = serve("text/event-stream", ms(5000), ms(0), sse()).await;
    let started = Instant::now();
    let err = anthropic(url, Some(ApiTimeout::Limit(ms(400))), ms(3000)).await.unwrap_err();
    assert!(started.elapsed() >= ms(400) && started.elapsed() < ms(2500), "{:?}", started.elapsed());
    assert!(err.contains("API_TIMEOUT_MS above 400"), "{err}");
}

/// AC-303-10 前半：標頭時限比閒置時限長時，不以閒置時限中斷。
#[tokio::test]
async fn header_wait_may_exceed_idle_timeout() {
    let url = serve("text/event-stream", ms(1200), ms(10), sse()).await;
    let text = anthropic(url, Some(ApiTimeout::Limit(ms(5000))), ms(500)).await;
    assert_eq!(text.as_deref(), Ok("xxxx"));
}

/// AC-303-10 後半：標頭已送達後，本體停頓由閒置時限處理。
#[tokio::test]
async fn stalled_body_hits_idle_timeout() {
    let url = serve("text/event-stream", ms(0), ms(3000), sse()).await;
    let err = anthropic(url, Some(ApiTimeout::Limit(ms(10_000))), ms(500)).await.unwrap_err();
    assert!(err.contains("read timeout") && err.contains("OMMD_MODEL_READ_TIMEOUT_SECS"), "{err}");
}

/// AC-303-11：串流總時間超過標頭時限仍成功。
#[tokio::test]
async fn streaming_is_not_limited_after_headers() {
    let url = serve("text/event-stream", ms(0), ms(300), sse()).await;
    let text = anthropic(url, Some(ApiTimeout::Limit(ms(700))), ms(3000)).await;
    assert_eq!(text.as_deref(), Ok("xxxx"));
}

/// AC-303-12：`0` 不限制等待標頭；未設時沿用閒置時限。
#[tokio::test]
async fn zero_waits_and_unset_keeps_idle_limit() {
    let url = serve("text/event-stream", ms(1200), ms(10), sse()).await;
    let text = anthropic(url.clone(), Some(ApiTimeout::Unlimited), ms(500)).await;
    assert_eq!(text.as_deref(), Ok("xxxx"));
    let err = anthropic(url, None, ms(500)).await.unwrap_err();
    assert!(err.contains("OMMD_MODEL_READ_TIMEOUT_SECS"), "{err}");
}

/// FR-303-08：非串流請求的時限涵蓋整個回應。
#[tokio::test]
async fn non_streaming_limit_covers_the_body() {
    let body = r#"{"choices":[{"message":{"content":"pong"}}]}"#;
    let pieces: Vec<String> = body.as_bytes().chunks(9).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    let url = serve("application/json", ms(0), ms(300), pieces).await;
    let run = |limit| {
        let timeouts = ClientTimeouts { connect: ms(2000), read: ms(3000), api_timeout: Some(ApiTimeout::Limit(limit)) };
        let model = ModaModel::with_timeouts(url.clone(), Some("k".into()), timeouts)
            .with_default_model(Some("m".into()))
            .with_retry_policy(NO_RETRY);
        async move { model.generate("hi", None).await.map(|g| g.text).map_err(|e| e.to_string()) }
    };
    let err = run(ms(700)).await.unwrap_err();
    assert!(err.contains("no complete response") && err.contains("API_TIMEOUT_MS"), "{err}");
    assert_eq!(run(ms(8000)).await.as_deref(), Ok("pong"));
}
