//! MCP 伺服器時代偵測（stdio，REQ-261 FR-261-09，D-307 第 1 批）。
//!
//! MCP 2026-07-28 移除 `initialize`／`notifications/initialized`，改以
//! `server/discover` 協商版本，每個請求在 `params._meta` 帶三個欄位。
//! 本模組負責「偵測伺服器是舊版（2025-06-18）還是新版（2026-07-28）」，
//! 並把判斷結果保留在記憶體中，避免重複探測。
//!
//! 第 1 批僅處理 stdio；HTTP 不動。新版 server 在第 1 批遇到時先沿用
//! `initialize`，不得報錯（新版握手由 `modern.rs` 第 2 批實作）。
//!
//! 快取為行程層級靜態表，鍵為伺服器名稱 + **未展開**的設定內容
//! (`server.entry()`)，不放入展開後的金鑰（AC-7）。

use crate::client::{CLIENT_NAME, PROTOCOL_VERSION};
use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::timeouts::McpTimeouts;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::{McpServer, McpServerEntry};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// MCP 2026-07-28 協定版本（ommd 支援的最新版本）。
pub const NEW_PROTOCOL_VERSION: &str = "2026-07-28";
/// ommd 可握手的協定版本（錯誤訊息中列出）。
const SUPPORTED_VERSIONS: &[&str] = &["2026-07-28", "2025-06-18"];

/// `server/discover` 的錯誤碼（JSON-RPC 2.0）。
const ERR_METHOD_NOT_FOUND: i64 = -32601;
const ERR_INVALID_PARAMS: i64 = -32602;
const ERR_UNSUPPORTED_VERSION: i64 = -32022;

/// `server/discover` 探測的上限：5 秒與剩餘時間一半取小者（AC-4）。
const PROBE_CAP_MS: u64 = 5_000;

/// 伺服器時代。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerEra {
    /// 舊版 MCP：`initialize` → `notifications/initialized`，不帶 `_meta` 三欄。
    Legacy,
    /// 新版 MCP 2026-07-28：`server/discover` → 每個請求帶 `_meta` 三欄。
    Modern,
}

/// `server/discover` 判斷結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// 視為舊版，走 `initialize`。
    Legacy,
    /// 視為新版（本批先沿用 `initialize`，不報錯）。
    Modern,
    /// 伺服器不支援 ommd 任何版本，報錯，不送 `initialize`。
    Incompatible(Vec<String>),
}

/// 行程層級時代快取（記憶體，不寫檔）。
pub struct EraTable {
    entries: Mutex<HashMap<(String, String), ServerEra>>,
}

impl EraTable {
    pub fn instance() -> &'static Self {
        static INSTANCE: OnceLock<EraTable> = OnceLock::new();
        INSTANCE.get_or_init(|| Self { entries: Mutex::new(HashMap::new()) })
    }

    /// 快取鍵：伺服器名稱 + 未展開的設定內容（不放展開後的金鑰）。
    pub fn key(name: &str, server: &McpServer) -> (String, String) {
        (name.to_string(), entry_key(server.entry()))
    }

    pub fn get(&self, key: &(String, String)) -> Option<ServerEra> {
        self.entries.lock().unwrap().get(key).copied()
    }

    pub fn set(&self, key: (String, String), era: ServerEra) {
        self.entries.lock().unwrap().insert(key, era);
    }

    pub fn clear(&self, key: &(String, String)) {
        self.entries.lock().unwrap().remove(key);
    }
}

/// 從未展開的 `McpServerEntry` 建構決定性快取鍵。
fn entry_key(entry: &McpServerEntry) -> String {
    let mut parts = Vec::new();
    parts.push(format!("command={:?}", entry.command));
    parts.push(format!("args={:?}", entry.args));
    parts.push(format!("env={:?}", entry.env));
    parts.push(format!("url={:?}", entry.url));
    parts.push(format!("headers={:?}", entry.headers));
    parts.push(format!("allowed_commands={:?}", entry.allowed_commands));
    parts.push(format!("timeout={:?}", entry.timeout));
    parts.join("\0")
}

/// 探測上限：5 秒與剩餘時間一半取小者。
fn probe_timeout(remaining: Duration) -> Duration {
    let half = remaining / 2;
    if half < Duration::from_millis(PROBE_CAP_MS) {
        half
    } else {
        Duration::from_millis(PROBE_CAP_MS)
    }
}

