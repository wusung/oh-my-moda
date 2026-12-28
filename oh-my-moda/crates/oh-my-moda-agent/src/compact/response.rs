//! 摘要回覆的解析（純函式；REQ-310 裁決 4）。

const ANALYSIS_OPEN: &str = "<analysis>";
const ANALYSIS_CLOSE: &str = "</analysis>";
const SUMMARY_OPEN: &str = "<summary>";
const SUMMARY_CLOSE: &str = "</summary>";

/// 第一個 `<summary>` 到最後一個 `</summary>` 之間的內容；沒有配對 → `None`。
pub fn extract_summary(text: &str) -> Option<String> {
    let start = text.find(SUMMARY_OPEN)? + SUMMARY_OPEN.len();
    let end = text.rfind(SUMMARY_CLOSE)?;
    if end < start {
        return None;
    }
    Some(text[start..end].trim().to_string())
}

/// 移除所有 `<analysis>…</analysis>` 區段（未閉合的區段移除到結尾）。
pub fn strip_analysis(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(ANALYSIS_OPEN) {
        out.push_str(&rest[..open]);
        let after = &rest[open + ANALYSIS_OPEN.len()..];
        match after.find(ANALYSIS_CLOSE) {
            Some(close) => rest = &after[close + ANALYSIS_CLOSE.len()..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}
