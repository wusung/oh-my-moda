use crate::agent::Agent;
use crate::tool::{FsTool, BashTool, ReadTool, WriteTool, EditTool, GlobTool, GrepTool, WebFetchTool, McpTool, SendMessageTool, Tool};
use crate::subagent::{IsolationMode, SubagentManager};
use async_trait::async_trait;
use oh_my_omda_config::settings::{PermissionMode, Settings};
use std::collections::HashMap;
use std::borrow::Borrow;
use std::path::{Path, PathBuf};
use serde_json::{json, Value};
use uuid::Uuid;
use anyhow::Result;
use std::sync::{Arc, Mutex};
use oh_my_omda_model::Model;
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use std::fs;
use std::any::Any;

// Simplified skill types to break circular dependency between agent and skills crates
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SkillMetadata {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub tool_type: String,
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub metadata: SkillMetadata,
    pub tools: Vec<ToolDefinition>,
}

impl Skill {
    pub fn load_from_dir(_dir: &std::path::Path) -> anyhow::Result<Self> {
        // Simplified implementation - in a real implementation this would load from files
        Ok(Skill {
            metadata: SkillMetadata {
                name: "example".to_string(),
                description: "An example skill".to_string(),
            },
            tools: Vec::new(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ExampleTool;

impl ExampleTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for ExampleTool {
    fn name(&self) -> &'static str {
        "example"
    }

    fn description(&self) -> &'static str {
        "An example tool"
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {}
        })
    }

    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        Ok(json!({ "result": "example tool executed" }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

/// Helper function to create a tool constructor that returns Arc<dyn Tool>.
fn ArcTool<T: Tool + 'static + Send + Sync>(f: fn() -> T) -> Box<dyn Fn() -> Arc<dyn Tool + Send + Sync>> {
    Box::new(move || Arc::new(f()))
}

/// Helper function to create a tool constructor that requires Settings.
fn ArcToolWithSettings<T: Tool + 'static + Send + Sync>(_f: fn(Arc<Settings>) -> T) -> Box<dyn Fn() -> Arc<dyn Tool + Send + Sync>> {
    Box::new(move || {
        // This will be overridden by ToolFactory::new with actual settings
        panic!("ArcToolWithSettings called without settings")
    })
}

/// Helper function to create a tool constructor that requires SubagentManager.
fn ArcToolWithSubagentManager<T: Tool + 'static + Send + Sync>(_f: fn(Arc<SubagentManager>) -> T) -> Box<dyn Fn() -> Arc<dyn Tool + Send + Sync>> {
    Box::new(move || {
        // This will be overridden by ToolFactory::new with actual subagent_manager
        panic!("ArcToolWithSubagentManager called without subagent_manager")
    })
}


/// Manages the lifecycle of skills for an agent and handles slash commands.
pub struct SkillManager {
    /// The set of loaded skills, keyed by skill name.
    loaded_skills: HashMap<String, LoadedSkill>,
    /// Configuration for skill loading.
    pub config: oh_my_omda_config::settings::SkillsSettings,
    /// Factory for creating tools based on tool type.
    tool_factory: ToolFactory,
}

struct LoadedSkill {
    /// The skill metadata.
    metadata: SkillMetadata,
    /// The tools that were registered by this skill, keyed by tool name.
    tools: HashMap<String, Arc<dyn Tool + Send + Sync>>,
}

struct ToolFactory {
    /// Registry of tool constructors by tool type.
    constructors: HashMap<String, Box<dyn Fn() -> Arc<dyn Tool + Send + Sync>>>,
    /// Application settings for tools that need it.
    settings: Arc<Settings>,
    /// Subagent manager for tools that need it.
    subagent_manager: Arc<SubagentManager>,
}

impl ToolFactory {
    /// Create a new ToolFactory with built-in tool constructors.
    fn new(settings: Arc<Settings>, subagent_manager: Arc<SubagentManager>) -> Self {
        let mut constructors = HashMap::new();

        // Register built-in tools that don't need parameters
        constructors.insert("fs".to_string(), ArcTool::<FsTool>(FsTool::new));
        constructors.insert("bash".to_string(), ArcTool::<BashTool>(BashTool::new));
        constructors.insert("read".to_string(), ArcTool::<ReadTool>(ReadTool::new));
        constructors.insert("write".to_string(), ArcTool::<WriteTool>(WriteTool::new));
        constructors.insert("edit".to_string(), ArcTool::<EditTool>(EditTool::new));
        constructors.insert("glob".to_string(), ArcTool::<GlobTool>(GlobTool::new));
        constructors.insert("grep".to_string(), ArcTool::<GrepTool>(GrepTool::new));
        constructors.insert("webfetch".to_string(), ArcTool::<WebFetchTool>(WebFetchTool::new));
        constructors.insert("example".to_string(), ArcTool::<ExampleTool>(ExampleTool::new));

        // Register tools that need Settings
        let settings_clone = settings.clone();
        constructors.insert("mcp".to_string(), Box::new(move || {
            let settings = settings_clone.clone();
            Arc::new(McpTool::new(settings))
        }));

        // Register tools that need SubagentManager
        let subagent_manager_clone = subagent_manager.clone();
        constructors.insert("sendmessage".to_string(), Box::new(move || {
            let subagent_manager = subagent_manager_clone.clone();
            Arc::new(SendMessageTool::new(subagent_manager))
        }));

        Self {
            constructors,
            settings,
            subagent_manager,
        }
    }

