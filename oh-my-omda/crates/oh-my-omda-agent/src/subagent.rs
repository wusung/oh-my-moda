use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use rand::Rng;
use uuid::Uuid;
use anyhow::{Result, Error};
use crate::tool::Tool;
use oh_my_omda_config::settings::Settings;
use std::path::PathBuf;
use std::fs::OpenOptions;
use std::io::Write;

/// Represents the isolation mode for a subagent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(serde::Serialize)]
pub enum IsolationMode {
    /// No isolation - shares the same working directory and git state.
    None,
    /// Worktree isolation - uses a git worktree for isolation.
    Worktree,
    /// Remote isolation - runs in a remote environment.
    Remote,
}

/// Represents an agent type that can be instantiated as a subagent.
#[derive(Debug, Clone)]
#[derive(serde::Serialize)]
pub struct AgentType {
    /// Unique name of the agent type.
    pub name: String,
    /// Description of what this agent type does.
    pub description: String,
    /// System prompt for this agent type.
    pub prompt: String,
    /// List of tool names available to this agent type. Empty means all tools.
    pub tools: Vec<String>,
    /// Default isolation mode for this agent type.
    pub default_isolation: Option<IsolationMode>,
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
pub struct SubagentManager {
    /// Registered agent types.
    agent_types: HashMap<String, AgentType>,
    /// Running subagents.
    subagents: HashMap<Uuid, SubAgent>,
    /// Messages queued for delivery to subagents.
    message_queues: Mutex<HashMap<Uuid, Vec<String>>>,
    /// Forwarding targets for subagent output.
    forward_targets: Mutex<HashMap<Uuid, ForwardTarget>>,
    /// Application settings (used for tool registration).
    settings: Settings,
}

impl Clone for SubagentManager {
    fn clone(&self) -> Self {
        Self {
            agent_types: self.agent_types.clone(),
            subagents: self.subagents.clone(),
            message_queues: Mutex::new(self.message_queues.lock().unwrap().clone()),
            forward_targets: Mutex::new(self.forward_targets.lock().unwrap().clone()),
            settings: self.settings.clone(),
        }
    }
}

impl SubagentManager {
    /// Create a new SubagentManager.
    pub fn new(settings: Settings) -> Self {
        let mut manager = Self {
            agent_types: HashMap::new(),
            subagents: HashMap::new(),
            message_queues: Mutex::new(HashMap::new()),
            forward_targets: Mutex::new(HashMap::new()),
            settings,
        };
        manager.register_builtin_agent_types();
        manager
    }

    /// Register built-in agent types.
    fn register_builtin_agent_types(&mut self) {
        let default_agent = AgentType {
            name: "default".to_string(),
            description: "General purpose agent".to_string(),
            prompt: "You are a helpful AI assistant.".to_string(),
            tools: vec![],
            default_isolation: Some(IsolationMode::None),
        };
        self.register_agent_type(default_agent);
    }

    /// Register a new agent type.
    pub fn register_agent_type(&mut self, agent_type: AgentType) {
        self.agent_types.insert(agent_type.name.clone(), agent_type);
    }

    /// Create a new subagent of the specified type.
    pub fn create_subagent(&mut self, agent_type: &str, isolation: Option<IsolationMode>) -> Result<Uuid, Error> {
        let agent_type_def = self.agent_types
            .get(agent_type)
            .ok_or_else(|| anyhow::anyhow!("Unknown agent type: {}", agent_type))?;

        let isolation = isolation.unwrap_or_else(|| agent_type_def.default_isolation.unwrap_or(IsolationMode::None));
        let mut rng = rand::thread_rng();
let id = Uuid::from_u128(rng.r#gen());

        let subagent = SubAgent {
            id,
            agent_type: agent_type.to_string(),
            isolation,
            status: SubAgentStatus::Idle,
        };

        self.subagents.insert(id, subagent);
        if let Ok(mut queues) = self.message_queues.lock() {
            queues.insert(id, Vec::new());
        }

        Ok(id)
    }

    /// List all running subagents.
    pub fn list_subagents(&self) -> Vec<SubAgent> {
        self.subagents.values().cloned().collect()
    }

    /// Get a specific subagent by ID.
    pub fn get_subagent(&self, id: &Uuid) -> Option<SubAgent> {
        self.subagents.get(id).cloned()
    }

    /// Terminate a subagent.
    pub fn terminate_subagent(&mut self, id: &Uuid) -> Result<(), Error> {
        if self.subagents.remove(id).is_some() {
            if let Ok(mut queues) = self.message_queues.lock() {
                queues.remove(id);
            }
            Ok(())
        } else {
            Err(anyhow::anyhow!("Subagent not found: {}", id))
        }
    }

    /// Send a message to a subagent.
    pub fn send_message(&self, id: &Uuid, message: &str) -> Result<(), Error> {
        if let Ok(mut queues) = self.message_queues.lock() {
            if let Some(queue) = queues.get_mut(id) {
                queue.push(message.to_string());
                Ok(())
            } else {
                Err(anyhow::anyhow!("Subagent not found: {}", id))
            }
        } else {
            Err(anyhow::anyhow!("Failed to acquire lock on message queues"))
        }
    }

    /// List all registered agent types.
    pub fn list_agent_types(&self) -> Vec<AgentType> {
        self.agent_types.values().cloned().collect()
    }

    /// Get a specific agent type by name.
    pub fn get_agent_type(&self, name: &str) -> Option<AgentType> {
        self.agent_types.get(name).cloned()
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
                        println!("[Subagent {}]: {}", subagent_id, text);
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
    pub async fn forward(&mut self, target: ForwardTarget) -> Result<serde_json::Value, Error> {
        match target {
            ForwardTarget::AgentType { agent_type, prompt, task_id, metadata } => {
                // Check if the agent type exists
                if !self.agent_types.contains_key(&agent_type) {
                    return Err(Error::msg(format!("Unknown agent type: {}", agent_type)));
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