//! 設定 `headers` 的檢查與組合（REQ-319 FR-319-06）。
//! 錯誤訊息只含標頭名稱，不含值（值可能是金鑰）。

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::collections::BTreeMap;

/// ommd 自己決定、設定不得覆寫的標頭（小寫）。設定中的同名項目忽略。
const RESERVED: [&str; 10] = [
    "accept",
    "content-type",
    "mcp-session-id",
    "mcp-protocol-version",
    "mcp-method",
    "mcp-name",
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
];

/// 組成要附在每個請求上的標頭。名稱或值無效時回 `Err`（只含名稱）。
pub(crate) fn build(headers: &BTreeMap<String, String>) -> Result<HeaderMap, String> {
    let mut map = HeaderMap::new();
    for (name, value) in headers {
        let lower = name.to_ascii_lowercase();
        if RESERVED.contains(&lower.as_str()) || lower.starts_with("mcp-param-") {
            continue;
        }
        let header = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| format!("invalid header name '{}' in 'headers'", name.escape_debug()))?;
        let value = HeaderValue::from_str(value)
            .map_err(|_| format!("header '{}' has an invalid value in 'headers'; no request was sent", name.escape_debug()))?;
        map.append(header, value);
    }
    Ok(map)
}

/// `Content-Type` 的媒體類型：不分大小寫，忽略參數（例如 `; charset=utf-8`）。
pub(crate) fn media_type(content_type: &str) -> String {
    content_type.split(';').next().unwrap_or_default().trim().to_ascii_lowercase()
}

#[cfg(test)]
mod tests;