    /// Create a tool instance from a tool definition.
    fn create_tool(&self, tool_def: &ToolDefinition) -> anyhow::Result<Arc<dyn Tool + Send + Sync>> {
        let constructor = self.constructors
            .get(&tool_def.tool_type)
            .ok_or_else(|| anyhow::anyhow!("Unknown tool type: {}", tool_def.tool_type))?;

        Ok(constructor())
    }
}


impl SkillManager {
    /// Create a new SkillManager with the given configuration.
    pub fn new(
        config: oh_my_omda_config::settings::SkillsSettings,
        settings: Arc<Settings>,
        subagent_manager: Arc<SubagentManager>,
    ) -> Self {
        Self {
            loaded_skills: HashMap::new(),
            config,
            tool_factory: ToolFactory::new(settings, subagent_manager),
        }
    }

    /// Load a skill from a directory.
    pub async fn load_skill(&mut self, skill_dir: &Path, agent: &mut Agent) -> anyhow::Result<()> {
        let skill = Skill::load_from_dir(skill_dir)?;
        let skill_name = skill.metadata.name.clone();

        // Check if the skill is already loaded
        if self.loaded_skills.contains_key(&skill_name) {
            anyhow::bail!("Skill '{}' is already loaded", skill_name);
        }

        // Register each tool provided by the skill
        let mut tools = HashMap::new();
        for tool_def in &skill.tools {
            // Create the tool using the tool factory
            let tool = self.tool_factory.create_tool(tool_def)?;
            tools.insert(tool_def.name.clone(), tool);
        }

        // Register the tools with the agent
        for (tool_name, tool) in &tools {
            agent.tools_mut().insert(tool_name.clone(), tool.clone());
        }

        // Store the loaded skill
        self.loaded_skills.insert(
            skill_name,
            LoadedSkill {
                metadata: skill.metadata,
                tools,
            },
        );

        Ok(())
    }

    /// Unload a skill by name.
    pub async fn unload_skill(&mut self, skill_name: &str, agent: &mut Agent) -> anyhow::Result<()> {
        let loaded_skill = self.loaded_skills.remove(skill_name)
            .ok_or_else(|| anyhow::anyhow!("Skill '{}' is not loaded", skill_name))?;

        // Unregister the tools from the agent
        for tool_name in loaded_skill.tools.keys() {
            agent.tools_mut().remove(tool_name);
        }

        Ok(())
    }

    /// List all loaded skills.
    pub fn list_loaded_skills(&self) -> Vec<String> {
        self.loaded_skills.keys().cloned().collect()
    }

