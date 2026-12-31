//! 代理定義的 `mcpServers` 欄位：解析、信任與內嵌伺服器政策（REQ-332 第 2 段）。
//!
//! 只做解析與政策判斷，不啟動伺服器；專案層的信任判斷在 `files::register_into`。
//! 警告不印出設定內容（env、headers、args、網址可能含金鑰），只印來源、
//! 伺服器名稱與原因。

use crate::subagent::SubagentManager;
use crate::subagent::files::clean;
use oh_my_moda_config::denied_mcp::DeniedMcpServers;
use oh_my_moda_config::mcp::{McpConfig, McpServer, McpServerEntry};
use serde_json::Value;

/// 代理定義的 `mcpServers`。
#[derive(Debug, Clone, Default)]
pub struct AgentMcp {
    /// 以名稱引用主會話的伺服器；只用來在找不到時警告。
    pub refs: Vec<String>,
    /// 內嵌的伺服器，只給這個代理用。
    pub inline: McpConfig,
    /// 來自 `--agents`：`--strict-mcp-config` 不影響它。
    pub from_flag: bool,
    /// 會話是否為 `--restricted`（由 `gate` 填入）。
    pub restricted: bool,
    /// `--agents` 的解析警告；由 `gate` 取出並回傳。
    warnings: Vec<String>,
}

impl AgentMcp {
    /// `--agents` 中名為 `name` 的定義。
    pub fn from_flag(name: &str, def: &Value) -> Self {
        let Some(value) = def.get("mcpServers") else { return Self::default() };
        let (parsed, warnings) = parse(value, &format!("--agents 的代理 {name}"));
        Self { from_flag: true, warnings, ..parsed }
    }
}

/// 解析欄位；`origin` 是代理檔路徑或 `--agents`。無效的項目略過，每項一則警告（不含設定內容）。
pub fn parse(value: &Value, origin: &str) -> (AgentMcp, Vec<String>) {
    let mut out = AgentMcp::default();
    let mut warnings = Vec::new();
    let Value::Array(items) = value else {
        warnings.push(clean(&format!(
            "warning: {origin}: mcpServers 必須是陣列，已略過"
        )));
        return (out, warnings);
    };
    for item in items {
        match item {
            Value::String(name) => {
                out.refs.push(name.clone());
            }
            Value::Object(map) => {
                for (name, entry) in map {
                    let entry: McpServerEntry = match serde_json::from_value(entry.clone()) {
                        Ok(e) => e,
                        Err(_) => {
                            warnings.push(clean(&format!(
                                "warning: {origin}: 伺服器 '{name}' 設定無法解析，已略過"
                            )));
                            continue;
                        }
                    };
                    if entry.command.is_none() && entry.url.is_none() {
                        warnings.push(clean(&format!(
                            "warning: {origin}: 伺服器 '{name}' 既無 command 也無 url，已略過"
                        )));
                        continue;
                    }
                    let server = McpServer::inline(name, entry, origin);
                    out.inline.servers.insert(name.clone(), server);
                }
            }
            _ => {
                warnings.push(clean(&format!(
                    "warning: {origin}: mcpServers 元素型別不支援，已略過"
                )));
            }
        }
    }
    (out, warnings)
}

/// 會話對內嵌伺服器的限制。
pub struct Policy {
    pub strict: bool,
    pub bare: bool,
    pub restricted: bool,
    pub denied: Option<DeniedMcpServers>,
}

impl Policy {
    /// 不能啟動的原因；可以啟動時為 `None`。
    fn blocks(&self, name: &str, server: &McpServer, from_flag: bool) -> Option<&'static str> {
        if self.bare {
            return Some("--bare");
        }
        if self.strict && !from_flag {
            return Some("--strict-mcp-config");
        }
        match &self.denied {
            Some(denied) if denied.broken_files().is_empty() => denied.hide_and_log(name, server.expanded()).then_some("MCP 政策"),
            _ => Some("設定檔無法解析"),
        }
    }
}

/// 移除不能啟動的內嵌伺服器並回傳警告；在 `--agents` 與代理檔都登記之後呼叫一次。
pub fn gate(manager: &SubagentManager, policy: &Policy) -> Vec<String> {
    let mut warnings = Vec::new();
    let mut types = manager.list_agent_types();
    types.sort_by(|a, b| a.name.cmp(&b.name));
    for mut agent in types {
        warnings.append(&mut agent.mcp.warnings);
        warnings.append(&mut agent.hooks.warnings);
        let from_flag = agent.mcp.from_flag;
        agent.mcp.inline.servers.retain(|name, server| {
            let Some(reason) = policy.blocks(name, server, from_flag) else { return true };
            warnings.push(clean(&format!("warning: 代理 {} 的內嵌 MCP 伺服器 {name} 不會啟動：{reason}", agent.name)));
            false
        });
        agent.mcp.restricted = policy.restricted;
        manager.register_agent_type(agent);
    }
    warnings
}

#[cfg(test)]
mod tests;
