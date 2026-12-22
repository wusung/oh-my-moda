//! 重試的等待與亂數來源；測試注入假時鐘，不真的等待。

use async_trait::async_trait;
use std::time::Duration;

/// 等待與抖動來源。
#[async_trait]
pub trait RetryTimer: Send + Sync {
    /// 抖動比例的亂數，範圍 0.0～1.0。
    fn jitter(&self) -> f64;
    /// 等待 `delay`；須可由丟棄 future 中斷。
    async fn sleep(&self, delay: Duration);
}

/// 真實時鐘與亂數。
pub struct SystemTimer;

#[async_trait]
impl RetryTimer for SystemTimer {
    fn jitter(&self) -> f64 {
        rand::random()
    }

    async fn sleep(&self, delay: Duration) {
        tokio::time::sleep(delay).await;
    }
}
