//! What the session's servers currently offer: discovery at start
//! (NFR-287-02), one server at a time as each connects (REQ-319 FR-319-18), and
//! refresh after `list_changed` (FR-287-11).

use super::naming::{assign, original_name, NamedTool};
use super::{ListMcpResourcesTool, McpEventsTool, McpServerTool, McpSession, ReadMcpResourceTool};
use crate::tool::Tool;
use oh_my_moda_config::debug;
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use oh_my_moda_mcp::McpClientPool;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex};

pub(super) struct Catalog {
    /// Connected servers and their last successful `tools/list`.
    servers: BTreeMap<String, Vec<Value>>,
    tools: Vec<NamedTool>,
    /// What the servers sent as `instructions` when they connected (first connection wins).
    pub(super) instructions: BTreeMap<String, String>,
    /// Connected servers and their last successful `prompts/list` (empty when the
    /// server does not offer prompts or has not connected yet).
    pub(super) prompts: BTreeMap<String, Vec<Value>>,
    /// 已連線並宣告事件擴充的伺服器（REQ-261 FR-261-04）。
    pub(super) events: BTreeSet<String>,
    /// Naming problems already reported in this session.
    reported: HashSet<String>,
    /// Longest tool name the model endpoint accepts.
    name_limit: usize,
}

impl Catalog {
    pub(super) fn new(name_limit: usize) -> Self {
        Self {
            servers: BTreeMap::new(),
            tools: Vec::new(),
            instructions: BTreeMap::new(),
            prompts: BTreeMap::new(),
            events: BTreeSet::new(),
            reported: HashSet::new(),
            name_limit,
        }
    }

    /// Original tool names listed by `server`.
    pub(super) fn original_names(&self, server: &str) -> Vec<String> {
        self.servers.get(server).into_iter().flatten().map(|d| original_name(d).to_string()).collect()
    }

    /// Last successful `tools/list` of `server`; empty when not connected.
    pub(super) fn listing(&self, server: &str) -> &[Value] {
        self.servers.get(server).map_or(&[], Vec::as_slice)
    }

    /// Original prompt names listed by `server`; empty when not connected.
    pub(super) fn original_prompt_names(&self, server: &str) -> Vec<String> {
        self.prompts.get(server).into_iter().flatten().map(|d| original_name(d).to_string()).collect()
    }

    /// Last successful `prompts/list` of `server`; empty when not connected.
    pub(super) fn prompt_listing(&self, server: &str) -> &[Value] {
        self.prompts.get(server).map_or(&[], Vec::as_slice)
    }

    /// Set the listing of one server and recompute the names. Names come from
    /// the whole map in name order, so the result does not depend on which
    /// server answered first. Returns the naming problems seen for the first
    /// time; the caller prints them after releasing the lock.
    pub(super) fn set_server(&mut self, name: &str, tools: Vec<Value>) -> Vec<String> {
        self.servers.insert(name.to_string(), tools);
        let (named, problems) = assign(&self.servers, self.name_limit);
        self.tools = named;
        problems.into_iter().filter(|problem| self.reported.insert(problem.clone())).collect()
    }

    /// Set the prompts of one server. Returns the naming problems seen for the
    /// first time; the caller prints them after releasing the lock.
    pub(super) fn set_prompts(&mut self, name: &str, prompts: Vec<Value>) -> Vec<String> {
        self.prompts.insert(name.to_string(), prompts);
        Vec::new()
    }

    /// Connected server names (servers with a successful `tools/list`).
    pub(super) fn connected(&self) -> Vec<String> {
        self.servers.keys().cloned().collect()
    }

    /// Whether `prompts/list` has been attempted for `server` (connected or
    /// failed). Used to wait for a server before deciding whether a prompt
    /// command exists (FR-314-13).
    pub(super) fn prompts_loaded(&self, server: &str) -> bool {
        self.prompts.contains_key(server)
    }
}

/// One line on stderr, also written to the `--debug` log. Never called while the catalog lock is held.
pub(super) fn report(message: &str) {
    debug::log("mcp", message);
    oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: {message}"));
}

/// Print the problems returned by [`Catalog::set_server`].
fn report_all(problems: Vec<String>) {
    problems.iter().for_each(|problem| report(problem));
}

