//! 進度列與完成列的文字（純函式：經過時間由呼叫端傳入）。

use oh_my_moda_agent::stream_status::{Snapshot, Thinking};
use std::time::Duration;

const SYMBOLS: [char; 6] = ['·', '✢', '*', '✶', '✻', '✽'];
const SYMBOL_INTERVAL_MS: u128 = 120;
/// thinking 結束後，`thought for` 顯示的時間。
const THOUGHT_SHOWN: Duration = Duration::from_secs(2);

/// `12s`；1 分鐘以上為 `1m 5s`。
pub(super) fn duration(elapsed: Duration) -> String {
    let secs = elapsed.as_secs();
    if secs >= 60 { format!("{}m {}s", secs / 60, secs % 60) } else { format!("{secs}s") }
}

/// 未滿 1000 為整數，以上為固定一位小數的 `k`。
pub(super) fn tokens(n: u64) -> String {
    if n < 1000 { format!("{n} tokens") } else { format!("{:.1}k tokens", n as f64 / 1000.0) }
}

/// thinking 加註；沒有要顯示的為 `None`。依「本段 thinking」的時間，不是整回合時間。
pub(super) fn thinking_note(thinking: Thinking) -> Option<String> {
    match thinking {
        Thinking::Active(elapsed) => Some(
            match elapsed.as_secs() {
                0..10 => "thinking",
                10..20 => "still thinking",
                20..30 => "thinking more",
                _ => "thinking some more",
            }
            .to_string(),
        ),
        Thinking::Ended { lasted, ago } => (ago < THOUGHT_SHOWN).then(|| format!("thought for {}s", lasted.as_secs())),
    }
}

fn symbol(elapsed: Duration) -> char {
    SYMBOLS[(elapsed.as_millis() / SYMBOL_INTERVAL_MS) as usize % SYMBOLS.len()]
}

/// 壓縮對話時的進度列：`✶ Compacting conversation… (3s)`。
pub(super) fn compacting(elapsed: Duration) -> String {
    format!("{} Compacting conversation… ({})", symbol(elapsed), duration(elapsed))
}

/// 進度列：`✶ <動詞>… (12s · ↓ 635 tokens · thinking)`；收到回應前沒有括號。
pub(super) fn progress(elapsed: Duration, verb: &str, stream: &Snapshot) -> String {
    let symbol = symbol(elapsed);
    if !stream.received {
        return format!("{symbol} {verb}…");
    }
    let note = stream.thinking.and_then(thinking_note).map_or(String::new(), |n| format!(" · {n}"));
    format!("{symbol} {verb}… ({} · ↓ {}{note})", duration(elapsed), tokens(stream.output_tokens))
}

/// 完成列：`✻ <動詞過去式> for 36s · done 9:54 PM`。
pub(super) fn done(elapsed: Duration, verb: &str, at: chrono::NaiveTime) -> String {
    format!("✻ {verb} for {} · done {}", duration(elapsed), at.format("%-I:%M %p"))
}
