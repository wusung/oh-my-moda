//! `McpEvents` 工具：列出已連線 MCP 伺服器提供的事件，並由模型訂閱一個事件（REQ-261 FR-261-04～06，D-098 第 1 個 commit）。
//!
//! 不帶 `event` 列出；帶 `event`（非 null）進入訂閱流程，必須經使用者核准後才送 `events/stream`。
//! 訂閱的登記表與背景工作在 `subscriptions`；核准前的一律拒絕在 `loop_/event_gate`。

use super::{McpSession, subscriptions};
use crate::tool::{Loss, Tool};
use crate::terminal_text::strip_terminal_controls;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use oh_my_moda_config::debug;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use uuid::Uuid;

/// Lists the events that connected MCP servers offer and subscribes to one.
pub struct McpEventsTool(pub(super) Arc<McpSession>);

const EVENT_ARG: &str = "event";
const SERVER_ARG: &str = "server";
const ARGUMENTS_ARG: &str = "arguments";
const DESCRIPTION_ARG: &str = "description";
const TIMEOUT_MS_ARG: &str = "timeout_ms";

/// 只含推送或輪詢支援的事件型別才列出；純 webhook 交付的型別不列出，並寫一行除錯紀錄。
fn is_webhook_only(delivery: Option<&Value>) -> bool {
    let Some(delivery) = delivery.and_then(Value::as_array) else {
        return false;
    };
    !delivery.is_empty()
        && delivery.iter().all(|v| v.as_str() == Some("webhook"))
}

/// 把伺服器回來的一個事件描述物件轉成工具輸出的一筆。
fn render_event(server: &str, event: &Value) -> Value {
    let mut entry = json!({"server": server, "name": event.get("name")});
    if let Some(obj) = entry.as_object_mut() {
        for key in ["title", "description", "inputSchema", "payloadSchema"] {
            if let Some(value) = event.get(key) {
                obj.insert(key.to_string(), value.clone());
            }
        }
    }
    entry
}

/// 訂閱參數的驗證結果。
#[derive(Debug, PartialEq, Eq, Clone)]
struct SubParams {
    server: String,
    event: String,
    arguments: Value,
    description: String,
    timeout_ms: Option<u64>,
}

/// 解析並驗證訂閱參數；參數不合規時回傳錯誤字串。
fn parse_subscribe(args: &Value) -> Result<SubParams, String> {
    let event = args.get(EVENT_ARG).and_then(Value::as_str);
    let Some(event) = event else {
        return Err("event must be a non-empty string".to_string());
    };
    if event.trim().is_empty() {
        return Err("event must be a non-empty string".to_string());
    }
    let server = args
        .get(SERVER_ARG)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "subscribing to an event needs server and description".to_string())?;
    let description = args
        .get(DESCRIPTION_ARG)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "subscribing to an event needs server and description".to_string())?;
    let arguments = args.get(ARGUMENTS_ARG).cloned().unwrap_or(json!({}));
    if !arguments.is_object() {
        return Err("arguments must be an object".to_string());
    }
    let timeout_ms = match args.get(TIMEOUT_MS_ARG) {
        None | Some(Value::Null) => None,
        Some(Value::Number(n)) => n.as_u64().filter(|&ms| ms > 0).ok_or("timeout_ms must be a positive integer")?,
        Some(_) => return Err("timeout_ms must be a positive integer".to_string()),
    };
    Ok(SubParams {
        server: server.to_string(),
        event: event.to_string(),
        arguments,
        description: description.to_string(),
        timeout_ms,
    })
}

/// 訂閱時的核准損失：`text` 給畫面顯示，`detail` 為參數的完整 JSON，`always_ask` 為 true。
/// 四個欄位都去除終端控制碼，並把換行／縮排換成空格，避免偽造核准畫面。
fn subscribe_loss(params: &SubParams) -> Loss {
    let one_line = |s: &str| strip_terminal_controls(s).replace(['\n', '\r', '\t'], " ");
    let text = format!(
        "Claude wants to subscribe to {}\nServer: {}\nDescription: {}\nArguments: {}",
        one_line(&params.event),
        one_line(&params.server),
        one_line(&params.description),
        serde_json::to_string(&params.arguments).unwrap_or_default(),
    );
    let detail = serde_json::to_string(&json!({
        "server": params.server,
        "event": params.event,
        "arguments": params.arguments,
        "description": params.description,
        "timeout_ms": params.timeout_ms,
    }))
    .unwrap_or_default();
    Loss { text, detail, always_ask: true }
}

impl McpSession {
    /// `server` 的事件，或 `None` 時全部已連線伺服器的事件。
    /// 單一伺服器失敗時不影響其他伺服器；失敗的列在 `unavailable`（`server`、`reason`）。
    async fn events(&self, server: Option<&str>) -> Result<Value> {
        match server {
            Some(name) => {
                self.check_server(name)?;
                self.ensure_connected(name)?;
                let client = self.pool.client(name).await?;
                if !client.offers_events() {
                    return Err(anyhow!("MCP server '{name}' does not offer events"));
                }
                let events = client.list_events().await?;
                Ok(json!({"events": self.render_events(name, &events)}))
            }
            None => {
                let servers = self.connected_servers();
                let mut events = Vec::new();
                let mut unavailable = Vec::new();
                for name in servers {
                    let listed = match self.pool.client(&name).await {
                        Ok(client) => client.list_events().await,
                        Err(e) => Err(e),
                    };
                    match listed {
                        Ok(list) => events.extend(self.render_events(&name, &list)),
                        Err(e) => unavailable.push(json!({"server": name, "reason": format!("{e:#}")})),
                    }
                }
                let mut result = json!({"events": events});
                if !unavailable.is_empty() {
                    result["unavailable"] = json!(unavailable);
                }
                Ok(result)
            }
        }
    }

