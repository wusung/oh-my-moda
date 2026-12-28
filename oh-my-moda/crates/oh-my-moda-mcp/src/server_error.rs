//! 伺服器回報的有型別錯誤（REQ-319 FR-319-13、FR-319-17）。
//! 呼叫端以 `anyhow::Error::downcast_ref::<McpServerError>()` 判斷類型，不比對字串；顯示文字與原訊息相同。

use std::fmt;

/// 連線或請求時，伺服器明確回報的錯誤。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpServerError {
    /// HTTP 401，或沒有設定 `Authorization` 時的 403。`configured_auth` 為設定中是否有 `Authorization`。
    Unauthorized { server: String, status: u16, configured_auth: bool },
    /// JSON-RPC `error` 回應。`code` 缺少時為 None；`message` 已遮蔽、移除控制字元並截斷（與顯示的內容相同）。
    RpcError { server: String, method: String, code: Option<i64>, message: String },
}

impl fmt::Display for McpServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unauthorized { server, status, configured_auth: true } => write!(
                f,
                "MCP server '{server}' rejected the Authorization header in its config (HTTP {status}); check the 'headers' setting"
            ),
            Self::Unauthorized { server, status, configured_auth: false } => write!(
                f,
                "MCP server '{server}' needs you to sign in (HTTP {status}): set an Authorization header in 'headers' for this server"
            ),
            Self::RpcError { server, method, code, message } => {
                let code = code.map_or_else(|| "?".to_string(), |c| c.to_string());
                write!(f, "MCP server '{server}' returned an error for '{method}' (code {code}): server message: {message}")
            }
        }
    }
}

impl std::error::Error for McpServerError {}
