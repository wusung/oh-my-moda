//! D-106：未啟用 watchdog 時的預設重試（REQ-168 B 節，model 層驗收）。
//!
//! AC-168-31：標示「兩條路徑」的案例以 [`PATHS`] 對 anthropic 與 moda 各跑一次。
//! 等待與亂數由 [`FakeClock`] 注入，不真的等待；read timeout 案例的逾時設為 200 ms。

#[path = "d106_support/mod.rs"] mod d106_support;
use d106_support::*;
use oh_my_moda_model::error::{HttpStatusError, http_status_of};
use oh_my_moda_model::retry::{original_message, parse_max_retries};
use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, ModaModel, RetryPolicy};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn model(path: Path, url: String, clock: &Arc<FakeClock>, max_retries: u32) -> Arc<dyn Model> {
    let timeouts = ClientTimeouts { connect: Duration::from_secs(5), read: Duration::from_millis(200), ..Default::default() };
    let policy = RetryPolicy { max_retries, ..RetryPolicy::default() };
    let key = Some("test-key".to_string());
    match path {
        Path::Anthropic => Arc::new(
            AnthropicModel::with_timeouts(url, key, "m".into(), timeouts)
                .with_retry_policy(policy)
                .with_retry_timer(clock.clone()),
        ),
        Path::Moda => Arc::new(
            ModaModel::with_timeouts(url, key, timeouts)
                .with_default_model(Some("m".into()))
                .with_retry_policy(policy)
                .with_retry_timer(clock.clone()),
        ),
    }
}

struct Run {
    result: anyhow::Result<Generation>,
    requests: usize,
    waits: Vec<Duration>,
}

impl Run {
    fn error(&self) -> String {
        self.result.as_ref().expect_err("應失敗").to_string()
    }

    fn assert_pong(&self, requests: usize, what: &str) {
        let generation = self.result.as_ref().unwrap_or_else(|e| panic!("{what}：應成功，實際 {e}"));
        assert_eq!(generation.text, "pong", "{what}");
        assert_eq!(self.requests, requests, "{what}");
    }
}

async fn run_with(path: Path, script: Vec<Act>, max_retries: u32, clock: Arc<FakeClock>) -> Run {
    let stub = stub(path, script).await;
    let result = model(path, stub.url(), &clock, max_retries).generate("hi", None).await;
    Run { result, requests: stub.requests(), waits: clock.waits() }
}

async fn run(path: Path, script: Vec<Act>) -> Run {
    run_with(path, script, 10, FakeClock::seeded(1)).await
}

