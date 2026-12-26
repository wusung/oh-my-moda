use oh_my_moda_config::env::subprocess::remove_inherited_credentials;
use oh_my_moda_config::mcp_expand::ExpandedServer;
use oh_my_moda_config::mcp_transport::McpTransport;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT};
use serde_json::Value;
use std::time::Duration;
use tokio::process::Command;

/// `list`/`get` 健康檢查的逾時上限（NFR-066-03 建議 5 秒）。
const HEALTH_TIMEOUT_SECS: u64 = 5;
/// 健檢回應本體的讀取上限，避免惡意或異常伺服器傳回超大本體。
const MAX_BODY_BYTES: usize = 64 * 1024;
/// JSON-RPC 協定版本。
const JSONRPC_VERSION: &str = "2.0";

/// 健康檢查結果。
#[derive(Debug, Clone)]
pub(crate) enum HealthStatus {
    /// 伺服器可達。
    Ok,
    /// 遠端 HTTP MCP 伺服器在 JSON-RPC 交握階段回傳 JSON-RPC 錯誤（拒絕連線）。
    /// `code` 與 `message` 均來自伺服器回應的 `error` 欄位，不得靜默丟棄。
    JsonRpcError { code: i64, message: String },
    /// 不可達，`String` 為原因（逾時、連線錯誤、HTTP 狀態碼…）。
    Unreachable(String),
}

/// 對單一 MCP 伺服器執行健康檢查。
/// - http/sse：以 JSON-RPC `initialize` 呼叫伺服器 URL，5 秒逾時。
///   回應本體為 JSON-RPC 錯誤時回傳 `JsonRpcError`（含 code 與 message）；
///   否則依 HTTP 狀態碼判斷可達與否。
/// - stdio：啟動命令，5 秒內結束且退出碼為 0 視為可達。
/// 未核准的伺服器不應由本函式檢查（NFR-066-02 fail-closed，由呼叫者跳過）。
///
/// 每次檢查都有上限，逾時回傳 `Unreachable` 而不阻塞整個命令。
/// 結果的文字不含展開後的值（REQ-299 FR-299-08）。
pub(crate) async fn check(server: &ExpandedServer) -> HealthStatus {
    match server.transport() {
        McpTransport::Http | McpTransport::Sse => check_http(server).await,
        McpTransport::Stdio => check_stdio(server).await,
        kind @ McpTransport::Unsupported(_) => HealthStatus::Unreachable(format!("不支援的傳輸方式 '{kind}'")),
    }
}

/// 設定的標頭，優先於預設的 `Accept`；無效時回傳原因，不含標頭的值。
fn request_headers(server: &ExpandedServer) -> Result<HeaderMap, String> {
    let mut headers = HeaderMap::from_iter([(ACCEPT, HeaderValue::from_static("application/json"))]);
    for (name, value) in server.headers() {
        let invalid = |what: &str| format!("標頭 '{}' 的{what}無效", name.escape_debug());
        let key = HeaderName::from_bytes(name.as_bytes()).map_err(|_| invalid("名稱"))?;
        headers.insert(key, HeaderValue::from_bytes(value.as_bytes()).map_err(|_| invalid("值"))?);
    }
    Ok(headers)
}

/// 重新導向不得把代入的值送到另一台主機：有設定標頭時只跟隨同一來源，且一律不送 `Referer`（含完整網址）。
fn http_client(server: &ExpandedServer) -> reqwest::ClientBuilder {
    let builder = if server.headers().is_empty() {
        oh_my_moda_model::tls::client_builder()
    } else {
        oh_my_moda_model::tls::model_client_builder()
    };
    builder.referer(false)
}

