//! D-108：529/overloaded 退避環境變數在預設重試模式套用（REQ-168 FR-168-26）。
//! FakeClock 不真的等待，僅記錄每次等待；驗證 529 與非 529 退避分別使用過載/預設
//! 基準與上限（AC-168-32）。環境變數解析與無效值行為見 retry/policy/tests.rs。

#[path = "d106_support/mod.rs"]
mod d106_support;
use d106_support::*;
use oh_my_moda_model::retry::RetryPolicy;
use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, ModaModel};
use std::sync::Arc;
use std::time::Duration;

fn model_with_policy(path: Path, url: String, clock: Arc<FakeClock>, policy: RetryPolicy) -> Arc<dyn Model> {
    let timeouts = ClientTimeouts { connect: Duration::from_secs(5), read: Duration::from_millis(200), ..Default::default() };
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

async fn run_persistent(path: Path, code: u16, policy: RetryPolicy, clock: Arc<FakeClock>) -> (usize, Vec<Duration>) {
    let stub = stub(path, vec![status(code)]).await;
    let _ = model_with_policy(path, stub.url(), clock.clone(), policy).generate("hi", None).await;
    (stub.requests(), clock.waits())
}

#[tokio::test]
async fn ac168_32_529_uses_overloaded_env_while_503_keeps_default() {
    // BASE=2000ms、MAX=64000ms，無抖動（FakeClock::fixed(0.0)）。
    let policy = RetryPolicy {
        overloaded_base_delay: Duration::from_millis(2000),
        overloaded_max_delay: Duration::from_millis(64000),
        ..RetryPolicy::default()
    };
    for path in PATHS {
        let clock = FakeClock::fixed(0.0);
        let (reqs, waits) = run_persistent(path, 529, policy.clone(), clock.clone()).await;
        assert_eq!(reqs, 11, "{path:?} 529 應重試 10 次後放棄");
        assert_eq!(
            waits,
            vec![
                Duration::from_millis(2000),
                Duration::from_millis(4000),
                Duration::from_millis(8000),
                Duration::from_millis(16000),
                Duration::from_millis(32000),
                Duration::from_millis(64000),
                Duration::from_millis(64000),
                Duration::from_millis(64000),
                Duration::from_millis(64000),
                Duration::from_millis(64000),
            ],
            "{path:?} 529 等待序列"
        );

        let clock = FakeClock::fixed(0.0);
        let (reqs, waits) = run_persistent(path, 503, policy.clone(), clock.clone()).await;
        assert_eq!(reqs, 11, "{path:?} 503 應重試 10 次後放棄");
        assert_eq!(
            waits,
            vec![
                Duration::from_millis(500),
                Duration::from_millis(1000),
                Duration::from_millis(2000),
                Duration::from_millis(4000),
                Duration::from_millis(8000),
                Duration::from_millis(16000),
                Duration::from_millis(32000),
                Duration::from_millis(32000),
                Duration::from_millis(32000),
                Duration::from_millis(32000),
            ],
            "{path:?} 503 等待序列應維持預設"
        );
    }
}
