//! `--remote-control-client` 斷線後的重試間隔（REQ-395 FR-395-02）。

use std::time::{Duration, Instant};

/// 伺服器只保留斷線的對話 10 分鐘，超過就不再嘗試。
const GIVE_UP: Duration = Duration::from_secs(10 * 60);
/// 主機連得到但沒有伺服器在監聽：只等這麼久，讓伺服器有時間重新啟動。
const REFUSED_GIVE_UP: Duration = Duration::from_secs(15);
const MAX_DELAY_SECS: u64 = 15;

/// 一次斷線的重試狀態。
pub struct Retry {
    started: Instant,
    refused_since: Option<Instant>,
    attempts: u32,
}

impl Retry {
    pub fn new(now: Instant) -> Self {
        Self { started: now, refused_since: None, attempts: 0 }
    }

    /// 一次嘗試失敗後，下一次之前要等多久；`None` 表示放棄。`refused`：連線被拒絕（沒有伺服器在監聽）。
    pub fn after_failure(&mut self, refused: bool, now: Instant) -> Option<Duration> {
        let since = refused.then(|| *self.refused_since.get_or_insert(now));
        self.refused_since = since;
        let refused_too_long = since.is_some_and(|s| now.saturating_duration_since(s) >= REFUSED_GIVE_UP);
        if refused_too_long || now.saturating_duration_since(self.started) >= GIVE_UP {
            return None;
        }
        let delay = 1u64.checked_shl(self.attempts).unwrap_or(MAX_DELAY_SECS).min(MAX_DELAY_SECS);
        self.attempts += 1;
        Some(Duration::from_secs(delay))
    }
}

#[cfg(test)]
mod tests;
