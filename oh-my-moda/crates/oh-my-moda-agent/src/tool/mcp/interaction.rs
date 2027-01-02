//! REQ-402（SA-416）：伺服器在工具定義標明「必須由人核准」。
//! 這類工具每次呼叫都詢問；allow 規則、權限模式、hook 與分類器都不能代替使用者。

use super::naming::original_name;
use super::McpSession;
use crate::tool::Loss;
use anyhow::{anyhow, Result};
use serde_json::Value;

/// 鍵名含 `/`，不能用 JSON pointer 取值。
const MARK: &str = "anthropic/requiresUserInteraction";

/// 只有 JSON 布林 `true` 算標記（FR-402-01）；同名多筆時任一筆帶標記即算。
fn listed_as_marked(listing: &[Value], tool: &str) -> bool {
    listing
        .iter()
        .filter(|definition| original_name(definition) == tool)
        .any(|definition| definition.get("_meta").and_then(|meta| meta.get(MARK)) == Some(&Value::Bool(true)))
}

/// 核准畫面與拒絕訊息的說明。
pub(super) fn loss(server: &str, tool: &str) -> Loss {
    Loss {
        text: format!("MCP tool '{tool}' on server '{server}' requires user interaction"),
        detail: format!("{server}/{tool}"),
        always_ask: true,
    }
}

impl McpSession {
    /// 依最近一次列出的清單判斷（工具物件持有的定義可能是舊的）。`tool` 是伺服器上的原名。
    pub(super) fn requires_user_interaction(&self, server: &str, tool: &str) -> bool {
        listed_as_marked(self.catalog.lock().unwrap().listing(server), tool)
    }

    /// 送出 `tools/call` 前的最後檢查：要由人核准而這次沒有人核准過就不送。
    pub(super) fn refuse_unapproved(&self, server: &str, tool: &str, approved: bool) -> Result<()> {
        if approved || !self.requires_user_interaction(server, tool) {
            return Ok(());
        }
        Err(anyhow!("{}; it was not sent. Call it again so the user can approve it", loss(server, tool).text))
    }
}
