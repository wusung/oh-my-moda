use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use rand::Rng;
use uuid::Uuid;
use anyhow::{Result, Error};
use crate::subagent::agent_hooks::AgentHooks;
use crate::subagent::mcp_servers::AgentMcp;
use crate::subagent::startup::Instructions;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use std::path::PathBuf;
use std::fs::OpenOptions;
use std::io::Write;

mod active;
pub(crate) mod builtin;
pub mod agent_hooks;
pub mod definitions;
pub mod files;
pub mod mcp_servers;
pub(crate) mod mcp_run;
pub(crate) mod agent_mode;
pub(crate) mod output_scan;
pub(crate) mod param_deny;
pub(crate) mod preload;
pub mod session_agent;
pub mod startup;
pub(crate) mod tool_filter;
pub(crate) mod transcript;
pub use builtin::{builtin_agent_types, DEFAULT_SUBAGENT_TYPE};

/// Represents the isolation mode for a subagent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IsolationMode {
    /// No isolation - shares the same working directory and git state.
    None,
    /// Worktree isolation - uses a git worktree for isolation.
    Worktree,
    /// Remote isolation - runs in a remote environment.
    Remote,
}

/// Represents an agent type that can be instantiated as a subagent.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentType {
    /// Unique name of the agent type.
    pub name: String,
    /// Description of what this agent type does.
    pub description: String,
    /// System prompt for this agent type.
    pub prompt: String,
    /// List of tool names available to this agent type. Empty means all tools.
    #[serde(default)]
    pub tools: Vec<String>,
    /// 由 `--agents` 定義的 `model`。子代理以此類型執行時使用此模型；
    /// `--agent` 作為主會話代理時，`--model` 優先於此欄位（OQ-3）。
    /// `None` 時沿用父 agent／主會話模型。仍須通過
    /// availableModels／deniedModels（REQ-175 FR-175-11），不套用
    /// validate_args 的 sonnet／opus／haiku／fable 白名單。
    #[serde(default)]
    pub model: Option<String>,
    /// Default isolation mode for this agent type.
    #[serde(default)]
    pub default_isolation: Option<IsolationMode>,
    /// `--agents` 定義的 `initialPrompt`：`--agent` 作為主會話代理時，
    /// 作為第一個 user turn，前置於使用者 prompt（`<initialPrompt>\n\n<prompt>`）。
    #[serde(default)]
    pub initial_prompt: Option<String>,
    /// `--agents` 定義的 `disallowedTools`：`--agent` 作為主會話代理時，
    /// 從預設工具清單移除這些工具。
    #[serde(default)]
    pub disallowed_tools: Option<Vec<String>>,
    /// 代理檔（REQ-332）與 `--agents` 的 `effort`：解析驗證後保存，目前不套用到模型請求（AC-332-06 未達）。
    /// `serde(skip)`：舊格式（陣列）以 serde 反序列化時忽略此欄，避免 `"effort": 5` 之類的值讓載入失敗。
    #[serde(skip)]
    pub effort: Option<String>,
    /// 代理檔與 `--agents` 的 `maxTurns`：子代理的回合上限，與既有上限取較小者；不影響以 `--agent` 執行的主會話。
    #[serde(skip)]
    pub max_turns: Option<u32>,
    /// 代理檔（REQ-332）與 `--agents` 的 `permissionMode`：解析驗證後保存，套用到子代理執行時的權限模式。
    /// `bypassPermissions` 一律轉為 `None`（不可越過主會話）；無效值回 `None` 並警告（不影響載入）。
    /// `#[serde(skip)]`：舊格式與不認得的值不讓載入失敗。
    #[serde(skip)]
    pub permission_mode: Option<PermissionMode>,
    /// 代理檔（REQ-332）的 `skills`：子代理啟動前預先載入的技能全文。
    /// `#[serde(skip)]`：`--agents` JSON 不收此欄，`subagent/files/parse.rs` 從 frontmatter 另行解析。
    #[serde(skip)]
    pub skills: Vec<String>,
    /// 子代理載入哪些指示檔（REQ-332 FR-332-16）。
    /// `#[serde(skip)]`：`--agents` JSON 不收此欄；`omitClaudeMd: true` → `ManagedOnly`，managed 目錄的代理 → `None`。
    #[serde(skip)]
    pub instructions: Instructions,
    /// 內建代理標記（不參與反序列化）。內建代理作為主會話時只限制工具，
    /// 不改系統提示與模型；以 `--agents` 覆寫同名內建代理時標記為否。
    #[serde(skip)]
    pub is_builtin: bool,
    /// 由 repo 內的代理檔定義（專案層，含 `--add-dir`）；`model` 不能更換供應商（FR-323-09）。
    #[serde(skip)]
    pub from_repo: bool,
    /// 代理定義的 `mcpServers`（FR-332-13、14）。
    #[serde(skip)]
    pub mcp: AgentMcp,
    /// 代理定義的 `hooks`（SA-392：FR-332-20、21）。`Stop` 不會被保留。
    #[serde(skip)]
    pub hooks: AgentHooks,
}

