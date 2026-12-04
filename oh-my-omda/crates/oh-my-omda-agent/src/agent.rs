use oh_my_omda_model::traits::{Model, Generation};
use crate::tool::Tool;
use oh_my_omda_config::settings::Settings;
use crate::AgenticLoop; // Import AgenticLoop from the same crate
use crate::subagent::{SubagentManager, AgentType, IsolationMode, ForwardTarget};
use crate::slash_commands::SkillManager;
use uuid::Uuid;
use anyhow::Error;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use std::path::PathBuf;

/// The Agent structure holds the state and tools for the agentic loop.
pub struct Agent {
    /// The model that the agent uses to generate responses.
    pub model: Arc<dyn Model>,
    /// The tools available to the agent, mapped by name.
    pub tools: HashMap<String, Arc<dyn Tool>>,
    /// Application settings
    pub settings: Arc<Settings>,
    /// Manager for agent types and subagents.
    pub subagent_manager: SubagentManager,
    /// Manager for skills and slash commands.
    pub skill_manager: SkillManager,
    /// The content of CLAUDE.md file, if found
    pub claude_md_content: Option<String>,
    /// Tool call arguments passed from CLI
    pub tool_arguments: serde_json::Value,
    /// Custom text to append to the system prompt
    pub system_prompt_append: Option<String>,
}

impl Agent {
    /// Create a new Agent with the given model and settings.
    pub fn new(model: Arc<dyn Model>, settings: Arc<Settings>) -> Self {
        let subagent_manager = SubagentManager::new(settings.as_ref().clone());
        let skill_manager = SkillManager::new(settings.skills.clone(), settings.clone(), Arc::new(subagent_manager.clone()));
        let mut agent = Self {
            model,
            tools: HashMap::new(),
            settings,
            subagent_manager,
            skill_manager,
            claude_md_content: None,
            tool_arguments: serde_json::Value::Null,
            system_prompt_append: None,
        };
        agent.register_builtin_agent_types();
        agent.load_claude_md();
        agent
    }

    /// Forward a prompt to a subagent and return the result.
    /// # Arguments
    /// * `subagent_type` - The type of subagent to forward to (e.g., "claude", "explore").
    /// * `prompt` - The prompt to forward.
    /// * `task_id` - Optional task ID for tracking.
    /// * `metadata` - Optional metadata to include in the forward.
    /// # Returns
    /// The subagent's response as a JSON value.
    pub async fn forward_subagent(
        &self,
        subagent_type: &str,
        prompt: &str,
        task_id: Option<String>,
        metadata: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, Error> {
        // Parse forward_to from metadata first
        let forward_target = if let Some(metadata) = &metadata {
            if let Some(forward_to) = metadata.get("forward_to").and_then(|v| v.as_str()) {
                match forward_to {
                    "stdout" => Some(ForwardTarget::Stdout),
                    "file" => {
                        if let Some(path) = metadata.get("file_path").and_then(|v| v.as_str()) {
                            Some(ForwardTarget::File(PathBuf::from(path)))
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        };

        let target = ForwardTarget::AgentType {
            agent_type: subagent_type.to_string(),
            prompt: prompt.to_string(),
            task_id,
            metadata,
        };

        let result = self.subagent_manager.clone().forward(target).await?;

        // If forward_target is set, apply it to the subagent
        if let Some(forward_target) = forward_target {
            if let Some(subagent_id) = result.get("subagent_id").and_then(|v| v.as_str()) {
                let subagent_id = Uuid::parse_str(subagent_id)?;
                self.subagent_manager.set_forward_target(&subagent_id, forward_target)?;
            }
        }

        Ok(result)
    }

    /// Register built-in agent types.
    fn register_builtin_agent_types(&mut self) {
        // Claude Code Guide agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "claude-code-guide".to_string(),
            description: "Answers questions about Claude Code (the CLI tool) - features, hooks, slash commands, MCP servers, settings, IDE integrations, keyboard shortcuts; Claude Agent SDK; Claude API; Claude Tag (Claude in Slack); and plugin eval.".to_string(),
            prompt: "You are an expert on Claude Code and related topics. Provide accurate, helpful information based on the official documentation and common usage patterns.".to_string(),
            tools: vec![], // Empty means all tools are available
            default_isolation: Some(IsolationMode::None),
        });

        // Code Review agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "code-review".to_string(),
            description: "Reviews code for correctness, style, and potential issues.".to_string(),
            prompt: "You are a code reviewer. Analyze the provided code for bugs, security vulnerabilities, style issues, and improvements. Be thorough and constructive.".to_string(),
            tools: vec!["read".to_string(), "edit".to_string()], // Example: limit to read and edit for code review
            default_isolation: Some(IsolationMode::None),
        });

        // Explorer agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "explorer".to_string(),
            description: "Explores and searches codebases to find relevant information.".to_string(),
            prompt: "You are a code explorer. Search through files, understand code structure, and locate specific information as requested.".to_string(),
            tools: vec!["glob".to_string(), "grep".to_string(), "read".to_string()], // Tools for exploration
            default_isolation: Some(IsolationMode::None),
        });

