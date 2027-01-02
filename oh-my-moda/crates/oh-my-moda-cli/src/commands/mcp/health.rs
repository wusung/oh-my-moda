use super::config::McpServerConfig;
use super::session_load::to_entry;
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_expand::server_vars;
use oh_my_moda_config::mcp_source::McpSource;
use oh_my_moda_config::mcp_transport::McpTransport;
use oh_my_moda_mcp::{McpClient, McpServerError, McpTimeouts};
use std::time::Duration;

/// `list`/`get` 健康檢查的逾時上限（NFR-066-03 建議 5 秒）。
const HEALTH_TIMEOUT_SECS: u64 = 5;

/// 健康檢查結果。
#[derive(Debug, Clone)]
pub(crate) enum HealthStatus {
    /// 伺服器可達。
    Ok,
    /// 伺服器回傳 JSON-RPC 錯誤（拒絕連線）。`code` 與 `message` 均來自伺服器回應的 `error` 欄位，不得靜默丟棄。
    JsonRpcError { code: i64, message: String },
    /// 不可達，`String` 為原因（逾時、連線錯誤、HTTP 狀態碼…）。
    Unreachable(String),
    /// HTTP 401／403 且本體是 JSON-RPC `error`（D-315）。`reason` 為狀態說明（需要登入／設定的標頭被拒），
    /// `code` 與 `message` 來自伺服器回應，`message` 不得靜默丟棄。
    Denied { reason: String, code: i64, message: String },
}

/// 對單一已核准的 MCP 伺服器執行健康檢查（REQ-319 FR-319-13）。`origin` 是設定檔位置，只用於警告。
/// 與 `ommd -p` 使用同一個連線程式（[`McpClient::connect`]）：完成 `initialize` 與 `notifications/initialized` 才算可達。
/// 未核准的伺服器不得呼叫本函式（NFR-066-02 fail-closed，由呼叫者跳過）。
/// 整體以 5 秒為上限；成功後關閉連線，stdio 子行程不殘留。結果的文字不含展開後的值（REQ-299 FR-299-08）。
pub(crate) async fn check(name: &str, cfg: &McpServerConfig, origin: &str, source: McpSource) -> HealthStatus {
    let Some(entry) = to_entry(cfg) else {
        return HealthStatus::Unreachable("缺少 command 或 url".to_string());
    };
    // 載入設定才會登記供應商的金鑰變數（FR-323-18），須在展開變數與啟動伺服器之前。
    let _ = oh_my_moda_config::settings::Settings::load();
    let server = McpServer::new(name, entry, &server_vars(), origin, source);
    check_server(name, &server).await
}

/// 對單一 `McpServer` 執行健康檢查，供 `list`/`get` 的外掛伺服器複用（REQ-333 FR-333-11）。
pub(crate) async fn check_server(name: &str, server: &McpServer) -> HealthStatus {
    match server.expanded().transport() {
        McpTransport::Sse => return HealthStatus::Unreachable("SSE MCP transport not yet supported".to_string()),
        McpTransport::Ws | McpTransport::Http | McpTransport::Stdio => {}
        kind @ McpTransport::Unsupported(_) => {
            return HealthStatus::Unreachable(format!("不支援的傳輸方式 '{kind}'"));
        }
    }
    let limit = Duration::from_secs(HEALTH_TIMEOUT_SECS);
    let timeouts = McpTimeouts { startup: limit, idle: None, ..McpTimeouts::default() };
    match tokio::time::timeout(limit, McpClient::connect(name, server, timeouts, None)).await {
        Err(_) => HealthStatus::Unreachable(format!("逾時（{HEALTH_TIMEOUT_SECS} 秒）")),
        Ok(Err(err)) => classify(&err),
        Ok(Ok(client)) => {
            client.shutdown().await;
            HealthStatus::Ok
        }
    }
}

/// 依有型別的錯誤分類（不比對字串）。401，或沒有設定 `Authorization` 時的 403 → 需要登入；
/// 設定了 `Authorization` → 說明設定的標頭被拒。不建議執行 `mcp login`（批次 3 才會使用已存的 token）。
fn classify(err: &anyhow::Error) -> HealthStatus {
    match err.downcast_ref::<McpServerError>() {
        Some(McpServerError::Unauthorized { status, configured_auth, code, message, .. }) => {
            let reason = if *configured_auth {
                format!("設定的 Authorization 標頭被拒（HTTP {status}）：請檢查 headers 設定")
            } else {
                format!("需要登入（HTTP {status}）：可在 headers 設定 Authorization")
            };
            denied(reason, *code, message.as_deref())
        }
        Some(McpServerError::RpcError { code: Some(code), message, .. })
        | Some(McpServerError::HttpStatus { code: Some(code), message: Some(message), .. }) => {
            HealthStatus::JsonRpcError { code: *code, message: message.clone() }
        }
        _ => HealthStatus::Unreachable(format!("{err:#}")),
    }
}

/// 401／403 的結果：本體是 JSON-RPC `error` 時保留 code 與 message（D-315）；否則維持只有狀態文字的不可達（AC-122-03）。
fn denied(reason: String, code: Option<i64>, message: Option<&str>) -> HealthStatus {
    match (code, message) {
        (Some(code), Some(message)) => HealthStatus::Denied { reason, code, message: message.to_string() },
        _ => HealthStatus::Unreachable(reason),
    }
}

#[cfg(test)]
mod tests;