    /// 把一個伺服器的事件清單轉成工具輸出，純 webhook 型別除外。
    fn render_events(&self, server: &str, events: &[Value]) -> Vec<Value> {
        let mut out = Vec::new();
        for event in events {
            let name = event.get("name").and_then(Value::as_str).unwrap_or("");
            if is_webhook_only(event.get("delivery")) {
                debug::log(
                    "mcp",
                    format!(
                        "MCP server '{server}' event '{name}' delivers only via webhook; not listed by McpEvents"
                    ),
                );
                continue;
            }
            out.push(render_event(server, event));
        }
        out
    }
}

#[async_trait]
impl Tool for McpEventsTool {
    fn name(&self) -> String {
        "McpEvents".to_string()
    }

    fn description(&self) -> String {
        "Lists the events that connected MCP servers offer and subscribes to one. Omit `event` to list; provide `server`, `event`, `arguments` and `description` to subscribe (requires user approval). Events are pushed automatically to the main conversation—do not poll or wait for them.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "MCP server name; required to subscribe, optional to list"}
                ,
                "event": {"type": "string", "description": "Event type name to subscribe to; omit to list all events"},
                "arguments": {"type": "object", "description": "Subscription arguments matching the event's inputSchema"},
                "description": {"type": "string", "description": "User-visible description of the subscription; required to subscribe"},
                "timeout_ms": {"type": "integer", "description": "Subscription time limit in milliseconds; no limit when omitted"}
            }
        })
    }

    /// 列出不需要權限；訂閱由 `loss`／`auto_ask` 的 `always_ask` 逐次要求使用者核准。
    fn requires_permission(&self) -> bool {
        false
    }

    fn read_only_hint(&self) -> bool {
        true
    }

    /// 訂閱的損失：每次都要由使用者核准，allow 規則與 bypassPermissions 都不能免除。參數不合規時回 `None`，
    /// 由 `invoke`／`invoke_approved` 直接回參數錯誤，不詢問。
    fn loss(&self, args: &Value) -> Option<Loss> {
        if !args.get(EVENT_ARG).is_some_and(|v| !v.is_null()) {
            return None;
        }
        parse_subscribe(args).ok().map(|params| subscribe_loss(&params))
    }

    /// `auto` 模式下訂閱也必須由本機使用者核准，不送分類器。
    fn auto_ask(&self, args: &Value) -> Option<Loss> {
        self.loss(args)
    }

    /// 列出時直接執行；訂閱只能在核准後經 `invoke_approved` 送出，`invoke` 收到訂閱參數時拒絕。
    async fn invoke(&self, args: Value) -> Result<Value> {
        if args.get(EVENT_ARG).is_some_and(|v| !v.is_null()) {
            // 參數不合規時回 parse_subscribe 的錯誤；合規則表示未核准的訂閱，直接拒絕。
            if let Ok(_) = parse_subscribe(&args) {
                return Err(anyhow!("subscribing to an event needs user approval"));
            }
            return Err(anyhow!(
                "{}",
                parse_subscribe(&args).unwrap_err()
            ));
        }
        let server = args.get(SERVER_ARG).and_then(Value::as_str);
        self.0.events(server).await
    }

    /// 核准後立刻訂閱並回傳 id 與 `subscribing`，不等伺服器。
    /// `approved` 必須與重新計算的 `loss` 相同，否則拒絕。
    async fn invoke_approved(&self, args: Value, approved: Option<&Loss>) -> Result<Value> {
        if !args.get(EVENT_ARG).is_some_and(|v| !v.is_null()) {
            return self.invoke(args).await;
        }
        let params = parse_subscribe(&args)
            .map_err(|e| anyhow!("{e}"))?;
        let loss = subscribe_loss(&params);
        let approved = approved.ok_or_else(|| anyhow!("subscribing to an event needs user approval"))?;
        if approved != &loss {
            return Err(anyhow!("subscription approval does not match the requested parameters"));
        }
        self.0.check_server(&params.server)?;
        self.0.ensure_connected(&params.server)?;
        let client = self.0.pool.client(&params.server).await?;
        if !client.offers_events() {
            return Err(anyhow!(
                "MCP server '{}' does not offer events",
                params.server
            ));
        }
        let event_value = json!({"name": params.event});
        let id = format!("evt_{}", Uuid::new_v4());
        if !subscriptions::SUBSCRIPTIONS.register(&id, &params.server, &params.event, &params.description) {
            return Err(anyhow!("subscription id already exists"));
        }
        let task = tokio::spawn(subscriptions::run_subscription(
            id.clone(),
            client,
            event_value,
            params.arguments,
            params.timeout_ms,
        ));
        let abort = task.abort_handle();
        if !subscriptions::SUBSCRIPTIONS.set_abort(&id, abort) {
            return Err(anyhow!("subscription already stopped"));
        }
        Ok(json!({"id": id, "status": "subscribing"}))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[cfg(test)]
mod tests;
