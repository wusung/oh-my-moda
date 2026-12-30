//! MCP 伺服器時代偵測（stdio，REQ-261 FR-261-09，D-307 第 1 批）。
//!
//! MCP 2026-07-28 移除 `initialize`／`notifications/initialized`，改以
//! `server/discover` 協商版本，每個請求在 `params._meta` 帶三個欄位。
//! 本模組負責「偵測伺服器是舊版（2025-06-18）還是新版（2026-07-28）」，
//! 並把判斷結果保留在記憶體中，避免重複探測。
//!
//! 第 1 批僅處理 stdio；HTTP 不動。新版 server 在第 1 批遇到時先沿用
//! `initialize`，不得報錯（新版握手由 `modern.rs` 第 2 批實作）。

use crate::client::{CLIENT_NAME, PROTOCOL_VERSION};
use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::timeouts::McpTimeouts;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::McpServer;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// MCP 2026-07-28 協定版本（ommd 支援的最新版本）。
pub const NEW_PROTOCOL_VERSION: &str = "2026-07-28";
/// 舊版 MCP 協定版本（ommd 現行預設）。
const LEGACY_PROTOCOL_VERSION: &str = "2025-06-18";

/// ommd 可握手的協定版本集合（第 1 批以 2025-06-18 握手；2026-07-28 由
/// `modern.rs` 第 2 批實作，此處先列為已知版本，免誤判為不支援）。
const SUPPORTED_VERSIONS: &[&str] = &["2026-07-28", "2025-06-18"];

/// `server/discover` 的錯誤碼（JSON-RPC 2.0）。
const ERR_METHOD_NOT_FOUND: i64 = -32601;
const ERR_INVALID_PARAMS: i64 = -32602;
const ERR_UNSUPPORTED_VERSION: i64 = -32022;

/// `server/discover` 探測的上限：5 秒與 `startup` 一半取小者（AC-4）。
const PROBE_CAP_MS: u64 = 5_000;

/// 伺服器時代。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerEra {
    /// 舊版 MCP：`initialize` → `notifications/initialized`，不帶 `_meta` 三欄。
    Legacy,
    /// 新版 MCP 2026-07-28：`server/discover` → 每個請求帶 `_meta` 三欄。
    Modern,
}

/// 時代快取（記憶體，不寫檔）。key = server 名稱（一個 pool 內同名只有一組設定）。
pub struct EraCache {
    entries: Mutex<HashMap<String, ServerEra>>,
}

impl EraCache {
    pub fn new() -> Self {
        Self { entries: Mutex::new(HashMap::new()) }
    }

    pub fn get(&self, name: &str) -> Option<ServerEra> {
        self.entries.lock().unwrap().get(name).copied()
    }

    pub fn set(&self, name: &str, era: ServerEra) {
        self.entries.lock().unwrap().insert(name.to_string(), era);
    }

    pub fn clear(&self, name: &str) {
        self.entries.lock().unwrap().remove(name);
    }
}

/// 判斷 stdio 伺服器時代並完成握手，回傳（連線、initialize 結果形狀的 `Value`）。
///
/// 第 1 批邏輯（AC-3～AC-7）：
/// - 已知為舊版 → 直接送 `initialize`（不探測，AC-7）。
/// - 否則送 `server/discover`（不帶新版 `_meta` 三欄）：
///   - 成功且 `supportedVersions` 含 `2026-07-28` → 視為新版，第 1 批先沿用 `initialize`，不報錯。
///   - 成功且只支援舊版 → `initialize`。
///   - 成功且無 ommd 支援的版本 → 報錯，不送 `initialize`（AC-6b）。
///   - 錯誤 -32601/-32602 → `initialize`（AC-3）。
///   - 錯誤 -32022：支援版本只有舊版 → `initialize`；無 ommd 支援版本 → 報錯（AC-6a/b）。
///   - 不回應 → 探測上限後送 `initialize`（AC-4）。
///   - 收到探測就結束行程 → 重新啟動一次直接送 `initialize`；第二次仍結束才報錯（AC-5）。
pub async fn detect_stdio(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    timeouts: McpTimeouts,
    cache: &EraCache,
) -> Result<(StdioConnection, Value)> {
    // AC-7：已知為舊版，直接握手，不探測。
    if cache.get(name) == Some(ServerEra::Legacy) {
        return handshake_legacy(spawn_stdio(name, server, sink)?, timeouts).await;
    }

    let conn = spawn_stdio(name, server, sink.clone())?;
    let probe_timeout = probe_timeout(timeouts.startup);

    // 送 `server/discover` 探測（第 1 批不帶新版 `_meta` 三欄）。
    let reply = conn
        .request_raw("server/discover", json!({}), probe_timeout, "MCP_TIMEOUT")
        .await;

    // AC-5：伺服器在探測期間結束行程（第一行不是 initialize 就退出）→ 重新啟動一次直接送 initialize。
    if conn.is_closed() {
        return restart_and_handshake_legacy(name, server, sink, timeouts, cache).await;
    }

    match reply {
        // 伺服器回 `server/discover` 結果。
        Ok(Ok(result)) => {
            handle_discover_result(name, server, sink, timeouts, cache, conn, result).await
        }
        // 伺服器回 JSON-RPC 錯誤。
        Ok(Err(rpc_error)) => {
            let code = rpc_error.get("code").and_then(Value::as_i64).unwrap_or(0);
            match code {
                ERR_METHOD_NOT_FOUND | ERR_INVALID_PARAMS => {
                    let (conn, init) = handshake_legacy(conn, timeouts).await?;
                    cache.set(name, ServerEra::Legacy);
                    Ok((conn, init))
                }
                ERR_UNSUPPORTED_VERSION => {
                    handle_unsupported(name, server, sink, timeouts, cache, conn, &rpc_error)
                        .await
                }
                // 不是已知新版錯誤，視為舊版（lead 定案：不是已知新版錯誤的一律視為舊版）。
                _ => {
                    let (conn, init) = handshake_legacy(conn, timeouts).await?;
                    cache.set(name, ServerEra::Legacy);
                    Ok((conn, init))
                }
            }
        }
        // 探測逾時或傳輸錯誤：舊版 server 可能完全不回應（AC-4）。
        Err(_) => {
            let (conn, init) = handshake_legacy(conn, timeouts).await?;
            cache.set(name, ServerEra::Legacy);
            Ok((conn, init))
        }
    }
}