async fn check_http(server: &ExpandedServer) -> HealthStatus {
    let url = match server.url() {
        Some(u) if !u.is_empty() => u,
        _ => return HealthStatus::Unreachable("缺少伺服器 URL".to_string()),
    };
    let headers = match request_headers(server) {
        Ok(headers) => headers,
        Err(reason) => return HealthStatus::Unreachable(reason),
    };
    let client = match http_client(server)
        .timeout(Duration::from_secs(HEALTH_TIMEOUT_SECS))
        .build()
    {
        Ok(c) => c,
        Err(e) => return HealthStatus::Unreachable(format!("建立 HTTP client 失敗：{e}")),
    };
    let payload = serde_json::json!({
        "jsonrpc": JSONRPC_VERSION,
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-12",
            "capabilities": {},
            "clientInfo": { "name": "ommd", "version": env!("CARGO_PKG_VERSION") },
        },
    });
    let send = client
        .post(url)
        .headers(headers)
        .json(&payload)
        .send();
    match tokio::time::timeout(Duration::from_secs(HEALTH_TIMEOUT_SECS), send).await {
        Err(_) => HealthStatus::Unreachable(format!("逾時（{HEALTH_TIMEOUT_SECS} 秒）")),
        Ok(Err(e)) => HealthStatus::Unreachable(format!("連線錯誤：{}", oh_my_moda_model::tls::describe_error(&e.without_url()))),
        Ok(Ok(resp)) => {
            let status = resp.status();
            let body = match resp.bytes().await {
                Ok(b) => b,
                Err(e) => return HealthStatus::Unreachable(format!("讀取回應失敗：{}", e.without_url())),
            };
            let text = String::from_utf8_lossy(&body[..body.len().min(MAX_BODY_BYTES)]);
            // SSE 傳輸以 `data: <json>` 逐行傳回，逐行嘗試解析 JSON-RPC 錯誤。
            for line in text.lines() {
                let line = line.trim().strip_prefix("data: ").unwrap_or(line).trim();
                if line.is_empty() {
                    continue;
                }
                let value: Value = match serde_json::from_str(line) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                if let Some(err) = json_rpc_error(&value) {
                    return HealthStatus::JsonRpcError {
                        code: err.code,
                        message: server.redactor().redact(&err.message),
                    };
                }
            }
            if status.is_success() {
                HealthStatus::Ok
            } else {
                HealthStatus::Unreachable(format!("HTTP {status}"))
            }
        }
    }
}

/// 從 JSON-RPC 回應本體擷取 `error` 欄位；非 JSON-RPC 錯誤本體則回傳 `None`。
fn json_rpc_error(value: &Value) -> Option<JsonRpcErrorBody> {
    if value.get("jsonrpc") != Some(&Value::String(JSONRPC_VERSION.to_string())) {
        return None;
    }
    let error = value.get("error")?;
    let code = error.get("code")?.as_i64()?;
    let message = error.get("message")?.as_str()?.to_string();
    Some(JsonRpcErrorBody { code, message })
}

/// JSON-RPC `error` 欄位解析結果。
struct JsonRpcErrorBody {
    code: i64,
    message: String,
}

async fn check_stdio(server: &ExpandedServer) -> HealthStatus {
    let Some(cmd) = server.command() else {
        return HealthStatus::Unreachable("stdio 伺服器缺少 command".to_string());
    };
    let mut command = Command::new(cmd);
    // D-116：與實際連線（oh-my-moda-mcp `StdioConnection::spawn`）相同，先移除繼承的金鑰再套用展開後的 `env`。
    remove_inherited_credentials(command.as_std_mut());
    command
        .args(server.args())
        .envs(server.env())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => return HealthStatus::Unreachable(format!("啟動失敗：{e}")),
    };
    match tokio::time::timeout(Duration::from_secs(HEALTH_TIMEOUT_SECS), child.wait()).await {
        Ok(Ok(status)) if status.success() => HealthStatus::Ok,
        Ok(Ok(status)) => HealthStatus::Unreachable(format!("命令結束狀態 {status}")),
        Ok(Err(e)) => HealthStatus::Unreachable(format!("等待失敗：{e}")),
        Err(_) => {
            let _ = child.start_kill();
            HealthStatus::Unreachable(format!("逾時（{HEALTH_TIMEOUT_SECS} 秒）"))
        }
    }
}

#[cfg(test)]
mod tests;