/// Status of a subagent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubAgentStatus {
    /// Subagent is idle and ready to process messages.
    Idle,
    /// Subagent is currently processing a task.
    Running,
    /// Subagent has been terminated.
    Terminated,
}

impl std::fmt::Display for SubAgentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubAgentStatus::Idle => write!(f, "idle"),
            SubAgentStatus::Running => write!(f, "running"),
            SubAgentStatus::Terminated => write!(f, "terminated"),
        }
    }
}

/// Target for forwarding subagent output.
#[derive(Debug, Clone)]
pub enum ForwardTarget {
    /// Forward to stdout (main session)
    Stdout,
    /// Forward to a file
    File(PathBuf),
    /// Forward to another subagent
    Subagent(Uuid),
    /// Forward to a subagent type with prompt and metadata
    AgentType {
        agent_type: String,
        prompt: String,
        task_id: Option<String>,
        metadata: Option<serde_json::Value>,
    },
}

/// Represents a running subagent instance.
#[derive(Debug, Clone)]
pub struct SubAgent {
    /// Unique identifier for the subagent.
    pub id: Uuid,
    /// Type of agent this subagent is.
    pub agent_type: String,
    /// Isolation mode for this subagent.
    pub isolation: IsolationMode,
    /// Current status of the subagent.
    pub status: SubAgentStatus,
}

/// Manages the lifecycle of subagents and agent types.
///
/// All shared state lives behind `Arc<Mutex<_>>` so that clones share the same
/// underlying store; this lets tools registered with an `Arc<SubagentManager>`
/// observe and mutate the same registry the owning agent sees.
#[derive(Clone)]
pub struct SubagentManager {
    /// Registered agent types.
    agent_types: Arc<Mutex<HashMap<String, AgentType>>>,
    /// Running subagents (including terminated ones, kept for status queries).
    subagents: Arc<Mutex<HashMap<Uuid, SubAgent>>>,
    /// Messages queued for delivery to subagents.
    message_queues: Arc<Mutex<HashMap<Uuid, Vec<String>>>>,
    /// Messages received by each subagent (delivery history).
    received_messages: Arc<Mutex<HashMap<Uuid, Vec<String>>>>,
    /// Messages processed by each subagent.
    processed_messages: Arc<Mutex<HashMap<Uuid, Vec<String>>>>,
    /// Agents whose run has ended (see `active.rs`).
    finished: Arc<Mutex<HashSet<Uuid>>>,
    /// Forwarding targets for subagent output.
    forward_targets: Arc<Mutex<HashMap<Uuid, ForwardTarget>>>,
    /// Application settings (kept for parity with construction call sites).
    #[allow(dead_code)]
    settings: Settings,
}

