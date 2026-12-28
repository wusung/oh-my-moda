//! 摘要回覆的解析（純函式；REQ-310 裁決 4）。
//!
//! 順序：先去掉回覆開頭的 `<analysis>…</analysis>`（只限開頭，中間的字樣不動），
//! 再從剩下的文字取 `<summary>` 內容。

const ANALYSIS_OPEN: &str = "<analysis>";
const ANALYSIS_CLOSE: &str = "</analysis>";
const SUMMARY_OPEN: &str = "<summary>";
const SUMMARY_CLOSE: &str = "</summary>";

/// 去掉回覆開頭的 analysis 區段。開頭沒有 `<analysis>`，或沒有閉合（後面可能仍有 summary）時原樣保留。
pub fn strip_analysis(text: &str) -> String {
    let trimmed = text.trim_start();
    match trimmed.strip_prefix(ANALYSIS_OPEN).and_then(|rest| rest.find(ANALYSIS_CLOSE).map(|i| &rest[i + ANALYSIS_CLOSE.len()..])) {
        Some(after) => after.to_string(),
        None => text.to_string(),
    }
}

/// 第一個 `<summary>` 到最後一個 `</summary>` 之間的內容；沒有配對 → `None`。
pub fn extract_summary(body: &str) -> Option<String> {
    let start = body.find(SUMMARY_OPEN)? + SUMMARY_OPEN.len();
    let end = body.rfind(SUMMARY_CLOSE)?;
    if end < start {
        return None;
    }
    Some(body[start..end].trim().to_string())
}

/// `<summary>` 沒有閉合（輸出被截斷）時，取 `<summary>` 之後的文字；否則 `None`。
pub fn unclosed_summary_tail(body: &str) -> Option<String> {
    let start = body.find(SUMMARY_OPEN)? + SUMMARY_OPEN.len();
    if body[start..].contains(SUMMARY_CLOSE) {
        return None;
    }
    Some(body[start..].trim().to_string())
}

/// 回覆以未閉合的 `<analysis>` 開頭時為 `true`。呼叫端在沒有摘要可取時一律視為失敗（保住原歷史）。
pub fn is_unclosed_analysis(text: &str) -> bool {
    let trimmed = text.trim_start();
    trimmed.starts_with(ANALYSIS_OPEN) && !trimmed.contains(ANALYSIS_CLOSE)
}