/// 處理 `server/discover` 成功結果。
///
/// 第 1 批：新版 server（含 `2026-07-28`）先沿用 `initialize`，不報錯；
/// 只有舊版且 ommd 支援 → `initialize`；無 ommd 支援版本 → 報錯（AC-6b）。
async fn handle_discover_result(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    timeouts: McpTimeouts,
    cache: &EraCache,
    conn: StdioConnection,
    result: Value,
) -> Result<(StdioConnection, Value)> {
    let supported = parse_supported(&result);

    if supported.contains(&NEW_PROTOCOL_VERSION.to_string()) {
        // 新版 server：第 1 批先沿用 initialize，不報錯（新版握手由 modern.rs 第 2 批實作）。
        return handshake_legacy_and_cache(name, cache, conn, timeouts).await;
    }

    if supports_any(&supported) {
        // 只支援舊版（AC-6a）：走 initialize。
        return handshake_legacy_and_cache(name, cache, conn, timeouts).await;
    }

    // 支援版本中沒有 ommd 支援的版本（AC-6b）：報錯，不送 initialize。
    bail!(
        "MCP server '{}' does not support any protocol version ommd supports (ommd: {:?}, server: {:?})",
        name,
        SUPPORTED_VERSIONS,
        supported
    );
}

/// `server/discover` 回 `-32022`：伺服器列出支援版本（AC-6）。
async fn handle_unsupported(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    timeouts: McpTimeouts,
    cache: &EraCache,
    conn: StdioConnection,
    rpc_error: &Value,
) -> Result<(StdioConnection, Value)> {
    let supported = parse_supported(rpc_error.get("data").unwrap_or(&Value::Null));

    if supported.contains(&NEW_PROTOCOL_VERSION.to_string()) {
        // 伺服器支援新版：第 1 批先沿用 initialize，不報錯。
        return handshake_legacy_and_cache(name, cache, conn, timeouts).await;
    }

    if supports_any(&supported) {
        // 支援版本只有舊版（AC-6a）：走 initialize。
        return handshake_legacy_and_cache(name, cache, conn, timeouts).await;
    }

    // 無 ommd 支援版本（AC-6b）：報錯，不送 initialize。
    bail!(
        "MCP server '{}' does not support any protocol version ommd supports (ommd: {:?}, server: {:?})",
        name,
        SUPPORTED_VERSIONS,
        supported
    );
}

/// 探測上限：5 秒與 `startup` 一半取小者（AC-4）。
fn probe_timeout(startup: Duration) -> Duration {
    let half = startup / 2;
    if half < Duration::from_millis(PROBE_CAP_MS) {
        half
    } else {
        Duration::from_millis(PROBE_CAP_MS)
    }
}

/// spawn 一個 stdio 連線。
fn spawn_stdio(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
) -> Result<StdioConnection> {
    StdioConnection::spawn(name, server, sink)
}

/// 舊版握手：`initialize`（2025-06-18）→ `notifications/initialized`。
async fn handshake_legacy(conn: StdioConnection, timeouts: McpTimeouts) -> Result<(StdioConnection, Value)> {
    let params = json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
    });
    let init = conn.request("initialize", params, timeouts.startup, "MCP_TIMEOUT").await?;
    conn.notify("notifications/initialized", None).await?;
    Ok((conn, init))
}

/// 送舊版握手並把時代記為舊版（AC-7）。
async fn handshake_legacy_and_cache(
    name: &str,
    cache: &EraCache,
    conn: StdioConnection,
    timeouts: McpTimeouts,
) -> Result<(StdioConnection, Value)> {
    let (conn, init) = handshake_legacy(conn, timeouts).await?;
    cache.set(name, ServerEra::Legacy);
    Ok((conn, init))
}

/// 伺服器收到探測就結束行程：重新啟動一次直接送 initialize（AC-5）。
async fn restart_and_handshake_legacy(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    timeouts: McpTimeouts,
    cache: &EraCache,
) -> Result<(StdioConnection, Value)> {
    let conn = spawn_stdio(name, server, sink)?;
    let result = handshake_legacy(conn, timeouts).await;
    match result {
        Ok((conn, init)) => {
            cache.set(name, ServerEra::Legacy);
            Ok((conn, init))
        }
        Err(e) => {
            // initialize 失敗才清掉紀錄，下次重新探測（AC-7）。
            cache.clear(name);
            Err(e)
        }
    }
}

/// 從 JSON-RPC 結果或 `data` 欄位解析 `supportedVersions` 陣列。
fn parse_supported(value: &Value) -> Vec<String> {
    value
        .get("supportedVersions")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// 伺服器支援的版本中是否有 ommd 可握手的版本。
fn supports_any(supported: &[String]) -> bool {
    supported.iter().any(|v| SUPPORTED_VERSIONS.contains(&v.as_str()))
}
