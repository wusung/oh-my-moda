//! 代理定義的 `mcpServers` 欄位：解析、信任與內嵌伺服器政策（REQ-332 第 2 段）。
//!
//! 只做解析、信任與政策判斷，不啟動伺服器（啟動留到第 3 個 commit）。
//! 警告不印出設定內容（env、headers、args、網址可能含金鑰），只印來源、
//! 伺服器名稱與原因。

use crate::subagent::{AgentType, SubagentManager};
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

/// 移除不能啟動的內嵌伺服器並回傳警告；在 `--agents` 與代理檔都登記之後呼叫一次。
/// 寫回後不會改變 `is_builtin` 等其他欄位。
pub fn gate(manager: &SubagentManager, policy: &Policy) -> Vec<String> {
    let mut warnings = Vec::new();
    let types = manager.list_agent_types();
    for mut at in types {
        if at.mcp.inline.servers.is_empty() {
            continue;
        }
        let names: Vec<String> = at.mcp.inline.servers.keys().cloned().collect();
        for name in names {
            let reason: Option<&str> = if policy.bare {
                Some("--bare")
            } else if policy.strict && !at.mcp.from_flag {
                Some("--strict-mcp-config")
            } else if policy.denied.is_none() {
                Some("設定檔無法解析")
            } else if !policy.denied.as_ref().unwrap().broken_files().is_empty() {
                Some("設定檔無法解析")
            } else if policy
                .denied
                .as_ref()
                .unwrap()
                .hide_and_log(&name, at.mcp.inline.servers.get(&name).unwrap().expanded())
            {
                Some("MCP 政策")
            } else {
                None
            };
            if let Some(r) = reason {
                at.mcp.inline.servers.remove(&name);
                warnings.push(clean(&format!(
                    "warning: 代理 '{}' 的內嵌 MCP 伺服器 '{}' 已移除：{}",
                    at.name, name, r
                )));
            }
        }
        at.mcp.restricted = policy.restricted;
        manager.register_agent_type(at);
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subagent::{AgentType, SubagentManager};
    use oh_my_moda_config::denied_mcp::DeniedMcpServers;
    use oh_my_moda_config::mcp::McpServerEntry;
    use oh_my_moda_config::settings::Settings;

    fn at_with_inline(name: &str, inline_name: &str, from_flag: bool) -> AgentType {
        let mut at = AgentType {
            name: name.to_string(),
            description: "d".into(),
            prompt: "p".into(),
            tools: vec![],
            model: None,
            default_isolation: None,
            initial_prompt: None,
            disallowed_tools: None,
            is_builtin: false,
            from_repo: false,
            mcp: Default::default(),
            effort: None,
            max_turns: None,
            permission_mode: None,
            skills: Default::default(),
            instructions: Default::default(),
        };
        let entry = McpServerEntry { kind: None, legacy_kind: None, command: Some("npx".to_string()), args: vec![], env: Default::default(), url: None, headers: Default::default(), allowed_commands: vec![], timeout: None };
        let server = McpServer::inline(inline_name, entry, "test");
        at.mcp.inline.servers.insert(inline_name.to_string(), server);
        at.mcp.from_flag = from_flag;
        at
    }

    fn mgr() -> SubagentManager {
        SubagentManager::new(Settings::default())
    }

    #[test]
    fn gate_bare_removes_all_inline() {
        let m = mgr();
        let at = at_with_inline("fs", "fs", false);
        m.register_agent_type(at);
        let policy = Policy { strict: false, bare: true, restricted: false, denied: None };
        let w = gate(&m, &policy);
        assert_eq!(w.len(), 1);
        let got = m.list_agent_types().into_iter().find(|t| t.name == "fs").unwrap();
        assert!(got.mcp.inline.servers.is_empty());
        assert!(!got.mcp.restricted);
    }

    #[test]
    fn gate_strict_removes_non_flag_inline() {
        let m = mgr();
        m.register_agent_type(at_with_inline("fs", "fs", false));
        let policy = Policy { strict: true, bare: false, restricted: false, denied: None };
        let _ = gate(&m, &policy);
        let got = m.list_agent_types().into_iter().find(|t| t.name == "fs").unwrap();
        assert!(got.mcp.inline.servers.is_empty());
    }

    #[test]
    fn gate_strict_keeps_flag_inline() {
        let m = mgr();
        m.register_agent_type(at_with_inline("fs", "fs", true));
        let policy = Policy { strict: true, bare: false, restricted: false, denied: Some(DeniedMcpServers::default()) };
        let w = gate(&m, &policy);
        assert!(w.is_empty(), "{w:?}");
        let got = m.list_agent_types().into_iter().find(|t| t.name == "fs").unwrap();
        assert_eq!(got.mcp.inline.servers.len(), 1);
    }

    #[test]
    fn gate_plain_keeps_inline_and_fills_restricted() {
        let m = mgr();
        m.register_agent_type(at_with_inline("fs", "fs", false));
        let policy = Policy { strict: false, bare: false, restricted: true, denied: Some(DeniedMcpServers::default()) };
        let _ = gate(&m, &policy);
        let got = m.list_agent_types().into_iter().find(|t| t.name == "fs").unwrap();
        assert_eq!(got.mcp.inline.servers.len(), 1);
        assert!(got.mcp.restricted);
    }

    #[test]
    fn gate_skips_agent_without_inline() {
        let m = mgr();
        let mut at = at_with_inline("plain", "x", false);
        at.mcp.inline.servers.clear();
        m.register_agent_type(at);
        let policy = Policy { strict: true, bare: false, restricted: false, denied: None };
        let w = gate(&m, &policy);
        assert!(w.is_empty(), "{w:?}");
    }
}