fn http(code: u16, headers: &[(&'static str, &str)], body: Value) -> Act {
    Act::Http(code, headers.iter().map(|(k, v)| (*k, v.to_string())).collect(), body.to_string())
}

// ── 兩條路徑（AC-168-31：01、18～21、24～26） ──

#[tokio::test]
async fn ac01_429_once_then_success() {
    for path in PATHS {
        run(path, vec![status(429), Act::Ok]).await.assert_pong(2, &format!("{path:?}"));
    }
}

#[tokio::test]
async fn ac18_retry_count_default_override_and_cap() {
    for path in PATHS {
        for (env, requests) in [("", 11), ("3", 4), ("20", 16)] {
            let r = run_with(path, vec![status(429)], parse_max_retries(env).unwrap(), FakeClock::fixed(0.0)).await;
            assert_eq!(r.requests, requests, "{path:?} {env:?}");
            assert!(r.error().contains(&format!("gave up after {} retries", requests - 1)), "{}", r.error());
        }
    }
}

#[tokio::test]
async fn ac19_retry_after() {
    for path in PATHS {
        for clock in [FakeClock::fixed(0.0), FakeClock::fixed(1.0), FakeClock::seeded(7)] {
            let r = run_with(path, vec![http(429, &[("retry-after", "30")], json!({})), Act::Ok], 10, clock).await;
            r.assert_pong(2, "retry-after: 30");
            assert!(r.waits[0] >= Duration::from_secs(30) && r.waits[0] <= Duration::from_millis(37_500), "{:?}", r.waits);
        }

        let r = run(path, vec![http(429, &[("retry-after", "61")], json!({}))]).await;
        assert_eq!(r.requests, 1, "{path:?}");
        assert!(r.error().contains("HTTP 429") && r.error().contains("61s"), "{}", r.error());
        assert!(r.waits.is_empty());

        let date = "Tue, 22 Dec 2026 08:00:00 GMT";
        let r = run(path, vec![http(429, &[("retry-after", date)], json!({})), Act::Ok]).await;
        r.assert_pong(2, "HTTP date");
        assert!(r.waits[0] <= Duration::from_millis(625), "{:?}", r.waits);
    }
}

#[tokio::test]
async fn ac20_5xx_and_connection_reset_then_success() {
    for path in PATHS {
        for first in [status(500), status(502), status(504), status(408), Act::Reset] {
            let what = format!("{path:?} {first:?}");
            run(path, vec![first, Act::Ok]).await.assert_pong(2, &what);
        }
    }
}

/// 非串流 JSON 本體傳到一半中斷也屬連線錯誤（FR-168-17）。
#[tokio::test]
async fn ac20_truncated_json_body_then_success() {
    for path in PATHS {
        let half = Act::Http(200, vec![("transfer-encoding", "chunked".into())], "ff\r\n{\"content\":".into());
        run(path, vec![half, Act::Ok]).await.assert_pong(2, &format!("{path:?}"));
    }
}

#[tokio::test]
async fn ac20_connection_refused_is_retried() {
    for path in PATHS {
        let clock = FakeClock::fixed(0.0);
        let err = model(path, "http://127.0.0.1:1".into(), &clock, 10).generate("hi", None).await.unwrap_err();
        assert_eq!(clock.waits().len(), 10, "{path:?}");
        assert!(err.to_string().contains("127.0.0.1"), "{err}");
    }
}

#[tokio::test]
async fn ac21_read_timeout_is_retried_once() {
    for path in PATHS {
        run(path, vec![Act::Hang, Act::Ok]).await.assert_pong(2, &format!("{path:?}"));
        let r = run(path, vec![Act::Hang]).await;
        assert_eq!(r.requests, 2, "{path:?}");
        assert!(r.error().contains("read timeout"), "{}", r.error());
    }
}

#[tokio::test]
async fn ac24_client_errors_and_should_retry_false_are_not_retried() {
    for path in PATHS {
        let mut cases: Vec<(u16, Act)> = [400, 401, 402, 403, 404].map(|c| (c, status(c))).into();
        for code in [429, 503] {
            cases.push((code, http(code, &[("x-should-retry", "false")], json!({}))));
        }
        for (code, act) in cases {
            let r = run(path, vec![act]).await;
            assert_eq!(r.requests, 1, "{path:?} {code}");
            assert_eq!(http_status_of(r.result.as_ref().unwrap_err()), Some(code));
            assert!(!r.error().contains("gave up"), "沒有重試就不附說明：{}", r.error());
        }
    }
}

#[tokio::test]
async fn ac24_unparseable_2xx_is_not_retried() {
    for path in PATHS {
        let r = run(path, vec![Act::Http(200, vec![], "not json".into())]).await;
        assert_eq!(r.requests, 1, "{path:?}");
        assert!(r.error().contains("failed to parse response"), "{}", r.error());
    }
}

/// 不受信任的自簽憑證：只連線一次。
#[tokio::test]
#[allow(deprecated)] // ring provider（與 tls 模組相同）
async fn ac24_tls_certificate_failure_is_not_retried() {
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let key = rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der());
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.cert.der().clone()], key.into())
        .unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
    for path in PATHS {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("https://localhost:{}", listener.local_addr().unwrap().port());
        let count = Arc::new(AtomicUsize::new(0));
        let (counter, acceptor) = (count.clone(), acceptor.clone());
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                counter.fetch_add(1, Ordering::SeqCst);
                let _ = acceptor.accept(tcp).await;
            }
        });
        let clock = FakeClock::fixed(0.0);
        let err = model(path, url, &clock, 10).generate("hi", None).await.unwrap_err();
        assert!(err.to_string().contains("certificate"), "{err}");
        assert!(clock.waits().is_empty(), "{path:?}：{err}");
        // 模型清單查詢（不重試）與模型請求各一次連線。
        assert_eq!(count.load(Ordering::SeqCst), 2, "{path:?}");
    }
}

