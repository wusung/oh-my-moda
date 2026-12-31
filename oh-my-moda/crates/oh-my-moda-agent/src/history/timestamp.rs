//! 會話紀錄每行的時間戳（D-334），格式與 Claude Code 相同：UTC、毫秒、`Z` 結尾。
//!
//! 只加在檔案的行，不進 `HistoryEntry`，所以送給模型的內容不變。

/// 在一行 JSON 物件的最後加上 `timestamp`，既有欄位的順序不變。
pub(super) fn stamp(line: &str) -> String {
    let now = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    match line.strip_suffix('}') {
        Some(body) => format!(r#"{body},"timestamp":"{now}"}}"#),
        None => line.to_string(),
    }
}

#[cfg(test)]
mod tests;
