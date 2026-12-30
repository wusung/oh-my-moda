//! MCP 2026-07-28 新版握手（stdio，D-307 第 2 批）。
//!
//! 第 2 批開始使用新版協定：
//! - 探測請求本身帶 `_meta` 三個欄位（AC-2）；握手後所有請求都帶 `_meta`（AC-2）。
//! - 不再送 `initialize`／`notifications/initialized`；以 `server/discover` 協商版本（AC-1）。
//! - 啟動慢的新版 server：探測逾時後送 `initialize`，新版 server 會回 RPC 錯誤（連線沒有
//!   結束）。若還有剩餘時間，在同一條連線再送 `server/discover`；結果是新版就採用，
//!   否則回報原本的 `initialize` 錯誤。
//! - 快取記錄 `Modern` 後，下次連線仍先送 `server/discover`（要取得 capabilities 與
//!   instructions），但不用較短的探測上限，改用全部剩餘時間。

use crate::connection::StdioConnection;
use crate::era::{decide, Decision, NEW_PROTOCOL_VERSION};
use crate::events::McpEventSink;
use crate::reader::Reply;
use crate::timeouts::McpTimeouts;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::McpServer;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// 新版握手的 `_meta` 三個欄位（官方規格 basic/index `_meta` 節）。
const META_PROTOCOL_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_CLIENT_CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";
const META_CLIENT_INFO: &str = "io.modelcontextprotocol/clientInfo";

/// `input_required`（MRTR）錯誤訊息（AC-8）。
const INPUT_REQUIRED_ERROR: &str =
    "server requires additional input, omod does not yet support";