#[tokio::test]
async fn ac25_exhausted_quota_is_not_retried() {
    let padding = "x".repeat(400);
    for path in PATHS {
        for error in [
            json!({"details": {"error_code": "enforced_spend_limit_reached"}, "type": "rate_limit_error"}),
            json!({"type": "insufficient_quota"}),
            json!({"type": "budget_exceeded"}),
        ] {
            for body in [json!({"error": error}), json!({"a_padding": padding, "error": error})] {
                let r = run(path, vec![http(429, &[], body.clone())]).await;
                assert_eq!(r.requests, 1, "{path:?} {body}");
            }
        }
        let only_message = json!({"error": {"type": "rate_limit_error", "message": "budget_exceeded: insufficient_quota"}});
        run(path, vec![http(429, &[], only_message), Act::Ok]).await.assert_pong(2, "只有 message 提到額度");
    }
}

#[tokio::test]
async fn ac26_backoff_sequence_with_jitter() {
    const BASE_MS: [u64; 10] = [500, 1000, 2000, 4000, 8000, 16000, 32000, 32000, 32000, 32000];
    for path in PATHS {
        let mut sequences = Vec::new();
        for seed in [1, 2] {
            let r = run_with(path, vec![status(503)], 10, FakeClock::seeded(seed)).await;
            assert_eq!(r.waits.len(), 10, "{path:?}");
            for (wait, base) in r.waits.iter().zip(BASE_MS) {
                let base = Duration::from_millis(base);
                assert!(*wait >= base && *wait <= base.mul_f64(1.25), "{wait:?} / {base:?}");
            }
            assert!(r.waits.iter().sum::<Duration>() >= Duration::from_millis(159_500));
            sequences.push(r.waits);
        }
        assert_ne!(sequences[0], sequences[1], "不同種子應得到不同序列");
    }
}

/// AC-168-27：前 30 秒（虛擬時間）都回 429，之後 200。
#[tokio::test]
async fn ac27_survives_30s_cooldown() {
    for path in PATHS {
        let clock = FakeClock::fixed(0.0);
        let server_clock = clock.clone();
        let stub = stub_with(path, move |_| {
            if server_clock.elapsed() < Duration::from_secs(30) { status(429) } else { Act::Ok }
        })
        .await;
        let generation = model(path, stub.url(), &clock, 10).generate("hi", None).await.expect("冷卻後成功");
        assert_eq!(generation.text, "pong");
        assert_eq!(clock.elapsed(), Duration::from_millis(31_500), "無抖動時第 6 次重試後恢復");
    }
}

/// AC-168-30（model 層）：用盡後保留型別與原訊息。
#[tokio::test]
async fn ac30_exhausted_error_keeps_type_and_message() {
    for path in PATHS {
        let r = run(path, vec![status(429)]).await;
        let err = r.result.as_ref().unwrap_err();
        assert_eq!(err.downcast_ref::<HttpStatusError>().map(|e| e.status), Some(429));
        assert!(r.error().contains("HTTP 429") && r.error().contains("stub says no"), "{}", r.error());
        assert!(original_message(err).ends_with('}'), "{}", original_message(err));
    }
}

// ── 只適用串流（anthropic） ──

fn start() -> Value {
    json!({"type": "message_start", "message": {"usage": {"input_tokens": 1, "output_tokens": 1}}})
}

fn thinking() -> Vec<Value> {
    vec![
        start(),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "hmm"}}),
    ]
}

fn text(t: &str) -> Vec<Value> {
    vec![
        start(),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": t}}),
    ]
}

fn with(mut events: Vec<Value>, more: &[Value]) -> Vec<Value> {
    events.extend_from_slice(more);
    events
}

fn error_event(kind: &str) -> Value {
    json!({"type": "error", "error": {"type": kind, "message": "x"}})
}

#[tokio::test]
async fn ac22_no_retry_after_text_or_tool_use() {
    let tool = json!({"type": "content_block_start", "index": 0,
        "content_block": {"type": "tool_use", "id": "t1", "name": "bash", "input": {}}});
    for act in [
        Act::Sse(vec![start(), tool, error_event("overloaded_error")]),
    ] {
        let what = format!("{act:?}");
        let r = run(Path::Anthropic, vec![act, Act::Ok]).await;
        assert!(r.result.is_err(), "{what}");
        assert_eq!(r.requests, 1, "{what}");
    }
}