fn remaining(deadline: Instant) -> Duration {
    deadline.saturating_duration_since(Instant::now())
}

/// 判斷 `server/discover` 回應（結果或錯誤）的時代（純函式，供單元測試）。
///
/// `Reply` (`Result<Value, Value>`) 已經是 JSON-RPC `result`/`error` 欄位的
/// 內容，不是整個 JSON-RPC 物件：`Ok(result)` 是 `result`，`Err(err)` 是
/// `error`（含 `code` 與 `data`）。
///
/// 官方規格 `basic/versioning.md`：`-32022` 的版本清單在 `error.data.supported`；
/// `supportedVersions` 只用在 `DiscoverResult` 成功結果。
pub fn decide(reply: &Result<Value, Value>) -> Decision {
    match reply {
        Ok(result) => decide_from_versions(parse_supported(result)),
        Err(rpc_error) => {
            let code = rpc_error.get("code").and_then(Value::as_i64).unwrap_or(0);
            match code {
                ERR_METHOD_NOT_FOUND | ERR_INVALID_PARAMS => Decision::Legacy,
                ERR_UNSUPPORTED_VERSION => {
                    // `-32022`：版本清單在 `error.data.supported`（官方 spec）。
                    decide_from_versions(parse_supported(
                        rpc_error.get("data").unwrap_or(&Value::Null),
                    ))
                }
                // 不是已知新版錯誤，視為舊版（lead 定案：不是已知新版錯誤的一律視為舊版）。
                _ => Decision::Legacy,
            }
        }
    }
}

fn decide_from_versions(supported: Vec<String>) -> Decision {
    if supported.contains(&NEW_PROTOCOL_VERSION.to_string()) {
        return Decision::Modern;
    }
    // 任何早於 2026-07-28 的版本（YYYY-MM-DD，直接比較字串）=> initialize。
    if supported.iter().any(|v| v.as_str() < NEW_PROTOCOL_VERSION) {
        return Decision::Legacy;
    }
    // 清單空的、缺少或不是陣列 => initialize（不視為不相容）。
    if supported.is_empty() {
        return Decision::Legacy;
    }
    // 只有晚於 2026-07-28 的版本 => 報錯，不送 initialize。
    Decision::Incompatible(supported)
}

