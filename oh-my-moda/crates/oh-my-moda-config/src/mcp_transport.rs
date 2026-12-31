//! MCP 伺服器的傳輸類型（D-207）。
//!
//! 啟動、政策比對、核准畫面、健康檢查、顯示與匯入都用 [`McpTransport::resolve`] 的結果，
//! 不得各自以 `command`、`url` 是否存在判斷：判斷不一致時，政策擋的與實際啟動的會不同。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpTransport {
    Stdio,
    Http,
    Sse,
    /// WebSocket（ws://／wss://）。設定層接受 `type: ws`／`websocket`，但連線尚未實作（D-087 stub）：
    /// 健檢與啟動皆回傳「WebSocket MCP transport not yet supported」。
    Ws,
    /// 不認得的 `type`（原文）：不啟動也不連線。
    Unsupported(String),
}

impl McpTransport {
    /// 有 `type` 依 `type`（不分大小寫）；沒有或為空字串時，有 `command` 為 stdio，否則為遠端。
    pub fn resolve(kind: &str, has_command: bool) -> Self {
        match kind.to_ascii_lowercase().as_str() {
            "" if has_command => Self::Stdio,
            "" | "http" | "streamable-http" => Self::Http,
            "stdio" => Self::Stdio,
            "sse" => Self::Sse,
            "ws" | "wss" | "websocket" => Self::Ws,
            _ => Self::Unsupported(kind.to_string()),
        }
    }

    /// 寫進設定檔 `type` 欄位的值。
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stdio => "stdio",
            Self::Http => "http",
            Self::Sse => "sse",
            Self::Ws => "ws",
            Self::Unsupported(kind) => kind,
        }
    }

    /// 是否連線到 `url`。
    pub fn is_remote(&self) -> bool {
        matches!(self, Self::Http | Self::Sse | Self::Ws)
    }
}

/// 供顯示：控制字元以跳脫形式輸出。
impl fmt::Display for McpTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.as_str().escape_debug().to_string())
    }
}

#[cfg(test)]
mod tests;