/// 把新版 `_meta` 三欄合併進 `params`（保留呼叫端原有欄位，同名時以這三欄為準，AC-2）。
pub(crate) fn with_meta(params: Value) -> Value {
    let mut map = match params {
        Value::Object(m) => m,
        _ => serde_json::Map::new(),
    };
    map.entry(META_PROTOCOL_VERSION.to_string())
        .or_insert_with(|| json!(NEW_PROTOCOL_VERSION));
    map.entry(META_CLIENT_CAPABILITIES.to_string())
        .or_insert_with(|| json!({}));
    map.entry(META_CLIENT_INFO.to_string()).or_insert_with(|| {
        json!({"name": crate::client::CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")})
    });
    Value::Object(map)
}

/// 從 `server/discover` 結果合成 `initialize` 結果形狀（capabilities、instructions、
/// serverInfo），讓上層不必分辨新舊版（D-307 實作規則）。
fn synthesize_init_result(discover: &Value) -> Value {
    json!({
        "protocolVersion": NEW_PROTOCOL_VERSION,
        "capabilities": discover.get("capabilities").cloned().unwrap_or(json!({})),
        "instructions": discover.get("instructions"),
        "serverInfo": discover.get("serverInfo").cloned().unwrap_or(json!({
            "name": "ommd-discover",
            "version": "0",
        })),
    })
}

/// 檢查結果的 `resultType`：`input_required`（MRTR）→ 回 AC-8 錯誤；`complete` 或缺欄位 → 正常。
pub(crate) fn check_result_type(result: &Value) -> Result<()> {
    match result.get("resultType").and_then(Value::as_str) {
        Some("input_required") => bail!("{}", INPUT_REQUIRED_ERROR),
        Some("complete") | None => Ok(()),
        Some(_) => Ok(()),
    }
}

/// 啟動慢的新版 server 回退：探測逾時後送 `initialize`，收到 RPC 錯誤（連線沒結束）時，
// 若還有剩餘時間，在同一條連線再送 `server/discover`；結果是新版就採用，否則回報
// 原本的 `initialize` 錯誤。
pub(crate) async fn slow_start_fallback(
    name: &str,
    server: &McpServer,
    sink: Option<McpEventSink>,
    timeouts: McpTimeouts,
    deadline: Instant,
    key: &(String, String),
    era_table: &crate::era::EraTable,
) -> Result<(StdioConnection, Value)> {
    let mut conn = crate::era::spawn_stdio(name, server, sink.clone())?;
    // 送 `initialize`，新版 server 應回 RPC 錯誤。
    let init_reply = conn
        .request_raw(
            "initialize",
            json!({
                "protocolVersion": crate::client::PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {"name": crate::client::CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
            }),
            remaining(deadline),
            "MCP_TIMEOUT",
        )
        .await;

    // 連線在 initialize 期間結束 → 重新啟動一次直接送 legacy initialize。
    if conn.is_closed() {
        conn.shutdown().await;
        return crate::era::direct_legacy(
            name, server, sink, timeouts.startup, remaining(deadline), key,
        )
        .await;
    }

    match init_reply {
        Ok(Ok(init)) => {
            // initialize 正常回應 → 舊版 server，採用 legacy。
            crate::era::handshake_legacy(name, &conn, timeouts.startup, remaining(deadline)).await?;
            era_table.set(key.clone(), crate::era::ServerEra::Legacy);
            Ok((conn, init))
        }
        Ok(Err(rpc_error)) => {
            // initialize 回 RPC 錯誤（連線沒結束）：可能是新版 server。若還有剩餘時間，
            // 再送 server/discover；結果是新版就採用，否則回報原本的 initialize 錯誤。
            let remaining_now = remaining(deadline);
            if remaining_now.is_zero() {
                return Err(conn.rpc_error("initialize", &rpc_error));
            }
            let discover_reply = conn
                .request_raw(
                    "server/discover",
                    with_meta(json!({})),
                    remaining_now,
                    "MCP_TIMEOUT",
                )
                .await;
            let discover_reply = match discover_reply {
                Ok(r) => r,
                Err(_) => return Err(conn.rpc_error("initialize", &rpc_error)),
            };
            if conn.is_closed() {
                conn.shutdown().await;
                return crate::era::direct_legacy(
                    name, server, sink, timeouts.startup, remaining(deadline), key,
                )
                .await;
            }
            match decide(&discover_reply) {
                Decision::Modern => {
                    let discover = match &discover_reply {
                        Ok(result) => result.get("result").cloned().unwrap_or(Value::Null),
                        Err(_) => bail!("modern fallback: unexpected discover response"),
                    };
                    let init_result = synthesize_init_result(&discover);
                    conn.set_modern();
                    era_table.set(key.clone(), crate::era::ServerEra::Modern);
                    Ok((conn, init_result))
                }
                _ => Err(conn.rpc_error("initialize", &rpc_error)),
            }
        }
        // initialize 傳輸錯誤/逾時 → 舊版行為，重新啟動 legacy。
        Err(_) => crate::era::direct_legacy(
            name, server, sink, timeouts.startup, remaining(deadline), key,
        )
        .await,
    }
}

/// 判斷 stdio 伺服器時代並完成握手（第 2 批：開始使用新版）。
/// 送 `server/discover`（帶 `_meta`）；Modern 採用新版，Legacy 送 legacy handshake，
//  Incompatible 報錯。探測逾時時由呼叫方（era::detect_stdio）進入 slow_start_fallback。
pub(crate) async fn complete_modern_probe(
    mut conn: StdioConnection,
    probe: &Reply,
    key: &(String, String),
    era_table: &crate::era::EraTable,
) -> Result<(StdioConnection, Value)> {
    let discover = match probe {
        Ok(result) => result.get("result").cloned().unwrap_or(Value::Null),
        Err(_) => bail!("modern probe: unexpected discover response"),
    };
    let init_result = synthesize_init_result(&discover);
    conn.set_modern();
    era_table.set(key.clone(), crate::era::ServerEra::Modern);
    Ok((conn, init_result))
}

/// 剩餘時間（deadline - now）。
pub(crate) fn remaining(deadline: Instant) -> Duration {
    deadline.saturating_duration_since(Instant::now())
}