/// 從 JSON-RPC 結果或 `data` 欄位解析版本清單。
/// `DiscoverResult` 用 `supportedVersions`；`-32022` 錯誤用 `data.supported`。
fn parse_supported(value: &Value) -> Vec<String> {
    if let Some(arr) = value.get("supportedVersions").and_then(|v| v.as_array()) {
        return arr.iter().filter_map(|v| v.as_str().map(String::from)).collect();
    }
    value
        .get("supported")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// 判斷 stdio 伺服器時代並完成握手，回傳（連線、initialize 結果形狀的 `Value`）。
///
/// 第 1 批邏輯（AC-3～AC-7）：
/// - 已知為舊版 → 直接送 `initialize`（不探測，AC-7）。
/// - 否則送 `server/discover`（不帶新版 `_meta` 三欄）：
///   - 決策為 Modern → 第 1 批先沿用 `initialize`，不報錯。
///   - 決策為 Legacy → `initialize`。
///   - 決策為 Incompatible → 報錯，不送 `initialize`（AC-6b）。
///   - 錯誤 -32601/-32602/-32000 → `initialize`（AC-3）。
///   - 不回應 → 探測上限後送 `initialize`（AC-4）。
///   - 連線在探測或 `initialize` 完成前結束行程 → 重新啟動一次直接送 `initialize`；
///     第二次失敗才報錯（AC-5、A.4）。重新啟動前先 `shutdown()` 舊連線。
///   - 所有 `initialize` 失敗都清快取紀錄，下次重新探測（AC-7、A.5）。
///   - 探測、`initialize`、重新啟動後的 `initialize` 共用從開始時算的 deadline，
///     總時間不超過 `MCP_TIMEOUT`（A.3）。
pub async fn detect_stdio(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    timeouts: McpTimeouts,
) -> Result<(StdioConnection, Value)> {
    let key = EraTable::key(name, server);
    let deadline = Instant::now() + timeouts.startup;

    // AC-7：已知為舊版，直接握手，不探測。
    if EraTable::instance().get(&key) == Some(ServerEra::Legacy) {
        return direct_legacy(name, server, sink, timeouts.startup, remaining(deadline), &key).await;
    }

    // 新連線：先送 `server/discover` 探測（第 1 批不帶新版 `_meta` 三欄）。
    let conn = spawn_stdio(name, server, sink.clone())?;
    let probe_timeout = probe_timeout(remaining(deadline));
    let reply = conn
        .request_raw("server/discover", json!({}), probe_timeout, "MCP_TIMEOUT")
        .await;

    // A.4：連線在探測期間結束行程 → 重新啟動一次直接送 initialize。
    if conn.is_closed() {
        conn.shutdown().await;
        return direct_legacy(name, server, sink, timeouts.startup, remaining(deadline), &key).await;
    }

    let decision = match &reply {
        Ok(reply) => decide(reply),
        Err(_) => Decision::Legacy,
    };

    match decision {
        Decision::Modern | Decision::Legacy => {
            match handshake_legacy(name, &conn, timeouts.startup, remaining(deadline)).await {
                Ok(init) => {
                    EraTable::instance().set(key, ServerEra::Legacy);
                    return Ok((conn, init));
                }
                Err(e) => {
                    // initialize 失敗：連線若已結束，重新啟動一次直接送 initialize；
                    // 第二次失敗才報錯（AC-5、A.4）。重新啟動前先 shutdown() 舊連線。
                    if conn.is_closed() {
                        conn.shutdown().await;
                        // 重新啟動的恢復嘗試使用完整的 startup 預算（不受先前探測與
                        // initialize 耗時影響；第二次失敗才報錯，AC-5、A.4）。
                        return direct_legacy(name, server, sink, timeouts.startup, timeouts.startup, &key).await;
                    }
                    EraTable::instance().clear(&key);
                    return Err(e);
                }
            }
        }
        Decision::Incompatible(versions) => {
            bail!(
                "MCP server '{}' does not support any protocol version ommd supports (ommd: {:?}, server: {:?})",
                name,
                SUPPORTED_VERSIONS,
                versions
            );
        }
    }
}

/// 直接送舊版握手（不探測），失敗時清快取。用於 AC-7 已知舊版與 A.4 重新啟動。
async fn direct_legacy(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    startup: Duration,
    remaining: Duration,
    key: &(String, String),
) -> Result<(StdioConnection, Value)> {
    let conn = spawn_stdio(name, server, sink.clone())?;
    match handshake_legacy(name, &conn, startup, remaining).await {
        Ok(init) => {
            EraTable::instance().set(key.clone(), ServerEra::Legacy);
            Ok((conn, init))
        }
        Err(e) => {
            EraTable::instance().clear(key);
            Err(e)
        }
    }
}


/// 舊版握手：`initialize`（2025-06-18）→ `notifications/initialized`。
/// 實際等待受 `remaining` 限制（總時間不超過 `MCP_TIMEOUT`，A.3），但逾時訊息
/// 顯示使用者設定的 `startup`（`MCP_TIMEOUT`）並含 server 名稱。
async fn handshake_legacy(
    name: &str,
    conn: &StdioConnection,
    startup: Duration,
    remaining: Duration,
) -> Result<Value> {
    if remaining.is_zero() {
        bail!(
            "MCP server '{}' timed out after {} ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)",
            name,
            startup.as_millis()
        );
    }
    let params = json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
    });
    // `conn.request` 以 `startup` 當作訊息中的逾時數字；外層以 `remaining` 限制實際等待，
    // 讓總時間不超過 `MCP_TIMEOUT`（A.3）。
    let init = match tokio::time::timeout(
        remaining,
        conn.request("initialize", params, startup, "MCP_TIMEOUT"),
    )
    .await
    {
        Ok(Ok(init)) => init,
        Ok(Err(e)) => return Err(e),
        Err(_) => {
            bail!(
                "MCP server '{}' timed out after {} ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)",
                name,
                startup.as_millis()
            );
        }
    };
    conn.notify("notifications/initialized", None).await?;
    Ok(init)
}

/// spawn 一個 stdio 連線。
fn spawn_stdio(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
) -> Result<StdioConnection> {
    StdioConnection::spawn(name, server, sink)
}

#[cfg(test)]
mod tests;
