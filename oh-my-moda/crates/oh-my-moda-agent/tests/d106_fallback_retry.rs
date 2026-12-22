//! D-106／REQ-168 FR-168-24、AC-168-30：預設重試與 fallback 鏈（REQ-174）的交互。
//!
//! 真的 `AnthropicModel`（零延遲）對本機假端點；依請求本文的 `model` 決定回覆並記錄順序。

use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::{AnthropicModel, RetryPolicy};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const OVERLOADED_SSE: &str =
    "data: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"busy\"}}\n\n";

/// `reply(model)` 回 (狀態碼, content-type, 本文)。
async fn stub(reply: fn(&str) -> (u16, &'static str, String)) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
            let body = loop {
                let n = sock.read(&mut tmp).await.unwrap_or(0);
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf).into_owned();
                let Some((head, body)) = text.split_once("\r\n\r\n") else {
                    if n == 0 { break None } else { continue }
                };
                let len = head
                    .lines()
                    .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                    .unwrap_or(0);
                if n == 0 || body.len() >= len {
                    break serde_json::from_str::<serde_json::Value>(body).ok();
                }
            };
            // 沒有本文＝模型清單查詢，不計入。
            let (status, ctype, body) = match body {
                Some(v) => {
                    let model = v["model"].as_str().unwrap().to_string();
                    log.lock().unwrap().push(model.clone());
                    reply(&model)
                }
                None => (404, "text/plain", String::new()),
            };
            let head = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = sock.write_all((head + &body).as_bytes()).await;
        }
    });
    (url, seen)
}

fn ok(text: &str) -> (u16, &'static str, String) {
    let body = serde_json::json!({"content": [{"type": "text", "text": text}], "stop_reason": "end_turn"});
    (200, "application/json", body.to_string())
}

async fn run(url: String, chain: &[&str]) -> anyhow::Result<String> {
    let model = AnthropicModel::new(url, Some("test-key".into()), "primary".into())
        .with_retry_policy(RetryPolicy { base_delay: Duration::ZERO, ..RetryPolicy::default() });
    let mut settings = Settings::default();
    settings.model.name = "primary".into();
    settings.fallback_model = (!chain.is_empty()).then(|| chain.iter().map(|s| s.to_string()).collect());
    AgenticLoop::new(Arc::new(model), HashMap::new(), Arc::new(settings)).run("hi".into(), None).await
}

fn count(seen: &Mutex<Vec<String>>, model: &str) -> usize {
    seen.lock().unwrap().iter().filter(|m| *m == model).count()
}

#[tokio::test]
async fn persistent_529_switches_after_three_requests() {
    let (url, seen) = stub(|m| if m == "primary" { (529, "text/plain", "busy".into()) } else { ok("from fb") }).await;
    assert!(run(url, &["fb"]).await.expect("fallback").contains("from fb"));
    assert_eq!(*seen.lock().unwrap(), ["primary", "primary", "primary", "fb"]);
}

/// 串流中的 overloaded（尚未輸出）與 HTTP 529 相同：只重試 2 次，且要真的切換。
#[tokio::test]
async fn persistent_overloaded_event_switches_after_three_requests() {
    let (url, seen) =
        stub(|m| if m == "primary" { (200, "text/event-stream", OVERLOADED_SSE.into()) } else { ok("from fb") }).await;
    assert!(run(url, &["fb"]).await.expect("fallback").contains("from fb"));
    assert_eq!((count(&seen, "primary"), count(&seen, "fb")), (3, 1));
}

/// 鏈上最後一個模型沒有下一個可切換，用滿 10 次。
#[tokio::test]
async fn last_model_in_chain_uses_full_retries() {
    let (url, seen) = stub(|_| (529, "text/plain", "busy".into())).await;
    let err = run(url, &["fb"]).await.unwrap_err().to_string();
    assert!(err.contains("all fallback models exhausted"), "{err}");
    assert_eq!((count(&seen, "primary"), count(&seen, "fb")), (3, 11));
}

#[tokio::test]
async fn persistent_429_never_reaches_fallback() {
    let (url, seen) = stub(|_| (429, "text/plain", "slow down".into())).await;
    let err = run(url, &["fb"]).await.unwrap_err();
    assert_eq!(oh_my_moda_model::http_status_of(&err), Some(429));
    assert!(err.to_string().contains("slow down"), "{err}");
    assert_eq!((count(&seen, "primary"), count(&seen, "fb")), (11, 0));
}
