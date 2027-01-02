//! MCP servers of a session, offered to the model as individual
//! `mcp__<server>__<tool>` tools plus the two resource tools (REQ-287).
//!
//! - `naming`: names, collisions and the length limit
//! - `server_tool`: one tool of one server
//! - `result_limit`: size limits for tool results (REQ-294)
//! - `resources`: `ListMcpResourcesTool`／`ReadMcpResourceTool`
//! - `catalog`: discovering the servers' tools and following `list_changed`
//! - `events`: `McpEvents` 工具：列出已連線伺服器提供的事件（REQ-261，只做「列出」）
//! - `instructions`: the servers' usage instructions in the system prompt (REQ-314)
//!
//! [`McpSession`] is also the enforcement point for `--strict-mcp-config`
//! (REQ-052): only servers present in the resolved `--mcp-config` are ever
//! reachable; strict mode differs in the wording of the refusal.

mod approver;
mod catalog;
mod events;
mod instructions;
mod interaction;
mod naming;
mod resources;
mod result_limit;
mod server_tool;
mod startup;
mod subscriptions;

pub use startup::StartMode;
pub(crate) use instructions::{fill_section, SECTION_SLOT};

pub(crate) use approver::Approver;
pub use events::McpEventsTool;
pub use resources::{ListMcpResourcesTool, ReadMcpResourceTool};
pub use server_tool::McpServerTool;
pub use subscriptions::{Listed, Notice, SUBSCRIPTIONS};

use crate::Agent;
use crate::tool::Tool;
use anyhow::{anyhow, Result};
use catalog::Catalog;
use oh_my_moda_config::mcp::{McpConfig, McpServerEntry};
use oh_my_moda_config::mcp_events;
use oh_my_moda_config::mcp_names::{normalize, split_configured};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;

/// The MCP servers of one session and the tools they currently offer.
pub struct McpSession {
    settings: Arc<Settings>,
    /// Allow-list of MCP servers.
    config: McpConfig,
    /// Whether `--strict-mcp-config` was passed.
    strict: bool,
    /// Whether `--restricted` was passed (enforces `allowedCommands`).
    restricted: bool,
    /// `McpEvents` 工具可提供：互動會話且事件訂閱開關開啟（attach_mcp 設定，never after start）。
    offer_events: bool,
    pool: Arc<McpClientPool>,
    /// Shared with the background connection tasks (`startup`).
    catalog: Arc<Mutex<Catalog>>,
    /// 同一時間只有一個重新列出：`list_changed` 的旗標在列出完成前就已清除，其他呼叫要等結果。
    relisting: tokio::sync::Mutex<()>,
    /// One background task per server; aborted when the session is dropped.
    tasks: Mutex<Vec<JoinHandle<()>>>,
    /// Servers that are configured somewhere but refused for this session, with
    /// the reason (D-080: distinguish unapproved / disabled / denied from truly
    /// unconfigured when building the tool_result error).
    refusals: McpRefusals,
}

/// 伺服器已設定但不可用的原因，供 [`McpSession::check_server`] 給出精確的
/// tool_result 訊息（D-080：未核准／被停用／被政策拒絕／真的未設定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    /// 被 `deniedMcpServers` 政策拒絕。
    Denied,
    /// 被 `disabledMcpjsonServers` 停用。
    Disabled,
    /// 尚未核准（未列於 `enabledMcpjsonServers`，且非 `enableAllProjectMcpServers`）。
    Unapproved,
}

/// 已設定但被拒絕載入的伺服器：名稱 → 拒絕原因。
pub type McpRefusals = BTreeMap<String, RefusalReason>;

impl McpSession {
    /// Timeouts come from `MCP_TIMEOUT`／`MCP_TOOL_TIMEOUT`.
    pub fn new(
        settings: Arc<Settings>,
        config: McpConfig,
        strict: bool,
        restricted: bool,
        name_limit: usize,
        refusals: McpRefusals,
    ) -> Self {
        Self::with_timeouts(settings, config, strict, restricted, name_limit, McpTimeouts::from_env(), refusals)
    }

    pub fn with_timeouts(
        settings: Arc<Settings>,
        config: McpConfig,
        strict: bool,
        restricted: bool,
        name_limit: usize,
        timeouts: McpTimeouts,
        refusals: McpRefusals,
    ) -> Self {
        let pool = Arc::new(McpClientPool::new(config.clone(), timeouts));
        let catalog = Arc::new(Mutex::new(Catalog::new(name_limit)));
        let (tasks, relisting) = (Mutex::new(Vec::new()), Default::default());
        Self { settings, config, strict, restricted, offer_events: false, pool, catalog, relisting, tasks, refusals }
    }

    /// The configured entry of `name`, or why the server is refused.
    fn check_server(&self, name: &str) -> Result<&McpServerEntry> {
        self.config.get(name).ok_or_else(|| {
            match self.refusals.get(name) {
                Some(RefusalReason::Denied) => anyhow!(
                    "MCP server '{}' is blocked by policy (deniedMcpServers or allowedMcpServers): it is configured but not allowed to run",
                    name
                ),
                Some(RefusalReason::Disabled) => anyhow!(
                    "MCP server '{}' is disabled (disabledMcpServers or disabledMcpjsonServers): remove it from that list",
                    name
                ),
                Some(RefusalReason::Unapproved) => anyhow!(
                    "MCP server '{}' is not approved: start ommd interactively and approve it (`/mcp`), or list it in enabledMcpjsonServers / enableAllProjectMcpServers",
                    name
                ),
                None => {
                    if self.strict {
                        anyhow!(
                            "strict-mcp-config: MCP server '{}' is not allowed: it is not listed in --mcp-config \
                             (strict mode permits only servers explicitly present in --mcp-config)",
                            name
                        )
                    } else {
                        anyhow!("MCP server '{}' is not configured; pass --mcp-config <file> listing it to enable it", name)
                    }
                }
            }
        })
    }

