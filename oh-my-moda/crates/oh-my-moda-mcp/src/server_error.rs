//! 伺服器回報的有型別錯誤（REQ-319 FR-319-13、FR-319-17）。
//! 呼叫端以 `anyhow::Error::downcast_ref::<McpServerError>()` 判斷類型，不比對字串；顯示文字與原訊息相同。

use std::fmt;

/// 連線或請求時，伺服器明確回報的錯誤。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpServerError {
    /// HTTP 401，或沒有設定 `Authorization` 時的 403。`configured_auth` 為設定中是否有 `Authorization`。
    /// 本體是 JSON-RPC `error` 時 `code` 與 `message` 有值（同樣已遮蔽、截斷）；否則為 None。
    Unauthorized { server: String, status: u16, configured_auth: bool, code: Option<i64>, message: Option<String> },
    /// JSON-RPC `error` 回應。`code` 缺少時為 None；`message` 已遮蔽、移除控制字元並截斷（與顯示的內容相同）。
    RpcError { server: String, method: String, code: Option<i64>, message: String },
    /// HTTP 非 2xx（不含 401、403）。本體是 JSON-RPC `error` 時 `code` 與 `message` 有值（同樣已遮蔽、截斷）；
    /// `text` 是顯示用的完整訊息，與會話中原本的文字相同。
    HttpStatus { status: u16, code: Option<i64>, message: Option<String>, text: String },
}

impl fmt::Display for McpServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unauthorized { server, status, configured_auth: true, .. } => write!(
                f,
                "MCP server '{server}' rejected the Authorization header in its config (HTTP {status}); check the 'headers' setting"
            ),
            Self::Unauthorized { server, status, configured_auth: false, .. } => write!(
                f,
                "MCP server '{server}' needs you to sign in (HTTP {status}): set an Authorization header in 'headers' for this server"
            ),
            Self::HttpStatus { text, .. } => f.write_str(text),
            Self::RpcError { server, method, code, message } => {
                let code = code.map_or_else(|| "?".to_string(), |c| c.to_string());
                write!(f, "MCP server '{server}' returned an error for '{method}' (code {code}): server message: {message}")
            }
        }
    }
}

impl std::error::Error for McpServerError {}

/// 帶 session 的 `tools/call` 沒有執行，且 session 已換新。呼叫端重新列出工具、確認仍可送出後才重送（REQ-402）。
#[derive(Debug)]
pub(crate) struct SessionRenewed;

impl std::fmt::Display for SessionRenewed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MCP session was renewed; the call was not sent")
    }
}

impl std::error::Error for SessionRenewed {}