impl McpSession {
    /// Connect one server, list its tools and add it to the catalog. Runs in
    /// a background task per server (REQ-319 FR-319-18).
    pub(super) async fn connect_one(pool: &McpClientPool, catalog: &Mutex<Catalog>, name: &str) {
        let client = match pool.client(name).await {
            Ok(client) => client,
            // 結束時由 ommd 停掉的伺服器不算失敗。
            Err(_) if oh_my_moda_mcp::is_exiting() => return,
            Err(e) => return report(&format!("MCP server '{name}' failed to start: {e:#}")),
        };
        let tools = match client.list_tools_with_retry().await {
            Ok(tools) => tools,
            Err(_) if oh_my_moda_mcp::is_exiting() => return,
            Err(e) => {
                report(&format!("MCP server '{name}' tools/list failed: {e:#}"));
                Vec::new()
            }
        };
        let instructions = client.instructions().filter(|_| !client.is_closed()).map(str::to_string);
        // `prompts/list` only for servers that declare the `prompts` capability (FR-314-06).
        let prompts = if client.offers_prompts() {
            match client.list_prompts().await {
                Ok(p) => p,
                Err(e) => {
                    report(&format!("MCP server '{name}' prompts/list failed: {e:#}"));
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };
        let instructions = client.instructions().filter(|_| !client.is_closed()).map(str::to_string);
        // 第一次連上時的 instructions 為準；寫一次除錯紀錄（只有長度，不寫內容）。
        let (problems, first_length) = {
            let mut catalog = catalog.lock().unwrap();
            let first_length = match instructions {
                Some(text) if !catalog.instructions.contains_key(name) => {
                    let length = text.chars().count();
                    catalog.instructions.insert(name.to_string(), text);
                    Some(length)
                }
                _ => None,
            };
            if !prompts.is_empty() {
                debug::log("mcp", format!("MCP server {name:?} prompts: {}", prompts.len()));
            }
            let problems = catalog.set_server(name, tools);
            catalog.set_prompts(name, prompts);
            // REQ-261 FR-261-01：伺服器宣告事件擴充時登記，供 McpEvents 工具判斷。
            if client.offers_events() {
                catalog.events.insert(name.to_string());
            }
            (problems, first_length)
        };
        if let Some(length) = first_length {
            debug::log("mcp", format!("MCP server {name:?} instructions: {length} characters"));
        }
        report_all(problems);
    }

    /// List the tools of servers that sent `list_changed` again; a server
    /// whose request fails keeps its previous tools. Returns whether any
    /// list was replaced. Only connected servers are asked: a server that is
    /// still connecting is never waited for (REQ-319 FR-319-18).
    /// Re-list tools and/or prompts of servers that sent `list_changed`. A
    /// server whose request fails keeps its previous list. Only connected
    /// servers are asked (REQ-319 FR-319-18).
    pub async fn refresh(&self) -> bool {
        let _one_at_a_time = self.relisting.lock().await;
        let relisted = futures::future::join_all(self.connected_servers().into_iter().map(|name| async move {
            let client = self.pool.client(&name).await.ok()?;
            let tools_changed = client.take_tools_changed();
            let prompts_changed = client.take_prompts_changed();
            if !tools_changed && !prompts_changed {
                return None;
            }
            let (tools, prompts) = futures::future::join(
                async { tools_changed.then_some(client.list_tools().await).transpose() },
                async { prompts_changed.then_some(client.list_prompts().await).transpose() },
            ).await;
            Some((name, tools, prompts))
        }))
        .await;
        let mut replaced = false;
        for (name, tools, prompts) in relisted.into_iter().flatten() {
            if let Ok(Some(tools)) = tools {
                self.replace_listing(&name, tools);
                replaced = true;
            } else if let Err(e) = tools {
                report(&format!("MCP server '{name}' tools/list failed, keeping its previous tools: {e:#}"));
            }
            if let Ok(Some(prompts)) = prompts {
                self.replace_prompts(&name, prompts);
                replaced = true;
            } else if let Err(e) = prompts {
                report(&format!("MCP server '{name}' prompts/list failed, keeping its previous prompts: {e:#}"));
            }
        }
        replaced
    }

    /// Update the prompts of one server and recompute prompt names; print new
    /// naming problems after releasing the lock.
    pub(super) fn replace_prompts(&self, server: &str, prompts: Vec<Value>) {
        let problems = self.catalog.lock().unwrap().set_prompts(server, prompts);
        report_all(problems);
    }

    /// 鎖內只更新這一台並重算名稱，不覆蓋其他伺服器的結果；列印在釋放鎖之後。
    pub(super) fn replace_listing(&self, server: &str, tools: Vec<Value>) {
        let problems = self.catalog.lock().unwrap().set_server(server, tools);
        report_all(problems);
    }

    pub(super) fn connected_servers(&self) -> Vec<String> {
        self.catalog.lock().unwrap().connected()
    }

    /// Only `McpServerTool`s (apply `command_allowed` and `builtin_fully_denied`,
    /// no resource or event tools). Shared by `tools()` and subagent inline MCP.
    pub(crate) fn server_tools(self: &Arc<Self>) -> Vec<Arc<dyn Tool>> {
        let catalog = self.catalog.lock().unwrap();
        catalog
            .tools
            .iter()
            .filter(|t| self.command_allowed(&t.server, t.original()))
            .map(|t| Arc::new(McpServerTool::new(self.clone(), t.clone())) as Arc<dyn Tool>)
            .filter(|t| !builtin_fully_denied(&self.settings, &t.name()))
            .collect()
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
            // REQ-261 FR-261-04：互動會話、開關開啟、至少一台伺服器提供事件、`--tools` 列在清單內時才提供。
            if self.offer_events && !catalog.events.is_empty() && self.builtin_listed("McpEvents") {
                tools.push(Arc::new(McpEventsTool(self.clone())));
            }
        }
        drop(catalog);
        tools.retain(|t| !builtin_fully_denied(&self.settings, &t.name()));
        tools.extend(self.server_tools());
        self.withhold_prompt_tool(&mut tools); // D-440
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
