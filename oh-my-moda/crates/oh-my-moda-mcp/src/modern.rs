//! MCP 2026-07-28 新版握手（stdio，D-307 第 2 批）。
//!
//! 第 2 批開始使用新版協定：
//! - 探測請求本身帶 `params._meta` 三個欄位（AC-2）；握手後所有請求都帶 `_meta`（AC-2）。
//! - 不再送 `initialize`／`notifications/initialized`；以 `server/discover` 協商版本（AC-1）。
//! - 快取記錄 `Modern` 後，下次連線仍先送 `server/discover`（要取得 capabilities 與
//!   instructions），但不用較短的探測上限，改用全部剩餘時間。
//! - 通知不加 `_meta`（basic_versioning.md：「Every request declares…」）。

use crate::connection::StdioConnection;
use crate::era::{EraTable, NEW_PROTOCOL_VERSION, ServerEra};
use crate::http::error::{truncate, SHOWN_CHARS};
use crate::reader::Reply;
use anyhow::{bail, Result};
use serde_json::{json, Value};

/// 新版握手的 `_meta` 三個欄位（官方規格 basic/index `_meta` 節）。
const META_PROTOCOL_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_CLIENT_CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";
const META_CLIENT_INFO: &str = "io.modelcontextprotocol/clientInfo";
/// `serverInfo` 取自 `result._meta["io.modelcontextprotocol/serverInfo"]`（server_discover.md）。
const META_SERVER_INFO: &str = "io.modelcontextprotocol/serverInfo";

/// `input_required`（MRTR）錯誤訊息（AC-8）。
fn input_required_error(server: &str, method: &str) -> String {
    format!(
        "MCP server '{server}' requires additional input to complete '{method}', which ommd does not support yet"
    )
}

/// 加上新版每個請求必帶的三個欄位；呼叫端原有的 `_meta` 欄位保留，同名時以這三個為準（AC-2）。
pub(crate) fn with_meta(mut params: Value) -> Value {
    if !params.is_object() {
        params = json!({});
    }
    if !params["_meta"].is_object() {
        params["_meta"] = json!({});
    }
    let meta = &mut params["_meta"];
    meta[META_PROTOCOL_VERSION] = json!(NEW_PROTOCOL_VERSION);
    meta[META_CLIENT_CAPABILITIES] = json!({});
    meta[META_CLIENT_INFO] = json!({"name": crate::client::CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")});
    params
}

/// `DiscoverResult` 換成 `initialize` 結果的形狀，上層不必分辨新舊版；沒有的欄位省略。
pub(crate) fn init_result(discover: &Value) -> Value {
    let mut init = json!({"protocolVersion": NEW_PROTOCOL_VERSION, "capabilities": {}});
    let fields = [
        ("capabilities", discover.get("capabilities")),
        ("instructions", discover.get("instructions")),
        ("serverInfo", discover.get("_meta").and_then(|m| m.get(META_SERVER_INFO))),
    ];
    for (key, value) in fields {
        if let Some(value) = value.filter(|v| !v.is_null()) {
            init[key] = value.clone();
        }
    }
    init
}

/// 檢查結果的 `resultType`：沒有或 `complete` 才是成功。`input_required`（MRTR）回 AC-8 錯誤；
/// 其他值（含沒有宣告支援的 `task`）一律是錯誤（SA-139）。`redact` 是該連線的遮蔽函式。
pub(crate) fn check_result_type(server: &str, method: &str, result: &Value, redact: impl Fn(&str) -> String) -> Result<()> {
    let kind = match result.get("resultType") {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::String(kind)) => kind.clone(),
        Some(other) => other.to_string(),
    };
    match kind.as_str() {
        "complete" => Ok(()),
        "input_required" => bail!("{}", input_required_error(server, method)),
        _ => {
            let shown: String = redact(&kind).chars().filter(|c| !c.is_control()).collect();
            bail!("Unsupported result type '{}' for {method}", truncate(&shown, SHOWN_CHARS))
        }
    }
}

/// 採用新版：標記連線、快取記 `Modern`、回傳合成的 `initialize` 結果。
/// 若 `DiscoverResult.capabilities.tools.listChanged` 為 `true`，每條連線訂閱一次
/// `subscriptions/listen`（AC-9）。這個時間點早於第一次 `tools/list`，不會漏掉中間的變動。
pub(crate) async fn adopt_modern(
    mut conn: StdioConnection,
    probe: Reply,
    key: &(String, String),
    era_table: &EraTable,
) -> (StdioConnection, Value) {
    let discover = probe.unwrap_or_else(|_| json!({}));
    conn.set_modern();
    era_table.set(key.clone(), ServerEra::Modern);

    if discover["capabilities"]["tools"]["listChanged"] == true {
        conn.listen_for_tool_changes().await;
    }

    (conn, init_result(&discover))
}

#[cfg(test)]
mod tests;
