//! REQ-091 FR-091-07／FR-091-10：背景工作等待時的 check-in 排程。
//!
//! - 首個 check-in 間隔＝`CLAUDE_CODE_GOAL_CHECKIN_MINUTES`（預設 30 分鐘）。
//! - 之後每次間隔加倍，最多為首個間隔的 4 倍（30m → 1h → 2h → 2h）。
//! - 每個 goal 主動 check-in 最多 `GOAL_MAX_CHECKINS` 次。
//! - 值為 0 時同時停用 check-in 與自動重試。

use super::{GoalState, GOAL_DEFAULT_CHECKIN_MINUTES, GOAL_MAX_CHECKINS};

/// 調整首個 check-in 間隔（分鐘）的環境變數；`0` 停用 check-in 與自動重試。
pub const GOAL_CHECKIN_ENV: &str = "CLAUDE_CODE_GOAL_CHECKIN_MINUTES";

/// 間隔倍增上限（相對首個間隔）。
const MAX_INTERVAL_FACTOR: u64 = 4;

/// 解析環境變數原始值；未設定或無法解析時回預設 30。
pub fn checkin_minutes_from(raw: Option<&str>) -> u64 {
    raw.and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(GOAL_DEFAULT_CHECKIN_MINUTES)
}

/// 從 `CLAUDE_CODE_GOAL_CHECKIN_MINUTES` 讀取首個 check-in 間隔。
pub fn checkin_minutes_from_env() -> u64 {
    checkin_minutes_from(std::env::var(GOAL_CHECKIN_ENV).ok().as_deref())
}

/// `0` 停用自動重試（FR-091-10）。
pub fn retries_enabled(checkin_minutes: u64) -> bool {
    checkin_minutes != 0
}

/// 第 `sent` 次（0 起算）check-in 的間隔分鐘數：首個間隔 × 2^sent，上限 4 倍。
pub fn interval_minutes(base: u64, sent: u32) -> u64 {
    let factor = 1u64.checked_shl(sent).unwrap_or(u64::MAX).min(MAX_INTERVAL_FACTOR);
    base.saturating_mul(factor)
}

/// 已等待 `waited_seconds` 秒時是否該送出 check-in。
pub fn checkin_due(base: u64, sent: u32, waited_seconds: u64) -> bool {
    base != 0 && sent < GOAL_MAX_CHECKINS && waited_seconds >= interval_minutes(base, sent) * 60
}

/// 回合結束時背景工作仍在跑：記錄開始等待時間，到期則回傳 check-in 提示並計次。
/// 回傳 None 表示本回合只跳過評估、不送 check-in。
pub fn on_background_wait(g: &mut GoalState, now: u64, tasks: &[String]) -> Option<String> {
    let since = *g.waiting_since.get_or_insert(now);
    if !checkin_due(g.checkin_minutes, g.checkins_sent, now.saturating_sub(since)) {
        return None;
    }
    g.checkins_sent += 1;
    g.waiting_since = Some(now);
    Some(checkin_prompt(&g.condition, tasks))
}

/// check-in 提示：列出運行中任務，要求確認進度或修掉卡住的任務。
pub fn checkin_prompt(condition: &str, tasks: &[String]) -> String {
    let mut out = format!(
        "[/goal check-in] Goal「{condition}」仍在等待背景工作。運行中的任務：\n"
    );
    for t in tasks {
        out.push_str(&format!("- {t}\n"));
    }
    out.push_str("請確認這些任務仍有進展；若有卡住的任務，請修復或停止它，再繼續朝目標前進。");
    out
}

#[cfg(test)]
mod tests;