        // Planning agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "plan".to_string(),
            description: "Helps design implementation plans and considers architectural trade-offs.".to_string(),
            prompt: "You are a software architect. Create step-by-step plans, identify critical files, and consider architectural trade-offs for implementing features.".to_string(),
            tools: vec![], // All tools available for planning
            default_isolation: Some(IsolationMode::None),
        });

        // Default agent type (if no type is specified, use a general purpose agent)
        self.subagent_manager.register_agent_type(AgentType {
            name: "default".to_string(),
            description: "General purpose agent for a wide range of tasks.".to_string(),
            prompt: "You are a helpful AI assistant capable of handling various tasks using available tools.".to_string(),
            tools: vec![],
            default_isolation: Some(IsolationMode::None),
        });
    }

    /// Register a tool with the agent.
    pub fn register_tool<T: Tool + 'static>(&mut self, tool: T) {
        self.tools.insert(tool.name().to_string(), Arc::new(tool));
    }

    /// Get mutable reference to the tools map.
    pub fn tools_mut(&mut self) -> &mut HashMap<String, Arc<dyn Tool>> {
        &mut self.tools
    }

    /// Run the agentic loop with the given prompt and optional tool arguments.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    pub async fn run(&mut self, prompt: String, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        let mut loop_ = AgenticLoop::new(self.model.clone(), self.tools.clone(), self.settings.clone());

        // Append system prompt if specified
        let final_prompt = if let Some(append_text) = &self.system_prompt_append {
            format!("{}\n\n---\n{}", prompt, append_text)
        } else {
            prompt
        };

        let result = loop_.run(final_prompt, arguments).await;
        result
    }

    /// Load the CLAUDE.md file if it exists.
    fn load_claude_md(&mut self) {
        if let Ok(content) = std::fs::read_to_string("CLAUDE.md") {
            self.claude_md_content = Some(content);
        }
    }

    /// Handle a slash command by delegating to the skill manager.
    pub async fn handle_slash_command(&mut self, input: &str) -> Result<Option<String>, anyhow::Error> {
        // Create a temporary skill manager with the same configuration
        let mut skill_manager = SkillManager::new(
            self.skill_manager.config.clone(),
            self.settings.clone(),
            Arc::new(self.subagent_manager.clone()),
        );

        // Run the command with the temporary skill manager
        let result = skill_manager.handle_slash_command(input, self).await;

        // Replace the original skill manager with the temporary one
        // This preserves any updated loaded skills
        self.skill_manager = skill_manager;

        result
    }

    /// Set forwarding target for a subagent.
    pub fn set_forward_target(&self, subagent_id: &Uuid, target: ForwardTarget) -> Result<(), Error> {
        self.subagent_manager.set_forward_target(subagent_id, target)
    }

    /// Forward text from a subagent.
    pub fn forward_text(&self, subagent_id: &Uuid, text: &str) -> Result<(), Error> {
        self.subagent_manager.forward_text(subagent_id, text)
    }

    /// Set tool arguments for the next tool call.
    pub fn set_tool_arguments(&mut self, arguments: serde_json::Value) {
        self.tool_arguments = arguments;
    }
}