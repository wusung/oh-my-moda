//! 傳輸層：stdio、HTTP 與 WebSocket 各一個分支（REQ-319 NFR-319-03）。
//! `McpClient` 只透過這裡的方法與連線溝通，其他方法不分傳輸類型。
//! stdio 的新舊版判斷由 `era` 模組內的行程層級表處理，此處只負責分派。

use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::http::HttpConnection;
use crate::modern::check_result_type;
use crate::timeouts::McpTimeouts;
use crate::ws::WsConnection;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_transport::McpTransport;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

pub(crate) enum Transport {
    Stdio(Arc<StdioConnection>),
    Http(Arc<HttpConnection>),
    Ws(WsConnection),
}

/// 伺服器層級的錯誤（來自 `request_reply`），訂閱使用。
pub(crate) struct ReplyError {
    pub(crate) code: Option<i64>,
    pub(crate) message: String,
    pub(crate) unauthorized: bool,
}

impl Transport {
    /// 依傳輸類型連線並完成握手，回傳連線與 `initialize` 結果形狀的 `Value`。
    pub(crate) async fn connect(
        name: &str,
        server: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<(Self, Value)> {
        match server.expanded().transport() {
            McpTransport::Stdio => {
                let (conn, init) = crate::era::detect_stdio(name, server, sink, timeouts).await?;
                Ok((Self::Stdio(Arc::new(conn)), init))
            }
            McpTransport::Http => {
                let (conn, init) = HttpConnection::connect(name, server, timeouts, sink).await?;
                Ok((Self::Http(Arc::new(conn)), init))
            }
            McpTransport::Ws => {
                let (conn, init) = WsConnection::connect(name, server, timeouts, sink).await?;
                Ok((Self::Ws(conn), init))
            }
            McpTransport::Sse => bail!("MCP server '{name}' has type 'sse': SSE MCP transport not yet supported"),
            kind @ McpTransport::Unsupported(_) => {
                bail!("MCP server '{name}' has unsupported type '{kind}' (expected stdio, http, sse or ws); it was not started")
            }
        }
    }

    pub(crate) async fn request(&self, method: &str, params: Value, timeout: Duration, timeout_var: &str) -> Result<Value> {
        match self {
            Self::Stdio(conn) => conn.request(method, params, timeout, timeout_var).await,
            Self::Http(conn) => conn.request(method, params, timeout, timeout_var).await,
            Self::Ws(conn) => conn.request(method, params, timeout, timeout_var).await,
        }
    }

    /// `tools/call`；`renewed` 只有 HTTP 使用（見 `HttpConnection::tool_call`）。
    pub(crate) async fn tool_call(&self, params: Value, timeout: Duration, timeout_var: &str, renewed: bool) -> Result<Value> {
        match self {
            Self::Http(conn) => conn.tool_call(params, timeout, timeout_var, renewed).await,
            Self::Stdio(_) | Self::Ws(_) => self.request("tools/call", params, timeout, timeout_var).await,
        }
    }

    pub(crate) async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        match self {
            Self::Stdio(conn) => conn.notify(method, params).await,
            Self::Http(conn) => conn.notify(method, params).await,
            Self::Ws(conn) => conn.notify(method, params).await,
        }
    }

    pub(crate) async fn shutdown(&self) {
        match self {
            Self::Stdio(conn) => conn.shutdown().await,
            Self::Http(conn) => conn.shutdown().await,
            Self::Ws(conn) => conn.shutdown().await,
        }
    }

    pub(crate) fn is_closed(&self) -> bool {
        match self {
            Self::Stdio(conn) => conn.is_closed(),
            Self::Http(conn) => conn.is_closed(),
            Self::Ws(conn) => conn.is_closed(),
        }
    }

    pub(crate) fn take_tools_changed(&self) -> bool {
        match self {
            Self::Stdio(conn) => conn.take_tools_changed(),
            Self::Http(conn) => conn.take_tools_changed(),
            Self::Ws(conn) => conn.take_tools_changed(),
        }
    }

    pub(crate) fn take_prompts_changed(&self) -> bool {
        match self {
            Self::Stdio(conn) => conn.take_prompts_changed(),
            Self::Http(conn) => conn.take_prompts_changed(),
            Self::Ws(conn) => conn.take_prompts_changed(),
        }
    }

    pub(crate) fn redact_value(&self, value: &mut Value) {
        match self {
            Self::Stdio(conn) => conn.redact_value(value),
            Self::Http(conn) => conn.redact_value(value),
            Self::Ws(conn) => conn.redact_value(value),
        }
    }

    pub(crate) fn is_modern(&self) -> bool {
        match self {
            Self::Stdio(conn) => conn.is_modern(),
            Self::Http(conn) => conn.is_modern(),
            // MCP 2026-07-28 沒有定義 WebSocket 傳輸。
            Self::Ws(_) => false,
        }
    }

    /// JSON-RPC 錯誤文字，供訂閱等呼叫端用。
    pub(crate) fn rpc_error(&self, method: &str, err: &Value) -> anyhow::Error {
        match self {
            Self::Stdio(conn) => conn.rpc_error(method, err),
            Self::Http(conn) => conn.rpc_error(method, err),
            Self::Ws(conn) => conn.rpc_error(method, err),
        }
    }

    /// 送出請求並回傳伺服器層級的結果：`Ok(Ok(value))` 為伺服器回的 `result`，
    /// `Ok(Err(ReplyError))` 為伺服器錯誤，`Err(...)` 為傳輸層失敗。
    pub(crate) async fn request_reply(
        &self,
        method: &str,
        params: Value,
        timeout: std::time::Duration,
        timeout_var: &str,
    ) -> Result<Result<Value, ReplyError>> {
        match self {
            Self::Stdio(conn) => match conn.request_raw(method, params, timeout, timeout_var).await? {
                Ok(result) => {
                    if conn.is_modern() {
                        check_result_type(conn.server(), method, &result, |t| conn.redact_text(t))?;
                    }
                    Ok(Ok(result))
                }
                Err(error) => {
                    let code = error.get("code").and_then(Value::as_i64);
                    let message = conn.rpc_error(method, &error).to_string();
                    Ok(Err(ReplyError { code, message, unauthorized: false }))
                }
            },
            Self::Http(conn) => split_server_error(conn.request(method, params, timeout, timeout_var).await),
            Self::Ws(conn) => split_server_error(conn.request(method, params, timeout, timeout_var).await),
        }
    }
}

/// 把有錯誤碼的伺服器錯誤分到內層；其他錯誤（連線、逾時、沒有錯誤碼的 HTTP 狀態）留在外層。
fn split_server_error(result: Result<Value>) -> Result<Result<Value, ReplyError>> {
    use crate::server_error::McpServerError::{HttpStatus, RpcError, Unauthorized};
    let err = match result {
        Ok(value) => return Ok(Ok(value)),
        Err(err) => err,
    };
    let (code, unauthorized) = match err.downcast_ref() {
        Some(RpcError { code, .. }) => (*code, false),
        Some(HttpStatus { code: Some(code), .. }) => (Some(*code), false),
        Some(Unauthorized { code, .. }) => (*code, true),
        _ => return Err(err),
    };
    Ok(Err(ReplyError { code, message: err.to_string(), unauthorized }))
}