impl SubagentManager {
    /// Create a new SubagentManager.
    pub fn new(settings: Settings) -> Self {
        let manager = Self {
            agent_types: Arc::new(Mutex::new(HashMap::new())),
            subagents: Arc::new(Mutex::new(HashMap::new())),
            message_queues: Arc::new(Mutex::new(HashMap::new())),
            received_messages: Arc::new(Mutex::new(HashMap::new())),
            processed_messages: Arc::new(Mutex::new(HashMap::new())),
            finished: Arc::default(),
            forward_targets: Arc::new(Mutex::new(HashMap::new())),
            settings,
        };
        manager.register_builtin_agent_types();
        manager
    }

    /// Register built-in agent types (D-050: single list in `subagent/builtin.rs`).
    fn register_builtin_agent_types(&self) {
        for agent_type in builtin_agent_types() {
            self.register_agent_type(agent_type);
        }
    }

    /// Register a new agent type. Overwrites any existing type with the same name.
    pub fn register_agent_type(&self, agent_type: AgentType) {
        if let Ok(mut types) = self.agent_types.lock() {
            types.insert(agent_type.name.clone(), agent_type);
        }
    }

    /// Load agent types from a JSON string or a file path.
    ///
    /// The JSON payload may be a single agent-type object or an array of objects.
    /// Custom types with the same name as a built-in type overwrite it.
    pub fn load_agent_types_from_json(&self, json_input: &str, is_file: bool) -> Result<(), Error> {
        let json_content = if is_file {
            std::fs::read_to_string(json_input)
                .map_err(|e| Error::msg(format!("Failed to read agents file {}: {}", json_input, e)))?
        } else {
            json_input.to_string()
        };

        let parsed: serde_json::Value = serde_json::from_str(&json_content)
            .map_err(|e| Error::msg(format!("Invalid JSON for --agents: {}", e)))?;

        let raw_items: Vec<serde_json::Value> = match parsed {
            serde_json::Value::Array(arr) => arr,
            obj @ serde_json::Value::Object(_) => vec![obj],
            _ => return Err(Error::msg("Invalid --agents payload: expected a JSON object or an array of objects")),
        };

        for item in raw_items {
            let agent_type: AgentType = serde_json::from_value(item)
                .map_err(|e| Error::msg(format!("Invalid agent type definition: {}", e)))?;
            if agent_type.name.trim().is_empty() {
                return Err(Error::msg("Agent type definition is missing a non-empty 'name'"));
            }
            self.register_agent_type(agent_type);
        }
        Ok(())
    }

