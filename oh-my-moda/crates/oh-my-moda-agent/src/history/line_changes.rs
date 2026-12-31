//! `{"type":"line_changes","added":N,"removed":M}` 行，寫在會話紀錄檔中（不送模型）。
//! 這種行不是對話內容，不會送給模型；接回會話時累計值會設回紀錄器。

use super::HistoryRecorder;
use serde_json::{json, Value};

const LINE_TYPE: &str = "line_changes";

impl HistoryRecorder {
    /// 記錄一次 Edit/Write 的增刪行數：寫入會話紀錄檔並累加到本會話的累計值。
    pub(crate) fn record_line_changes(&self, added: u64, removed: u64) {
        self.append_line(&super::timestamp::stamp(&json!({"type": LINE_TYPE, "added": added, "removed": removed}).to_string()));
        if let Ok(mut lines) = self.lines.lock() {
            *lines = (lines.0.saturating_add(added), lines.1.saturating_add(removed));
        }
    }

    /// 本會話內 Edit/Write 累計的增刪行數（接回會話時會設回先前的累計）。
    pub fn line_changes(&self) -> (u64, u64) {
        self.lines.lock().map(|g| *g).unwrap_or_default()
    }

    /// 接回會話時把累計設為先前的值（不寫檔）。
    pub fn restore_line_changes(&self, lines: (u64, u64)) {
        if let Ok(mut guard) = self.lines.lock() {
            *guard = lines;
        }
    }
}

/// 不是這種行，或 `added`/`removed` 無法解析時回傳 `None`。
pub(super) fn parse(line: &Value) -> Option<(u64, u64)> {
    if line["type"] != LINE_TYPE {
        return None;
    }
    let added = line["added"].as_u64()?;
    let removed = line["removed"].as_u64()?;
    Some((added, removed))
}

#[cfg(test)]
mod tests;
