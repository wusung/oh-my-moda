//! One tool of one MCP server, offered as `mcp__<server>__<tool>`.

use super::interaction;
use super::naming::NamedTool;
use super::result_limit::{error_text, limit_success};
use super::McpSession;
use crate::tool::{Loss, Tool};
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;

/// Name and description come from the server's `tools/list`; `input_schema()` returns the
/// schema after `schema::adapt` (SA-417): non-conforming schemas are excluded by the catalog
/// instead of failing the whole model request.
pub struct McpServerTool {
    session: Arc<McpSession>,
    tool: NamedTool,
}

impl McpServerTool {
    pub(super) fn new(session: Arc<McpSession>, tool: NamedTool) -> Self {
        Self { session, tool }
    }

    /// Original (not normalized) name of the server.
    pub fn server(&self) -> &str {
        &self.tool.server
    }

    /// 伺服器 `tools/list` 給的原始名稱。
    pub(super) fn original_name(&self) -> &str {
        self.tool.original()
    }

    /// 套用這個工具的輸出上限；hook 改寫後的結果也使用（SA-346）。
    pub(crate) fn limit(&self, result: Value) -> Value {
        limit_success(&self.tool.name, &self.tool.definition, result)
    }

    /// 伺服器標明每次呼叫都要由人核准（SA-416）。
    pub(crate) fn requires_user_interaction(&self) -> bool {
        self.session.requires_user_interaction(&self.tool.server, self.tool.original())
    }

    async fn send(&self, args: Value, approved: bool) -> Result<Value> {
        let result = self.session.call(&self.tool.server, self.tool.original(), args, approved).await?;
        Ok(self.limit(result))
    }
}

#[async_trait]
impl Tool for McpServerTool {
    fn name(&self) -> String {
        self.tool.name.clone()
    }

    fn description(&self) -> String {
        self.tool.definition.get("description").and_then(Value::as_str).unwrap_or_default().to_string()
    }

    fn input_schema(&self) -> Value {
        let schema = self.tool.definition.get("inputSchema").cloned();
        schema.unwrap_or_else(|| json!({"type": "object", "properties": {}}))
    }

    /// `annotations.readOnlyHint`；沒有宣告或不是布林值時視為會改變內容。
    fn read_only_hint(&self) -> bool {
        self.tool.definition.pointer("/annotations/readOnlyHint").and_then(Value::as_bool).unwrap_or(false)
    }

    /// 標記的工具每次呼叫都詢問（FR-402-02）。
    fn loss(&self, _args: &Value) -> Option<Loss> {
        self.requires_user_interaction().then(|| interaction::loss(&self.tool.server, self.tool.original()))
    }

    /// `auto` 模式也由本機使用者核准，不送分類器。
    fn auto_ask(&self, args: &Value) -> Option<Loss> {
        self.loss(args)
    }

    async fn invoke(&self, args: Value) -> Result<Value> {
        self.send(args, false).await
    }

    /// `approved` 有值表示權限判定時已知道要由人核准，且放行的是使用者。
    async fn invoke_approved(&self, args: Value, approved: Option<&Loss>) -> Result<Value> {
        self.send(args, approved.is_some()).await
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

/// A `tools/call` result as tool output; `isError: true` becomes an error
/// carrying the server's text.
pub(super) fn into_tool_result(server: &str, tool: &str, mut result: Value) -> Result<Value> {
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        let text = error_text(content_text(&result));
        return Err(anyhow!("MCP tool '{tool}' on server '{server}' returned an error: {text}"));
    }
    // Success: drop the (false) `isError` flag so the agent loop's text
    // heuristic (contains "Error") does not flag it.
    if let Some(obj) = result.as_object_mut() {
        obj.remove("isError");
    }
    Ok(result)
}

/// Text of the `content` blocks, or the raw JSON when there is no text block.
fn content_text(result: &Value) -> String {
    let blocks = result.get("content").and_then(Value::as_array);
    let texts: Vec<&str> =
        blocks.into_iter().flatten().filter_map(|b| b.get("text").and_then(Value::as_str)).collect();
    if texts.is_empty() { result.to_string() } else { texts.join("\n") }
}
