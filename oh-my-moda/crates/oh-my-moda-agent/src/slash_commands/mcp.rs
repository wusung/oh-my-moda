//! `/mcp`：MCP 伺服器狀態摘要（REQ-066 / REQ-122）。
//!
//! 詳細的伺服器頁面與「Server message」請透過 `ommd mcp get <名稱>` 查看。

use crate::agent::Agent;

const SUMMARY: &str = "MCP 伺服器：\n\
    透過 `ommd mcp get <名稱>` 檢視單一伺服器的連線狀態與 Server message；\n\
    透過 `ommd mcp list` 列出已設定的 MCP 伺服器。\n";

/// 摘要，加上本次會話缺少環境變數的伺服器（REQ-299 FR-299-09）。
pub fn handle(agent: &Agent) -> String {
    let warnings = agent.mcp.iter().flat_map(|session| session.missing_variable_warnings());
    let mut out = warnings.fold(SUMMARY.to_string(), |text, warning| format!("{text}警告：{warning}\n"));
    if let Some(session) = &agent.mcp {
        for (name, plugin) in session.plugin_servers() {
            out.push_str(&format!("  {name}（外掛 {plugin}）\n"));
        }
    }
    out
}