    /// Attempt to load a skill by name from the configured skill paths.
    pub async fn load_skill_by_name(&mut self, skill_name: &str, agent: &mut Agent) -> anyhow::Result<()> {
        let paths = self.config.paths.clone();
        for path_str in &paths {
            let base = PathBuf::from(path_str);
            let skill_dir = base.join(skill_name);
            if skill_dir.is_dir() {
                return self.load_skill(&skill_dir, agent).await;
            }
        }
        anyhow::bail!("Skill '{}' not found in any skill path", skill_name)
    }

    /// Automatically load skills from configured paths if auto_load is enabled.
    pub async fn auto_load_skills(&mut self, agent: &mut Agent) -> anyhow::Result<()> {
        if !self.config.auto_load {
            return Ok(());
        }
        let paths = self.config.paths.clone();
        for path_str in &paths {
            let base = PathBuf::from(path_str);
            if let Ok(entries) = std::fs::read_dir(base) {
                for entry in entries {
                    if let Ok(entry) = entry {
                        let path = entry.path();
                        if path.is_dir() {
                            let skill_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                            if !skill_name.is_empty() {
                                // Try to load the skill, but ignore errors (maybe log?)
                                let _ = self.load_skill(&path, agent).await;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Handle a slash command.
    /// Returns Some(response) if the command was recognized, None otherwise.
    pub async fn handle_slash_command(&mut self, command: &str, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() || !parts[0].starts_with('/') {
            return Ok(None);
        }
        eprintln!("DEBUG skill_manager: parts[0] = '{}'", parts[0]);

        match parts[0] {
            "/skill" => self.handle_skill_subcommand(parts, agent).await,
            "/agent" => self.handle_agent_subcommand(parts, agent).await,
            "/help" => Ok(Some(self.get_help())),
            "/exit" | "/quit" => Ok(Some("Goodbye!".to_string())),
            "/config" => {
                // Just show the config
                Ok(Some(format!("{:#?}", agent.settings)))
            }
            "/permission-mode" => self.handle_permission_mode(parts, agent).await,
            "/clear" => Ok(Some(self.handle_clear())),
            "/run" => self.handle_run(parts, agent).await,
            "/skill-doctor" => Ok(Some(self.handle_skill_doctor())),
            _ => Ok(Some(format!("Unknown command: {}", parts[0]))),
        }
    }

    /// Handle skill subcommands (load, list, remove, help).
    async fn handle_skill_subcommand(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        match parts.get(1) {
            Some(&"load") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /skill load <skill_name>".to_string()));
                }
                let skill_name = parts[2];
                match self.load_skill_by_name(skill_name, agent).await {
                    Ok(_) => Ok(Some(format!("Skill '{}' loaded successfully", skill_name))),
                    Err(e) => Ok(Some(format!("Failed to load skill '{}': {}", skill_name, e))),
                }
            }
            Some(&"list") => {
                let loaded = self.list_loaded_skills();
                if loaded.is_empty() {
                    Ok(Some("No skills loaded".to_string()))
                } else {
                    Ok(Some(format!("Loaded skills: {}", loaded.iter().map(|s| s.as_str()).collect::<Vec<&str>>().join(", "))))
                }
            }
            Some(&"remove") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /skill remove <skill_name>".to_string()));
                }
                let skill_name = parts[2];
                match self.unload_skill(skill_name, agent).await {
                    Ok(_) => Ok(Some(format!("Skill '{}' unloaded successfully", skill_name))),
                    Err(e) => Ok(Some(format!("Failed to unload skill '{}': {}", skill_name, e))),
                }
            }
            Some(&"help") => Ok(Some(
                "Skill management commands:\n\
                /skill load <skill_name> - Load a skill from the configured skill paths\n\
                /skill list - List all loaded skills\n\
                /skill remove <skill_name> - Unload a skill\n\
                /skill help - Show this help message"
                    .to_string(),
            )),
            _ => Ok(Some(
                "Unknown skill subcommand. Use /skill help for usage information.".to_string(),
            )),
        }
    }

    /// Handle the /permission-mode command.
    async fn handle_permission_mode(&self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() == 1 {
            // Get current permission mode
            Ok(Some(format!("Current permission mode: {:?}", agent.settings.permissions.mode)))
        } else if parts.len() == 2 {
            // Set permission mode
            let new_mode = match parts[1].to_lowercase().as_str() {
                "manual" => PermissionMode::Manual,
                "plan" => PermissionMode::Plan,
                "accept" => PermissionMode::Accept,
                _ => return Err(anyhow::anyhow!("Invalid permission mode: {}", parts[1])),
            };
            // We cannot modify the settings directly because it's in an Arc.
            // In a real implementation, we would update the settings and possibly persist them.
            // For now, we just return a message indicating what would happen.
            Ok(Some(format!("Permission mode would be set to: {:?}", new_mode)))
        } else {
            Ok(Some("Too many arguments for /permission-mode".to_string()))
        }
    }

    /// Handle agent subcommands (list, create, terminate, send).
    async fn handle_agent_subcommand(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        match parts.get(1) {
            Some(&"list") => {
                let subagents = agent.subagent_manager.list_subagents();
                if subagents.is_empty() {
                    Ok(Some("No subagents running".to_string()))
                } else {
                    let mut output = String::from("Running subagents:\n");
                    for subagent in subagents {
                        output.push_str(&format!(
                            "  ID: {}, Type: {}, Isolation: {:?}, Status: {:?}\n",
                            subagent.id, subagent.agent_type, subagent.isolation, subagent.status
                        ));
                    }
                    Ok(Some(output))
                }
            }
            Some(&"create") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /agent create <agent_type> [isolation]".to_string()));
                }
                let agent_type = parts[2];
                let isolation = match parts.get(3) {
                    Some(&"worktree") => Some(IsolationMode::Worktree),
                    Some(&"remote") => Some(IsolationMode::Remote),
                    Some(&"none") => Some(IsolationMode::None),
                    _ => None,
                };
                match agent.subagent_manager.create_subagent(agent_type, isolation) {
                    Ok(id) => Ok(Some(format!("Created subagent with ID: {}", id))),
                    Err(e) => Ok(Some(format!("Failed to create subagent: {}", e))),
                }
            }
            Some(&"terminate") => {
                if parts.len() < 3 {
                    return Ok(Some("Usage: /agent terminate <uuid>".to_string()));
                }
                let id_str = parts[2];
                let id = Uuid::parse_str(id_str)
                    .map_err(|_| anyhow::anyhow!("Invalid UUID format: {}", id_str))?;
                match agent.subagent_manager.terminate_subagent(&id) {
                    Ok(_) => Ok(Some(format!("Terminated subagent: {}", id))),
                    Err(e) => Ok(Some(format!("Failed to terminate subagent: {}", e))),
                }
            }
            Some(&"send") => {
                if parts.len() < 4 {
                    return Ok(Some("Usage: /agent send <uuid> <message>".to_string()));
                }
                let id_str = parts[2];
                let id = Uuid::parse_str(id_str)
                    .map_err(|_| anyhow::anyhow!("Invalid UUID format: {}", id_str))?;
                let message = parts[3..].join(" ");
                match agent.subagent_manager.send_message(&id, &message) {
                    Ok(_) => Ok(Some(format!("Message sent to subagent: {}", id))),
                    Err(e) => Ok(Some(format!("Failed to send message: {}", e))),
                }
            }
            Some(&"types") => {
                let types = agent.subagent_manager.list_agent_types();
                if types.is_empty() {
                    Ok(Some("No agent types registered".to_string()))
                } else {
                    let mut output = String::from("Available agent types:\n");
                    for agent_type in types {
                        output.push_str(&format!(
                            "  {}: {}\n",
                            agent_type.name, agent_type.description
                        ));
                    }
                    Ok(Some(output))
                }
            }
            Some(&"help") => Ok(Some(
                "Agent management commands:\n\
                /agent list - List all running subagents\n\
                /agent create <agent_type> [isolation] - Create a new subagent\n\
                /agent terminate <uuid> - Terminate a subagent\n\
                /agent send <uuid> <message> - Send a message to a subagent\n\
                /agent types - List available agent types\n\
                /agent help - Show this help message"
                    .to_string(),
            )),
            _ => Ok(Some(
                "Unknown agent subcommand. Use /agent help for usage information.".to_string(),
            )),
        }
    }

    /// Handle the /clear command.
    /// Returns the ANSI escape code to clear the screen.
    fn handle_clear(&self) -> String {
        "\x1b[2J\x1b[1;1H".to_string()
    }

    /// Handle the /run command.
    /// Executes the given command using the BashTool.
    async fn handle_run(&mut self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
        if parts.len() < 2 {
            return Ok(Some("Usage: /run <command>".to_string()));
        }
        let command = parts[1..].join(" ");
        // Get the BashTool from the agent's tools
        if let Some(tool) = agent.tools.borrow().get("bash") {
            let args = serde_json::json!({ "command": command });
            match tool.invoke(args).await {
                Ok(result) => {
                    let stdout = result.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
                    let stderr = result.get("stderr").and_then(|v| v.as_str()).unwrap_or("");
                    let status = result.get("status").and_then(|v| v.as_i64()).unwrap_or(-1);
                    let output = format!("Exit status: {}\nSTDOUT:\n{}\nSTDERR:\n{}", status, stdout, stderr);
                    Ok(Some(output))
                }
                Err(e) => Ok(Some(format!("Failed to execute command: {}", e))),
            }
        } else {
            Ok(Some("BashTool not available".to_string()))
        }
    }

    /// Handle the /skill-doctor command.
    /// Returns detailed information about loaded skills.
    fn handle_skill_doctor(&self) -> String {
        let loaded = self.list_loaded_skills();
        if loaded.is_empty() {
            return "No skills loaded.".to_string();
        }
        let mut output = String::from("Loaded skills:\n");
        for skill_name in loaded {
            if let Some(loaded_skill) = self.loaded_skills.get(&skill_name) {
                output.push_str(&format!("- {}:\n", skill_name));
                output.push_str(&format!("  Description: {}\n", loaded_skill.metadata.description));
                // Fix the join issue by collecting into Vec<&str> first
                let tool_names: Vec<&str> = loaded_skill.tools.keys().map(|s| s.as_str()).collect();
                output.push_str(&format!("  Tools: {}\n", tool_names.join(", ")));
                // Optionally, check if tools are registered with the agent? We don't have agent here.
            }
        }
        output
    }

    /// Get help text for slash commands.
    fn get_help(&self) -> String {
        let mut help = String::from("Available slash commands:\n");
        help.push_str("  /help - Show this help message\n");
        help.push_str("  /exit, /quit - Exit the agent\n");
        help.push_str("  /clear - Clear the terminal screen\n");
        help.push_str("  /run <command> - Execute a bash command\n");
        help.push_str("  /config - Show current configuration\n");
        help.push_str("  /permission-mode [mode] - Get or set permission mode\n");
        help.push_str("  /skill-doctor - Show diagnostic information about loaded skills\n");
        help.push_str("  /agent ... - Manage subagents (see '/agent help')\n");
        help.push_str("  /skill ... - Manage skills (see '/skill help')\n");
        help
    }
}

pub struct SlashCommandHandler {
    agent: Arc<Mutex<Agent>>,
}
impl SlashCommandHandler {
    /// Create a new SlashCommandHandler.
    ///
    /// The `model`, `settings`, and `subagent_manager` are required by the CLI
    /// but are not used directly in this implementation; they are kept for
    /// compatibility with the CLI's constructor.
    pub fn new(
        _model: &dyn Model,
        _settings: Settings,
        _subagent_manager: SubagentManager,
        agent: Arc<Mutex<Agent>>,
    ) -> Self {
        SlashCommandHandler { agent }
    }

    /// Handle a slash command input.
    ///
    /// Returns the output string if the command was recognized, or an error
    /// if the command was unknown or execution failed.
    pub async fn handle_command(
        &self,
        input: &str,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Clone the Arc to avoid holding the lock across the await point
        let agent_clone = self.agent.clone();
        // Delegate to the agent's handle_slash_command method.
        if let Some(result) = {
            let mut agent_lock = agent_clone.lock().expect("Failed to lock agent");
            match agent_lock.handle_slash_command(input).await? {
                Some(r) => Some(r),
                None => None,
            }
        } {
            Ok(result)
        } else {
            Err(format!("Unknown slash command: {}", input).into())
        }
    }
}
