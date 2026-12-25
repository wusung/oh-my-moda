//! What the session's servers currently offer: parallel discovery at start
//! (NFR-287-02) and refresh after `list_changed` (FR-287-11).

use super::naming::{assign, original_name, NamedTool};
use super::{ListMcpResourcesTool, McpServerTool, McpSession, ReadMcpResourceTool};
use crate::tool::Tool;
use oh_my_moda_config::debug;
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Catalog {
    /// Connected servers and their last successful `tools/list`.
    servers: BTreeMap<String, Vec<Value>>,
    tools: Vec<NamedTool>,
    /// What the servers connected by `discover` sent as `instructions`.
    pub(super) instructions: BTreeMap<String, String>,
    /// Naming problems already reported in this session.
    reported: HashSet<String>,
}

impl Catalog {
    /// Original tool names listed by `server`.
    pub(super) fn original_names(&self, server: &str) -> Vec<String> {
        self.servers.get(server).into_iter().flatten().map(|d| original_name(d).to_string()).collect()
    }
}

/// One line on stderr, also written to the `--debug` log.
fn report(message: &str) {
    debug::log("mcp", message);
    oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: {message}"));
}

impl McpSession {
    /// Start every configured server in parallel and list its tools. A server
    /// that fails is reported and offers no tools. Results are applied in
    /// server-name order, whichever server answers first.
    pub async fn discover(&self) {
        let names = self.config.server_names();
        let started = futures::future::join_all(names.iter().map(|name| async move {
            let client = self.pool.client(name).await.map_err(|e| format!("failed to start: {e:#}"))?;
            let tools = client.list_tools().await;
            let instructions = client.instructions().filter(|_| !client.is_closed()).map(str::to_string);
            Ok::<_, String>((tools, instructions))
        }))
        .await;
        let mut servers = BTreeMap::new();
        let mut instructions = BTreeMap::new();
        for (name, outcome) in names.into_iter().zip(started) {
            let outcome = outcome.map(|(tools, text)| {
                instructions.extend(text.map(|text| (name.to_string(), text)));
                tools
            });
            let tools = match outcome {
                Ok(Ok(tools)) => tools,
                Ok(Err(e)) => {
                    report(&format!("MCP server '{name}' tools/list failed: {e:#}"));
                    Vec::new()
                }
                Err(e) => {
                    report(&format!("MCP server '{name}' {e}"));
                    continue;
                }
            };
            servers.insert(name.to_string(), tools);
        }
        self.catalog.lock().unwrap().instructions = instructions;
        self.apply(servers);
    }

    /// List the tools of servers that sent `list_changed` again; a server
    /// whose request fails keeps its previous tools. Returns whether any
    /// list was replaced.
    pub async fn refresh(&self) -> bool {
        let relisted = futures::future::join_all(self.connected_servers().into_iter().map(|name| async move {
            let client = self.pool.client(&name).await.ok()?;
            if !client.take_tools_changed() {
                return None;
            }
            let tools = client.list_tools().await;
            Some((name, tools))
        }))
        .await;
        let mut servers = self.catalog.lock().unwrap().servers.clone();
        let mut replaced = false;
        for (name, tools) in relisted.into_iter().flatten() {
            match tools {
                Ok(tools) => {
                    servers.insert(name, tools);
                    replaced = true;
                }
                Err(e) => report(&format!("MCP server '{name}' tools/list failed, keeping its previous tools: {e:#}")),
            }
        }
        if replaced {
            self.apply(servers);
        }
        replaced
    }

    fn apply(&self, servers: BTreeMap<String, Vec<Value>>) {
        let (tools, problems) = assign(&servers, self.name_limit);
        let mut catalog = self.catalog.lock().unwrap();
        for problem in problems {
            if catalog.reported.insert(problem.clone()) {
                report(&problem);
            }
        }
        catalog.servers = servers;
        catalog.tools = tools;
    }

    pub(super) fn connected_servers(&self) -> Vec<String> {
        self.catalog.lock().unwrap().servers.keys().cloned().collect()
    }

    /// The tools to offer now, without those removed by deny rules or by
    /// restricted mode. The resource tools need at least one connected server.
    pub fn tools(self: &Arc<Self>) -> Vec<Arc<dyn Tool>> {
        let catalog = self.catalog.lock().unwrap();
        let mut tools: Vec<Arc<dyn Tool>> = Vec::new();
        if !catalog.servers.is_empty() {
            // REQ-016 FR-016-05：資源工具是內建工具，`--tools` 有清單時只在名單內才提供。
            if self.builtin_listed("ListMcpResourcesTool") {
                tools.push(Arc::new(ListMcpResourcesTool(self.clone())));
            }
            if self.builtin_listed("ReadMcpResourceTool") {
                tools.push(Arc::new(ReadMcpResourceTool(self.clone())));
            }
        }
        for tool in catalog.tools.iter().filter(|t| self.command_allowed(&t.server, t.original())) {
            tools.push(Arc::new(McpServerTool::new(self.clone(), tool.clone())));
        }
        tools.retain(|t| !builtin_fully_denied(&self.settings, &t.name()));
        tools
    }

    /// `--tools`（或設定檔 `tools`）是否把內建工具 `name` 列入：沒有清單（預設集合）即列入。
    fn builtin_listed(&self, name: &str) -> bool {
        use oh_my_moda_config::tool_names::canonical;
        self.settings.tools.as_ref().is_none_or(|list| list.iter().any(|t| canonical(t) == canonical(name)))
    }

    /// Replace the MCP server tools in `offered` with the current ones.
    pub fn offer_in(self: &Arc<Self>, offered: &mut HashMap<String, Arc<dyn Tool>>) {
        offered.retain(|_, tool| !tool.as_any().is::<McpServerTool>());
        offered.extend(self.tools().into_iter().map(|t| (t.name(), t)));
    }
}