/// FR-168-27 / AC-168-34：部分文字後斷線，無區塊完成 → 可重送；第二次成功後歷史只保留第二次。
#[tokio::test]
async fn ac34_partial_text_then_disconnect_retries_once() {
    let r = run(Path::Anthropic, vec![
        Act::SseThenDrop(text("partial")),
        Act::Sse(with(text("pong"), &[json!({"type": "message_stop"})])),
    ]).await;
    r.assert_pong(2, "部分文字後斷線應重送");
}

/// FR-168-18：thinking 已完成（有 content_block_stop）後斷線 → 仍可重送，最多 2 次。
#[tokio::test]
async fn thinking_completed_then_disconnect_retries_at_most_twice() {
    let thinking_done = with(thinking(), &[json!({"type": "content_block_stop", "index": 0})]);
    // 第一次斷線（thinking 完成）→ 重送；第二次成功。
    let done = with(thinking_done.clone(), &[
        json!({"type": "content_block_start", "index": 1, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "pong"}}),
        json!({"type": "message_stop"}),
    ]);
    let r = run(Path::Anthropic, vec![Act::SseThenDrop(thinking_done.clone()), Act::Sse(done)]).await;
    r.assert_pong(2, "thinking 完成後斷線應重送");
    assert_eq!(r.result.as_ref().unwrap().thinking.len(), 1, "不得重複 thinking");

    // 持續斷線：thinking only 最多重試 2 次，共 3 個請求。
    let r = run(Path::Anthropic, vec![Act::SseThenDrop(thinking_done)]).await;
    assert!(r.result.is_err());
    assert_eq!(r.requests, 3);
}

/// FR-168-27：部分文字後收到 overloaded_error → 不重送，不切換 fallback（fallback_status None）。
#[tokio::test]
async fn partial_text_then_overloaded_error_no_retry_no_fallback() {
    let r = run(Path::Anthropic, vec![Act::Sse(with(text("partial"), &[error_event("overloaded_error")]))]).await;
    assert!(r.result.is_err());
    assert_eq!(r.requests, 1);
    let err = r.result.as_ref().expect_err("不得重送");
    assert_eq!(oh_my_moda_model::error::fallback_status_of(err), None, "不得切換 fallback");
}

#[tokio::test]
async fn ac23_thinking_only_is_retried_at_most_twice() {
    let done = with(thinking(), &[
        json!({"type": "content_block_start", "index": 1, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "pong"}}),
        json!({"type": "message_stop"}),
    ]);
    let r = run(Path::Anthropic, vec![Act::SseThenDrop(thinking()), Act::Sse(done)]).await;
    r.assert_pong(2, "thinking 後斷線");
    assert_eq!(r.result.as_ref().unwrap().thinking.len(), 1, "不得重複 thinking");

    let r = run(Path::Anthropic, vec![Act::SseThenDrop(thinking())]).await;
    assert!(r.result.is_err());
    assert_eq!(r.requests, 3);
}

/// FR-168-28 / AC-168-37：thinking 完成後只收到部分文字就斷線 → 該文字保留，不重送原請求。
#[tokio::test]
async fn ac37_partial_text_after_thinking_preserved_no_retry() {
    let r = run(Path::Anthropic, vec![Act::SseThenDrop(vec![
        start(),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "hmm"}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "content_block_start", "index": 1, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "partial text"}}),
    ])]).await;

    assert!(r.result.is_err());
    assert_eq!(r.requests, 1, "不應重送");
    let err = r.result.as_ref().expect_err("應失敗");
    let preserved = oh_my_moda_model::error::preserved_output_of(err);
    assert!(preserved.is_some(), "應攜帶 preserved 內容：{err}");
    let p = preserved.unwrap();
    assert_eq!(p.thinking.len(), 1, "thinking 應保留");
    assert_eq!(p.text, "partial text", "部分文字應保留");
}

