//! `--agent` 選擇主會話代理，並套用其設定（系統提示、工具、模型）到主會話。
//! `-p` 與互動模式共用此模組（NFR-035-04）。
//! 對標 Claude Code：`--agent` 優先於設定 `agent`；代理名不存在時呼叫方須以 1 結束
//! 且不送任何模型請求；設定 `agent` 名稱不存在時靜默忽略（CC t21 / AC-035-12）。

use crate::agent::Agent;
use crate::subagent::{AgentType, SubagentManager};

/// 已解析的主會話代理，供 CLI 層（`-p` 與互動模式）套用到 `Agent` 上。
#[derive(Debug, Clone)]
pub struct SessionAgent {
    pub name: String,
    pub prompt: String,
    /// `Some(clean)` 時只提供這些工具；`None` 時保留預設工具。
    pub tools: Option<Vec<String>>,
    /// 從預設工具清單移除這些工具（與 `tools` 互斥使用，兩者皆給時以 `tools` 為準）。
    pub disallowed_tools: Option<Vec<String>>,
    /// 代理指定的模型；`--model` 優先於此欄位（OQ-3）。
    pub model: Option<String>,
    /// `--agents` 的 `initialPrompt`：作為第一個 user turn，前置於使用者 prompt。
    pub initial_prompt: Option<String>,
}

impl SessionAgent {
    fn from_agent_type(at: &AgentType) -> Self {
        SessionAgent {
            name: at.name.clone(),
            prompt: at.prompt.clone(),
            tools: if at.tools.is_empty() { None } else { Some(at.tools.clone()) },
            disallowed_tools: at.disallowed_tools.clone(),
            model: at.model.clone(),
            initial_prompt: at.initial_prompt.clone(),
        }
    }
}

/// 解析主會話代理：`--agent` 優先於設定 `agent`。
///
/// - `--agent` 指定的名稱不存在 → `Err(...)`（呼叫方以 1 結束，不送請求）。
/// - 設定 `agent` 指定的名稱不存在 → 靜默回 `Ok(None)`。
/// - 未指定 → `Ok(None)`（一般會話，不加任何代理區塊）。
pub fn resolve(
    cli_agent: &Option<String>,
    settings_agent: &Option<String>,
    subagent_manager: &SubagentManager,
) -> Result<Option<SessionAgent>, String> {
    if let Some(name) = cli_agent {
        let at = subagent_manager
            .get_agent_type(name)
            .ok_or_else(|| not_found(name, subagent_manager))?;
        return Ok(Some(SessionAgent::from_agent_type(&at)));
    }
    if let Some(name) = settings_agent {
        if let Some(at) = subagent_manager.get_agent_type(name) {
            return Ok(Some(SessionAgent::from_agent_type(&at)));
        }
        // 設定 `agent` 指定的名稱不存在：靜默忽略，以一般會話執行（CC t21 / AC-035-12）。
    }
    Ok(None)
}

fn not_found(name: &str, subagent_manager: &SubagentManager) -> String {
    let names = subagent_manager.agent_type_names();
    format!(
        "--agent '{}' not found. Available agents: {}",
        name,
        names.join(", ")
    )
}

/// 將已解析的主會話代理套用到 `Agent` 上（系統提示代理名、工具過濾）。
/// 呼叫前須已透過 [`resolve`] 確認代理存在。`-p` 與互動模式共用此函數（NFR-035-04）。
/// 系統提示的取代/保留由 `Agent::system_prompt_parts` 依 `default_agent_type` 決定。
pub fn apply_to_agent(agent: &mut Agent, sa: &SessionAgent) {
    agent.set_default_agent_type(Some(sa.name.clone()));
    // tools 有給時只保留清單內的工具；disallowedTools 從清單移除。
    // 兩者皆給時以 tools 為準（先 retain 再 remove，disallowed 再移除）。
    if let Some(tools) = &sa.tools {
        agent.tools.retain(|name, _| tools.contains(name));
    }
    if let Some(disallowed) = &sa.disallowed_tools {
        for d in disallowed {
            agent.tools.remove(d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subagent::builtin;

    fn mgr() -> SubagentManager {
        let settings = oh_my_moda_config::settings::Settings::default();
        SubagentManager::new(settings)
    }

    #[test]
    fn cli_agent_not_found_errors() {
        let m = mgr();
        let err = resolve(&Some("nosuch".into()), &None, &m).unwrap_err();
        assert!(err.contains("--agent 'nosuch' not found."), "{err}");
        assert!(err.contains("Available agents:"), "{err}");
    }

    #[test]
    fn settings_agent_missing_is_silent() {
        let m = mgr();
        assert!(resolve(&None, &Some("nosuch".into()), &m).unwrap().is_none());
    }

    #[test]
    fn cli_agent_wins_over_settings() {
        let m = mgr();
        let at = AgentType {
            name: "cli-agent".into(),
            description: "d".into(),
            prompt: "CLI-PROMPT".into(),
            tools: vec![],
            model: None,
            default_isolation: None,
            initial_prompt: None,
            disallowed_tools: None,
        };
        m.register_agent_type(at.clone());
        let sa = resolve(&Some("cli-agent".into()), &Some("settings-agent".into()), &m)
            .unwrap()
            .unwrap();
        assert_eq!(sa.name, "cli-agent");
        assert_eq!(sa.prompt, "CLI-PROMPT");
    }

    #[test]
    fn from_agent_type_empty_tools_is_none() {
        let at = AgentType {
            name: "x".into(),
            description: "d".into(),
            prompt: "p".into(),
            tools: vec![],
            model: None,
            default_isolation: None,
            initial_prompt: None,
            disallowed_tools: None,
        };
        let sa = SessionAgent::from_agent_type(&at);
        assert_eq!(sa.tools, None);
    }

    #[test]
    fn builtin_agent_types_registered() {
        let m = mgr();
        let names = m.agent_type_names();
        for expected in ["default", "explorer", "general-purpose", "plan"] {
            assert!(names.contains(&expected.to_string()), "{names:?}");
        }
    }
}
