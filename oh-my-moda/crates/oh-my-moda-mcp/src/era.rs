//! MCP 伺服器時代偵測（stdio，REQ-261 FR-261-09，D-307 第 1 批）。
//!
//! MCP 2026-07-28 移除 `initialize`／`notifications/initialized`，改以
//! `server/discover` 協商版本，每個請求在 `params._meta` 帶三個欄位。
//! 本模組負責「偵測伺服器是舊版（2025-06-18）還是新版（2026-07-28）」，
//! 並把判斷結果保留在記憶體中，避免重複探測。
//!
//! 第 2 批邏輯（AC-1／AC-2／AC-8）：
//! - 已知為舊版 → 直接送 `initialize`（不探測，AC-7）。
//! - 已知為新版 → 探測用全部剩餘時間；否則較短上限。
//! - 送 `server/discover`（帶 `params._meta` 三欄）：
//!   - 決策為 Modern → 採用新版（`adopt_modern`）。
//!   - 決策為 Incompatible → 報錯，不送 `initialize`（AC-6b）。
//!   - 決策為 Legacy → 送 `initialize`；失敗時重新啟動並清快取（AC-5、AC-7）。
//! - 探測逾時（舊版 server 不回應，AC-4）或 `initialize` 被新版拒絕時，同一條連線
//!   再送一次 `server/discover`；結果是新版就採用，否則回報原本錯誤。
//!
//! 快取為行程層級靜態表，鍵為伺服器名稱 + **未展開**的設定內容
//! (`server.entry()`)，不放入展開後的金鑰（AC-7）。

use crate::client::{CLIENT_NAME, PROTOCOL_VERSION};
use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::modern::{adopt_modern, with_meta};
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
    /// 視為新版。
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

/// 探測上限：5 秒與剩餘時間一半取小者。HTTP 與 stdio 共用。
pub(crate) fn probe_timeout(remaining: Duration) -> Duration {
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

/// 沒有共同版本的錯誤；stdio 與 HTTP 共用。
pub(crate) fn incompatible(server: &str, versions: &[String]) -> anyhow::Error {
    anyhow::anyhow!(
        "MCP server '{server}' does not support any protocol version ommd supports (ommd: {SUPPORTED_VERSIONS:?}, server: {versions:?})"
    )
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
/// 第 2 批邏輯（AC-1／AC-2／AC-8）：
/// - 已知為舊版 → 直接送 `initialize`（不探測，AC-7）。
/// - 已知為新版 → 探測用全部剩餘時間；否則較短上限。
/// - 送 `server/discover`（帶 `params._meta` 三欄）：
///   - 決策為 Modern → 採用新版（`adopt_modern`）。
///   - 決策為 Incompatible → 報錯，不送 `initialize`（AC-6b）。
///   - 決策為 Legacy → 送 `initialize`；失敗時重新啟動並清快取（AC-5、AC-7）。
/// - 探測逾時（舊版 server 不回應，AC-4）或 `initialize` 被新版拒絕時，同一條連線
///   再送一次 `server/discover`；結果是新版就採用，否則回報原本錯誤。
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

    // 已知為新版 → 探測用全部剩餘時間；否則較短上限（快取為 Modern 時不套用較短上限）。
    let known_modern = EraTable::instance().get(&key) == Some(ServerEra::Modern);
    let limit = if known_modern {
        remaining(deadline)
    } else {
        probe_timeout(remaining(deadline))
    };
    let conn = spawn_stdio(name, server, sink.clone())?;
    let probe = conn
        .request_raw("server/discover", with_meta(json!({})), limit, "MCP_TIMEOUT")
        .await;

    // A.4：連線在探測期間結束行程 → 重新啟動一次直接送 legacy initialize。
    if conn.is_closed() {
        conn.shutdown().await;
        return restart_legacy(name, server, sink, timeouts.startup, remaining(deadline), &key).await;
    }

    let decision = probe.as_ref().map_or(Decision::Legacy, decide);
    match decision {
        Decision::Modern => {
            let reply = probe.unwrap();
            return Ok(adopt_modern(conn, reply, &key, &EraTable::instance()).await);
        }
        Decision::Incompatible(versions) => return Err(incompatible(name, &versions)),
        Decision::Legacy => {}
    }

    let error = match handshake_legacy(name, &conn, timeouts.startup, remaining(deadline)).await {
        Ok(init) => {
            EraTable::instance().set(key, ServerEra::Legacy);
            return Ok((conn, init));
        }
        Err(e) => e,
    };

    if conn.is_closed() {
        conn.shutdown().await;
        return restart_legacy(name, server, sink, timeouts.startup, remaining(deadline), &key).await;
    }

    // 啟動慢的新版 server：探測逾時，`initialize` 被拒絕。同一條連線再問一次。
    if probe.is_err() && !remaining(deadline).is_zero() {
        let again = conn
            .request_raw("server/discover", with_meta(json!({})), remaining(deadline), "MCP_TIMEOUT")
            .await;
        if again.as_ref().is_ok_and(|r| decide(r) == Decision::Modern) {
            let reply = again.unwrap();
            return Ok(adopt_modern(conn, reply, &key, &EraTable::instance()).await);
        }
    }

    EraTable::instance().clear(&key);
    Err(error)
}

/// 結束訊號送給整個行程群組時（例如 `ommd respawn`），伺服器可能比 ommd 先結束；等 ommd 也處理到訊號。
const EXIT_SETTLE: Duration = Duration::from_millis(300);

/// 探測或握手期間伺服器結束，重新啟動一次。
/// ommd 正在結束時，伺服器是由 ommd 關閉的，不可再啟動：伺服器的啟動動作會多執行一次。
async fn restart_legacy(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    startup: Duration,
    remaining: Duration,
    key: &(String, String),
) -> Result<(StdioConnection, Value)> {
    let deadline = Instant::now() + remaining;
    tokio::time::sleep(EXIT_SETTLE.min(remaining)).await;
    if crate::child_registry::is_exiting() {
        bail!("MCP server '{name}' was stopped because ommd is exiting");
    }
    direct_legacy(name, server, sink, startup, self::remaining(deadline), key).await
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