    /// Create a new subagent of the specified type.
    pub fn create_subagent(&self, agent_type: &str, isolation: Option<IsolationMode>) -> Result<Uuid, Error> {
        let agent_type_def = self.get_agent_type(agent_type)
            .ok_or_else(|| self.unknown_agent_type_error(agent_type))?;

        let isolation = isolation.unwrap_or_else(|| agent_type_def.default_isolation.unwrap_or(IsolationMode::None));
        let mut rng = rand::thread_rng();
        let id = Uuid::from_u128(rng.r#gen());

        let subagent = SubAgent {
            id,
            agent_type: agent_type.to_string(),
            isolation,
            status: SubAgentStatus::Idle,
        };

        self.subagents.lock().map_err(|_| Error::msg("lock poisoned: subagents"))?.insert(id, subagent);
        self.message_queues.lock().map_err(|_| Error::msg("lock poisoned: message_queues"))?.insert(id, Vec::new());
        self.received_messages.lock().map_err(|_| Error::msg("lock poisoned: received_messages"))?.insert(id, Vec::new());

        Ok(id)
    }

    /// List all active (non-terminated) subagents.
    pub fn list_subagents(&self) -> Vec<SubAgent> {
        // Best-effort drain so list reflects post-processing status/state.
        let ids: Vec<Uuid> = self
            .subagents
            .lock()
            .map(|map| map.keys().copied().collect())
            .unwrap_or_default();
        for id in ids {
            let _ = self.drain_and_process_messages(&id);
        }
        self.subagents
            .lock()
            .map(|map| map.values().filter(|s| s.status != SubAgentStatus::Terminated).cloned().collect())
            .unwrap_or_default()
    }

    /// List all known subagents, including terminated ones.
    pub fn list_all_subagents(&self) -> Vec<SubAgent> {
        self.subagents
            .lock()
            .map(|map| map.values().cloned().collect())
            .unwrap_or_default()
    }

    /// Get a specific subagent by ID.
    pub fn get_subagent(&self, id: &Uuid) -> Option<SubAgent> {
        let _ = self.drain_and_process_messages(id);
        self.subagents.lock().ok().and_then(|map| map.get(id).cloned())
    }

    /// Mark a subagent as terminated.
    pub fn terminate_subagent(&self, id: &Uuid) -> Result<(), Error> {
        let mut subagents = self.subagents.lock().map_err(|_| Error::msg("lock poisoned: subagents"))?;
        match subagents.get_mut(id) {
            Some(subagent) => {
                subagent.status = SubAgentStatus::Terminated;
                Ok(())
            }
            None => Err(anyhow::anyhow!("Subagent not found: {}", id)),
        }
    }

    /// Send a message to a subagent. The message is queued for delivery and
    /// recorded in the subagent's received-message log.
    pub fn send_message(&self, id: &Uuid, message: &str) -> Result<(), Error> {
        let exists = self.subagents.lock().map(|map| map.contains_key(id)).unwrap_or(false);
        if !exists {
            return Err(anyhow::anyhow!("Subagent not found: {}", id));
        }
        {
            let mut queues = self.message_queues.lock().map_err(|_| Error::msg("lock poisoned: message_queues"))?;
            queues.entry(*id).or_default().push(message.to_string());
        }
        {
            let mut received = self.received_messages.lock().map_err(|_| Error::msg("lock poisoned: received_messages"))?;
            received.entry(*id).or_default().push(message.to_string());
        }
        Ok(())
    }

    /// Drain queued messages for a subagent (used by the subagent runtime loop).
    pub fn drain_messages(&self, id: &Uuid) -> Vec<String> {
        self.message_queues
            .lock()
            .map(|mut queues| queues.get_mut(id).map(std::mem::take).unwrap_or_default())
            .unwrap_or_default()
    }

    /// Return the full received-message history for a subagent.
    pub fn get_messages(&self, id: &Uuid) -> Vec<String> {
        self.received_messages
            .lock()
            .ok()
            .and_then(|map| map.get(id).cloned())
            .unwrap_or_default()
    }

    /// Return the full processed-message history for a subagent.
    pub fn get_processed_messages(&self, id: &Uuid) -> Vec<String> {
        self.processed_messages
            .lock()
            .ok()
            .and_then(|map| map.get(id).cloned())
            .unwrap_or_default()
    }

    /// Set a subagent's status.
    pub fn set_status(&self, id: &Uuid, status: SubAgentStatus) -> Result<(), Error> {
        let mut subagents = self.subagents.lock().map_err(|_| Error::msg("lock poisoned: subagents"))?;
        match subagents.get_mut(id) {
            Some(subagent) => {
                subagent.status = status;
                Ok(())
            }
            None => Err(anyhow::anyhow!("Subagent not found: {}", id)),
        }
    }

    /// Drain and process queued messages for a subagent.
    /// Returns the number of messages processed.
    pub fn drain_and_process_messages(&self, id: &Uuid) -> Result<usize, Error> {
        // Drain first; with no pending messages, leave status untouched.
        let messages = self.drain_messages(id);
        let count = messages.len();
        if count == 0 {
            return Ok(0);
        }

        let is_terminated = self
            .subagents
            .lock()
            .ok()
            .and_then(|map| map.get(id).map(|s| s.status == SubAgentStatus::Terminated))
            .unwrap_or(false);

        if !is_terminated {
            self.set_status(id, SubAgentStatus::Running)?;
        }

        // In a real implementation, this would spawn a task to process the messages.
        // For this fix, record them as processed (order preserved).
        if let Ok(mut processed) = self.processed_messages.lock() {
            processed.entry(*id).or_default().extend(messages);
        }

        if !is_terminated {
            self.set_status(id, SubAgentStatus::Idle)?;
        }

        Ok(count)
    }

    /// List all registered agent types.
    pub fn list_agent_types(&self) -> Vec<AgentType> {
        self.agent_types
            .lock()
            .map(|map| map.values().cloned().collect())
            .unwrap_or_default()
    }

    /// D-050: sorted names of all registered agent types (built-in + custom).
    /// Agent 工具的 schema enum 與 subagent_type 檢查都以此為準。
    pub fn agent_type_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .agent_types
            .lock()
            .map(|map| map.keys().cloned().collect())
            .unwrap_or_default();
        names.sort();
        names
    }

