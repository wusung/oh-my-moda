//! 外掛附的 MCP 伺服器併入會話（REQ-333 FR-333-05～10）：判定能否啟動，先告知再啟動。

mod notice;

use crate::commands::mcp::disabled_servers;
use crate::commands::plugin::hook_notice;
use crate::commands::plugin::state::load_registry;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::plugin::mcp::PluginMcp;
use oh_my_moda_agent::tool::mcp::{McpRefusals, RefusalReason};
use oh_my_moda_config::denied_mcp::DeniedMcpServers;
use oh_my_moda_config::mcp::{McpConfig, McpServer, PluginDirs};
use oh_my_moda_config::path_rules::Roots;
use oh_my_moda_config::printable::printable;
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Status {
    Start,
    Denied,
    Disabled,
    /// 與名稱所指的伺服器重複。
    Duplicate(String),
    Unavailable(String),
}

pub(crate) struct Row {
    pub name: String,
    pub plugin: String,
    pub registered: Option<String>,
    pub server: McpServer,
    pub status: Status,
}

/// 判定每個外掛伺服器能不能啟動；不建立目錄、不啟動。
pub(crate) fn rows(
    plugins: &[PluginMcp],
    others: &McpConfig,
    denied: &DeniedMcpServers,
    disabled: &BTreeSet<String>,
    project: &Path,
) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    // 被政策擋下的其他來源伺服器不會啟動，不可使外掛的伺服器被當成重複。
    let others: Vec<(&String, &McpServer)> =
        others.servers.iter().filter(|(name, s)| !denied.hide_and_log(name, s.expanded())).collect();
    for plugin in plugins {
        for declared in &plugin.servers {
            let text = |p: &Path| p.to_string_lossy().into_owned();
            let dirs = PluginDirs {
                plugin: plugin.plugin.clone(),
                root: text(&plugin.root),
                data: plugin.data_dir.as_deref().map(text).unwrap_or_default(),
                project: text(project),
            };
            let (name, server) = McpServer::from_plugin(&declared.key, declared.entry.clone(), &dirs, &declared.source);
            let status = if let Some(reason) = unavailable(plugin, &server) {
                Status::Unavailable(reason.to_string())
            } else if denied.hide_and_log(&name, server.expanded()) {
                Status::Denied
            } else if disabled.contains(&name) {
                Status::Disabled
            } else {
                let started = rows.iter().filter(|r| r.status == Status::Start).map(|r| (&r.name, &r.server));
                let same = others.iter().copied().chain(started).find(|(_, earlier)| server.duplicates(earlier));
                same.map_or(Status::Start, |(earlier, _)| Status::Duplicate(earlier.clone()))
            };
            let (plugin, registered) = (plugin.plugin.clone(), plugin.registered.clone());
            rows.push(Row { name, plugin, registered, server, status });
        }
    }
    rows
}

fn unavailable(plugin: &PluginMcp, server: &McpServer) -> Option<&'static str> {
    if plugin.root.to_str().is_none() || plugin.data_dir.as_deref().is_some_and(|d| d.to_str().is_none()) {
        Some("外掛或資料目錄的路徑不是 UTF-8")
    } else if server.expanded().command().is_some() && plugin.data_dir.is_none() {
        Some("沒有家目錄，無法建立資料目錄")
    } else {
        None
    }
}

/// 併入會話；由 `register_mcp_tools` 呼叫。步驟順序不可調換：先告知並寫回，之後伺服器才會啟動。
pub(crate) fn join(agent: &Agent, strict: bool, config: &mut McpConfig, refusals: &mut McpRefusals) {
    let cwd = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let disabled = disabled_servers(&cwd);
    config.servers.retain(|name, _| {
        let off = disabled.contains(name);
        if off {
            refusals.insert(name.clone(), RefusalReason::Disabled);
        }
        !off
    });
    let plugins = agent.plugin_mcp();
    if strict || agent.bare || plugins.is_empty() {
        return;
    }
    // 設定檔損毀時禁止規則不完整，不啟動（警告已由讀取 MCP 設定時印過）。
    let Some(denied) = DeniedMcpServers::load().ok().filter(|d| d.broken_files().is_empty()) else { return };
    let project = Roots::current(&cwd, None).start;
    let rows = rows(&plugins, config, &denied, &disabled, &project);
    for row in &rows {
        match &row.status {
            Status::Start => {}
            Status::Denied => drop(refusals.insert(row.name.clone(), RefusalReason::Denied)),
            Status::Disabled => drop(refusals.insert(row.name.clone(), RefusalReason::Disabled)),
            Status::Duplicate(of) => {
                oh_my_moda_config::debug::log("mcp", format!("{} skipped: same server as {of}", printable(&row.name)));
            }
            Status::Unavailable(reason) => eprintln!("Warning: MCP 伺服器 '{}' 沒有啟動：{reason}", printable(&row.name)),
        }
    }
    notify(&rows);
    for row in rows.into_iter().filter(|r| r.status == Status::Start) {
        if create_data_dir(&row) {
            config.servers.insert(row.name, row.server);
        }
    }
}

/// 尚未告知的已安裝外掛：列出將啟動的伺服器並寫回登錄檔。寫回失敗不影響會話，下次再告知。
fn notify(rows: &[Row]) {
    let Ok(registry) = load_registry() else { return };
    let mut notified = Vec::new();
    for plugin in registry.plugins.iter().filter(|p| p.mcp_notified.is_none()) {
        let own: Vec<&Row> = rows
            .iter()
            .filter(|r| r.status == Status::Start && r.registered.as_deref() == Some(plugin.name.as_str()))
            .collect();
        if let Some(first) = own.first() {
            eprintln!("{}", notice::lines(&first.plugin, &plugin.name, &own));
            notified.push(plugin.name.clone());
        }
    }
    if !notified.is_empty() {
        let _ = hook_notice::mark_notified(&notified, "mcp_notified");
    }
}

/// 本機伺服器啟動前建立外掛的資料目錄；失敗時警告並回傳 `false`。
fn create_data_dir(row: &Row) -> bool {
    let env = row.server.expanded().env();
    let Some(dir) = env.get("CLAUDE_PLUGIN_DATA").filter(|d| !d.is_empty()) else { return true };
    match oh_my_moda_hooks::create_data_dir(Path::new(dir)) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("Warning: MCP 伺服器 '{}' 沒有啟動：無法建立資料目錄：{e}", printable(&row.name));
            false
        }
    }
}

#[cfg(test)]
mod tests;