    /// One line per server whose configuration refers to unset variables (REQ-299).
    pub fn missing_variable_warnings(&self) -> Vec<String> {
        let servers = self.config.servers.iter();
        servers.filter_map(|(name, s)| s.expanded().missing_warning(name, s.origin())).collect()
    }

    /// Whether restricted mode permits calling `tool` (its original name).
    fn command_allowed(&self, server: &str, tool: &str) -> bool {
        let allowed = self.config.get(server).map(|entry| entry.allowed_commands.as_slice()).unwrap_or_default();
        !self.restricted || allowed.is_empty() || allowed.iter().any(|c| c == tool)
    }

    /// `tools/call` with original names. `isError` results become errors.
    /// `approved`：使用者是否核准過這次呼叫。沒有的話，要由人核准的工具不送出（REQ-402）。
    async fn call(&self, server: &str, tool: &str, args: Value, approved: bool) -> Result<Value> {
        self.check_server(server)?;
        if !self.command_allowed(server, tool) {
            return Err(anyhow!("Command not allowed in restricted mode"));
        }
        // 標記可能在權限判定之後才改變（同一批前面的呼叫就能造成）。
        self.refresh().await;
        self.refuse_unapproved(server, tool, approved)?;
        let before_resend = |listed: Option<&[Value]>| {
            if let Some(tools) = listed {
                self.replace_listing(server, tools.to_vec());
            }
            self.refuse_unapproved(server, tool, approved)
        };
        let client = self.pool.client(server).await?;
        let result = client.call_tool_checked(tool, args, &before_resend).await?;
        server_tool::into_tool_result(server, tool, result)
    }

    /// Whether `name` (`mcp__<server>__<tool>`) names a tool of a configured server, connected or not.
    pub fn is_configured_tool_name(&self, name: &str) -> bool {
        split_configured(name, &self.config).is_some()
    }

    /// Whether `name` is `mcp__<server>` for a configured server (not necessarily connected).
    /// `normalize(伺服器名)` 與 `name` 尾段比對；`mcp__ses__ping` 不在此匹配。
    pub(crate) fn is_configured_server_prefix(&self, name: &str) -> bool {
        let Some(rest) = name.strip_prefix("mcp__") else { return false };
        let rest = rest.to_ascii_lowercase();
        self.config
            .server_names()
            .iter()
            .any(|server| normalize(server).to_ascii_lowercase() == rest)
    }

    /// 關閉所有伺服器連線行程（子代理結束、失敗、取消時呼叫）。
    pub(crate) async fn shutdown(&self) {
        self.pool.shutdown().await;
    }

    /// 設定中是否有此伺服器名稱（`normalize` 後比較）。
    pub(crate) fn has_server(&self, name: &str) -> bool {
        let norm = normalize(name);
        self.config
            .server_names()
            .iter()
            .any(|s| normalize(s) == norm)
    }

    /// 會話中來自已安裝外掛的伺服器：`(伺服器名稱，外掛名稱)`（REQ-333 M3）。
    pub(crate) fn plugin_servers(&self) -> Vec<(String, String)> {
        self.config
            .servers
            .iter()
            .filter_map(|(name, server)| server.plugin().map(|plugin| (name.clone(), plugin.to_string())))
            .collect()
    }

    /// Call the tool named by `--permission-prompt-tool`, given as the full
    /// name with either normalized or original server and tool names.
    pub async fn call_by_full_name(&self, name: &str, args: Value) -> Result<Value> {
        let (server, tool) =
            split_configured(name, &self.config).ok_or_else(|| anyhow!("no configured MCP server matches '{name}'"))?;
        let listed = self.catalog.lock().unwrap().original_names(server);
        let original = listed
            .iter()
            .find(|t| *t == tool)
            .or_else(|| listed.iter().find(|t| normalize(t) == normalize(tool)))
            .map_or(tool, String::as_str);
        self.call(server, original, args, false).await
    }
}

impl Agent {
    /// Start the session's MCP servers and offer their tools to the model.
    pub async fn attach_mcp(&mut self, mut session: McpSession, mode: StartMode) {
        // REQ-261 FR-261-04：互動會話（Background）且開關開啟時才提供 McpEvents；-p 與外掛命令不提供。
        session.offer_events = mode == StartMode::Background && mcp_events::enabled();
        let session = Arc::new(session);
        match mode {
            StartMode::Background => drop(session.start_all()),
            StartMode::Foreground { permission_tool } => session.start_and_wait(permission_tool.as_deref()).await,
        }
        session.offer_in(&mut self.tools);
        self.tool_filter.retain(&mut self.tools); // SA-035 P2
        self.mcp = Some(session);
    }
}

impl Drop for McpSession {
    /// Stop the background connection tasks so no server is left starting after the session ends (NFR-319-04).
    fn drop(&mut self) {
        for task in self.tasks.get_mut().unwrap().drain(..) {
            task.abort();
        }
    }
}
