//! 逐行模式的貼上草稿（REQ-201 FR-201-01、AC-201-01）：bracketed paste 結束後，若結束標記之後
//! 還沒有換行（Enter），貼上內容保留為草稿，不送出；下一次讀到的一行（含 Enter）會與草稿合併後提交。
//!
//! 狀態只在本模組持有，主迴圈（`interactive_loop`）不需要知道草稿的存在。

use std::sync::Mutex;

static DRAFT: Mutex<Option<String>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<String>> {
    DRAFT.lock().unwrap_or_else(|e| e.into_inner())
}

/// 保留草稿（已含折疊後的佔位符與前後文字）。已有草稿時接在後面。
pub(super) fn hold(text: String) {
    let mut draft = lock();
    match draft.as_mut() {
        Some(existing) => existing.push_str(&text),
        None => *draft = Some(text),
    }
}

/// 有草稿時取出，與新讀到的一行合併；沒有草稿回傳 `None`。
pub(super) fn resume(line: &str) -> Option<String> {
    lock().take().map(|draft| draft + line)
}

#[cfg(test)]
mod tests;
