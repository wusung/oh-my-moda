//! 過長文字的摘錄與給模型的訊息；一律以 Unicode 字元計算（NFR-294-01）。

use super::store::Saved;
use std::fmt::Display;

/// 失敗結果超過這個字元數才截斷（FR-294-02、FR-294-05）。
pub const EXCERPT_THRESHOLD: usize = 11_000;
/// 截斷後開頭與結尾各保留的字元數。
pub const EXCERPT_SIDE: usize = 5_000;
/// 存檔訊息附帶的開頭預覽。
pub const PREVIEW_CHARS: usize = 2_000;

/// `text` 開頭最多 `n` 個字元。
pub fn first_chars(text: &str, n: usize) -> &str {
    text.char_indices().nth(n).map_or(text, |(i, _)| &text[..i])
}

/// `text` 結尾最多 `n` 個字元。
pub fn last_chars(text: &str, n: usize) -> &str {
    match n.checked_sub(1) {
        None => "",
        Some(n) => text.char_indices().rev().nth(n).map_or(text, |(i, _)| &text[i..]),
    }
}

/// 超過 [`EXCERPT_THRESHOLD`] 時只留頭尾並標示移除的字數；沒超過回 `None`。
pub fn head_and_tail(text: &str) -> Option<String> {
    let chars = text.chars().count();
    (chars > EXCERPT_THRESHOLD)
        .then(|| join(first_chars(text, EXCERPT_SIDE), chars - 2 * EXCERPT_SIDE, last_chars(text, EXCERPT_SIDE)))
}

fn join(head: &str, removed: usize, tail: &str) -> String {
    format!("{head}\n\n... [{removed} characters truncated] ...\n\n{tail}")
}

/// 已存檔的訊息與預覽（格式比照 Claude Code）。`text` 是輸出的開頭，至少含預覽的長度。
pub fn saved_message(saved: &Saved, text: &str, preview_chars: usize) -> String {
    let (size, path) = (human_size(saved.total_bytes), saved.path.display());
    let place = if saved.stored_bytes < saved.total_bytes {
        format!("Only the first {} was saved to: {path}", human_size(saved.stored_bytes))
    } else {
        format!("Full output saved to: {path}")
    };
    let preview = first_chars(text, preview_chars);
    format!("Output too large ({size}). {place}\n\nPreview (first 2KB):\n{preview}\n...")
}

/// 未能存檔時的摘錄（FR-294-08）。`head`、`tail` 是輸出的開頭與結尾，`limit` 是有效結果的字元上限；
/// 摘錄不超過 `limit`，因此不會送出完整內容。
pub fn unsaved_message(total_bytes: u64, total_chars: u64, reason: &dyn Display, head: &str, tail: &str, limit: usize) -> String {
    let side = EXCERPT_SIDE.min(limit / 2);
    let removed = usize::try_from(total_chars).unwrap_or(usize::MAX).saturating_sub(2 * side);
    format!(
        "Output too large ({}). The full output could not be saved ({reason}). Showing the start and the end:\n\n{}",
        human_size(total_bytes),
        join(first_chars(head, side), removed, last_chars(tail, side))
    )
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 3] = ["KB", "MB", "GB"];
    if bytes < 1024 {
        return format!("{bytes} bytes");
    }
    let mut size = bytes as f64 / 1024.0;
    let mut unit = 0;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.1}{}", UNITS[unit])
}

#[cfg(test)]
mod tests;
