//! 協定版本與 session 狀態（REQ-319 FR-319-01、FR-319-05）。

/// 協定版本，HTTP 傳輸在 `initialize` 送出的值。
pub(crate) const PROTOCOL_VERSION: &str = "2025-11-25";
/// 接受的伺服器回覆版本；其他版本連線失敗。
const ACCEPTED: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// 檢查伺服器回覆的版本；可接受時原樣回傳。
pub(crate) fn negotiated(version: &str) -> Result<String, String> {
    if ACCEPTED.contains(&version) {
        Ok(version.to_string())
    } else {
        Err(format!("Server's protocol version is not supported: {version}"))
    }
}

/// 目前的 session。`id` 不得出現在任何輸出或 log。
#[derive(Default, Clone)]
pub(crate) struct Session {
    /// `Mcp-Session-Id`（伺服器給的值）。新版連線永遠為 None。
    pub(crate) id: Option<String>,
    /// 協商後的協定版本，送進 `MCP-Protocol-Version`；`initialize` 前為 None。
    pub(crate) version: Option<String>,
    /// 每次成功重新初始化加一。多個請求同時收到 404 時，用它判斷是否已有人完成重新初始化。
    pub(crate) generation: u64,
    /// 伺服器協商為 MCP 2026-07-28：無 session、無 GET 接續、請求帶 _meta 三欄。
    pub(crate) modern: bool,
    /// 伺服器在 `capabilities.tools.listChanged` 宣告支援工具清單變動通知（新版）。
    pub(crate) list_changed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_listed_versions() {
        assert_eq!(negotiated("2025-03-26").unwrap(), "2025-03-26");
        assert!(negotiated("1999-01-01").unwrap_err().contains("1999-01-01"));
    }
}