    /// D-050: error for an unregistered agent type, listing the available ones.
    pub fn unknown_agent_type_error(&self, name: &str) -> Error {
        anyhow::anyhow!(
            "Unknown agent type: {}. Available agent types: {}",
            name,
            self.agent_type_names().join(", ")
        )
    }

    /// Get a specific agent type by name.
    pub fn get_agent_type(&self, name: &str) -> Option<AgentType> {
        self.agent_types.lock().ok().and_then(|map| map.get(name).cloned())
    }

    /// Set forwarding target for a subagent.
    pub fn set_forward_target(&self, subagent_id: &Uuid, target: ForwardTarget) -> Result<(), Error> {
        if let Ok(mut targets) = self.forward_targets.lock() {
            targets.insert(*subagent_id, target);
            Ok(())
        } else {
            Err(anyhow::anyhow!("Failed to acquire lock on forward targets"))
        }
    }

    /// Forward text from a subagent to its target.
    pub fn forward_text(&self, subagent_id: &Uuid, text: &str) -> Result<(), Error> {
        if let Ok(targets) = self.forward_targets.lock() {
            if let Some(target) = targets.get(subagent_id) {
                match target {
                    ForwardTarget::Stdout => {
                        oh_my_moda_config::terminal_output::print(|| println!("[Subagent {}]: {}", subagent_id, crate::terminal_text::for_stdout(text)));
                        Ok(())
                    }
                    ForwardTarget::File(path) => {
                        let mut file = OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(path)?;
                        writeln!(file, "[Subagent {}]: {}", subagent_id, text)?;
                        Ok(())
                    }
                    ForwardTarget::Subagent(target_id) => {
                        self.send_message(target_id, &format!("[From subagent {}]: {}", subagent_id, text))
                    }
                    _ => Ok(()),
                }
            } else {
                Ok(()) // No target set, do nothing
            }
        } else {
            Err(anyhow::anyhow!("Failed to acquire lock on forward targets"))
        }
    }

    /// Forward a prompt to a subagent type and return the result.
    pub async fn forward(&self, target: ForwardTarget) -> Result<serde_json::Value, Error> {
        match target {
            ForwardTarget::AgentType { agent_type, prompt, task_id, metadata } => {
                // Check if the agent type exists
                if self.get_agent_type(&agent_type).is_none() {
                    return Err(self.unknown_agent_type_error(&agent_type));
                }

                // Create a subagent of the specified type
                let subagent_id = self.create_subagent(&agent_type, None)?;

                // Queue the prompt for the subagent
                if let Ok(mut queues) = self.message_queues.lock() {
                    queues.entry(subagent_id).or_default().push(prompt);
                }

                // Return a JSON response with the task details
                Ok(serde_json::json!({
                    "subagent_id": subagent_id,
                    "agent_type": agent_type,
                    "task_id": task_id,
                    "metadata": metadata,
                    "status": "queued"
                }))
            }
            _ => Err(Error::msg("Unsupported forward target")),
        }
    }
}