/// FR-168-28 / AC-168-37：完成的 tool_use 與未完成的 tool_use 後斷線，
/// preserved 僅包含已完成的 tool_use（index 在 completed_blocks 內）。
#[tokio::test]
async fn ac37_completed_tool_use_preserved_after_disconnect() {
    let completed_tool = json!({"type": "content_block_start", "index": 0,
        "content_block": {"type": "tool_use", "id": "t1", "name": "bash", "input": {}}});
    let completed_tool_stop = json!({"type": "content_block_stop", "index": 0});
    let uncompleted_tool = json!({"type": "content_block_start", "index": 1,
        "content_block": {"type": "tool_use", "id": "t2", "name": "bash", "input": {}}});

    let r = run(Path::Anthropic, vec![Act::SseThenDrop(vec![
        start(),
        completed_tool.clone(),
        completed_tool_stop,
        uncompleted_tool,
        json!({"type": "content_block_delta", "index": 1, "delta": {"type": "input_json_delta", "partial_json": "{\"cmd\": \"echo hi\"}"}}),
    ])]).await;

    assert!(r.result.is_err());
    assert_eq!(r.requests, 1);
    let err = r.result.as_ref().expect_err("應失敗");
    let preserved = oh_my_moda_model::error::preserved_output_of(err);
    assert!(preserved.is_some(), "應攜帶 preserved 內容：{err}");
    let p = preserved.unwrap();
    assert_eq!(p.tool_calls.len(), 1, "只保留已完成的 tool_use：{p:?}");
    assert_eq!(p.tool_calls[0].id, "t1");
    assert_eq!(p.tool_calls[0].name, "bash");
}

/// FR-168-28 / AC-168-37：一般錯誤（非連線中斷，例如 401）不帶 preserved，只送 1 個請求。
#[tokio::test]
async fn ac37_general_error_no_preserved() {
    let r = run(Path::Anthropic, vec![
        Act::Http(401, vec![], json!({"error": {"type": "authentication_error", "message": "invalid key"}}).to_string()),
    ]).await;
    assert!(r.result.is_err());
    assert_eq!(r.requests, 1);
    let err = r.result.as_ref().expect_err("應失敗");
    assert!(oh_my_moda_model::error::preserved_output_of(err).is_none(), "401 不應帶 preserved");
}

/// FR-168-28 / AC-168-37：連線正常關閉但沒有 message_stop（read=Ok，finish 失敗），
/// output == Started 時仍應保留內容。
#[tokio::test]
async fn ac37_normal_close_without_stop_preserves_content() {
    let r = run(Path::Anthropic, vec![Act::Sse(vec![
        start(),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "partial text"}}),
        json!({"type": "content_block_stop", "index": 0}),
    ])]).await;
    // Sse 正常關閉但無 message_stop，read=Ok，finish() 失敗，視為中斷。
    assert!(r.result.is_err());
    assert_eq!(r.requests, 1);
    let err = r.result.as_ref().expect_err("應失敗");
    let preserved = oh_my_moda_model::error::preserved_output_of(err);
    assert!(preserved.is_some(), "無 message_stop 的正常關閉應視為中斷並保留：{err}");
    let p = preserved.unwrap();
    assert_eq!(p.text, "partial text", "文字應保留");
}

/// FR-168-28 / AC-168-37：只有 thinking 沒有完成（無 content_block_stop），斷線不保留。
/// thinking-only 仍可重送（最多 3 次），但不帶 preserved 內容。
#[tokio::test]
async fn ac37_thinking_not_completed_no_preserved() {
    let r = run(Path::Anthropic, vec![Act::SseThenDrop(vec![
        start(),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "hmm"}}),
        // 沒有 content_block_stop，所以 thinking 未完成
    ])]).await;

    assert!(r.result.is_err());
    // thinking-only 可重送，最多 3 次（AC-168-23），不檢查次數
    let err = r.result.as_ref().expect_err("應失敗");
    // thinking 未完成，output != Started，不應保留
    assert!(oh_my_moda_model::error::preserved_output_of(err).is_none(), "thinking 未完成不應保留");
}

/// FR-168-17：輸出前的 `overloaded_error`／`api_error` 事件與提早結束的串流可重試，其他事件不重試。
#[tokio::test]
async fn stream_failures_before_output() {
    for act in [
        Act::Sse(vec![start(), error_event("overloaded_error")]),
        Act::Sse(vec![start(), error_event("api_error")]),
        Act::Sse(vec![start()]),
        Act::SseThenDrop(vec![start()]),
    ] {
        let what = format!("{act:?}");
        run(Path::Anthropic, vec![act, Act::Ok]).await.assert_pong(2, &what);
    }
    let r = run(Path::Anthropic, vec![Act::Sse(vec![error_event("invalid_request_error")]), Act::Ok]).await;
    assert_eq!(r.requests, 1);
}
