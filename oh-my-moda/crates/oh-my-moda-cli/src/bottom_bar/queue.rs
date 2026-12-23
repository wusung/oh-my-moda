//! 排隊區：列在進度列正上方（REQ-308 FR-308-02、FR-308-03）。

use super::layout::wrap;
use crate::render::{tint, USER_PREFIX};
use console::measure_text_width;

const GRAY: &str = "90";
/// 排隊區最後一列；畫面判讀腳本以此列辨識排隊區，顯示排隊區時一定要有。
const QUEUED: &str = "  ⎿  Queued";
const HINT: &str = "Press up to edit queued messages";
/// 超過佇列上限時的提示（NFR-308-02）。
pub(super) const FULL: &str = "Message queue is full; your message is still in the input box.";

/// 最多 `max` 列。放不下時保留最新的項目，並以一列說明省略幾則；
/// 只剩兩列時不說明，只剩一列時只有 `Queued`。
pub(super) fn rows(items: &[String], width: usize, max: usize) -> Vec<String> {
    if items.is_empty() || max == 0 {
        return Vec::new();
    }
    let wrapped: Vec<Vec<String>> = items.iter().map(|i| item_rows(i, width)).collect();
    let all: usize = wrapped.iter().map(Vec::len).sum();
    let mut room = max - 1;
    let mut out: Vec<String> = Vec::new();
    if all <= room {
        out = wrapped.concat();
    } else if room > 0 {
        let explain = items.len() > 1 && room > 1;
        room -= explain as usize;
        let mut kept = 0;
        for rows in wrapped.iter().rev().take_while(|rows| {
            let fits = rows.len() <= room;
            room -= if fits { rows.len() } else { 0 };
            fits
        }) {
            out.splice(..0, rows.iter().cloned());
            kept += 1;
        }
        if kept == 0 {
            out = wrapped[items.len() - 1][..room].to_vec();
            if let Some(last) = out.last_mut() {
                last.push('…'); // `wrap` 在右側留一欄
            }
            kept = 1;
        }
        if explain {
            out.insert(0, format!("  … +{} more queued", items.len() - kept));
        }
    }
    out.push(QUEUED.to_string());
    out.iter().map(|row| tint(GRAY, row)).collect()
}

/// 與對話區的使用者訊息相同：第一列有前綴，其餘縮排對齊。
fn item_rows(text: &str, width: usize) -> Vec<String> {
    let indent = measure_text_width(USER_PREFIX);
    let (lines, _) = wrap(text, width.saturating_sub(indent + 1).max(2));
    let pad = " ".repeat(indent);
    lines.iter().enumerate().map(|(i, l)| format!("{}{l}", if i == 0 { USER_PREFIX } else { &pad })).collect()
}

/// 輸入列為空時的灰色提示，不是輸入內容；`caret`：以反白的第一個字表示游標。
pub(super) fn hint(room: usize, caret: bool) -> String {
    let text: String = HINT.chars().take(room).collect();
    if caret && !text.is_empty() {
        format!("\x1b[7m{}\x1b[0m{}", &text[..1], tint(GRAY, &text[1..]))
    } else {
        tint(GRAY, &text)
    }
}

#[cfg(test)]
mod tests;
