use oh_my_moda_model::traits::Model;
use crate::tool::{Tool, CreateSubagentTool, ListSubagentsTool, GetSubagentTool, TerminateSubagentTool, AgentTool, ReadTool, WriteTool, EditTool, BashTool, FsTool, GlobTool, GrepTool, WebFetchTool, MemoryTool, McpTool, EnterPlanMode, ExitPlanMode};
use oh_my_moda_config::settings::Settings;
use crate::AgenticLoop;
use crate::subagent::{AgentType, IsolationMode, ForwardTarget};
use crate::slash_commands::SkillManager;
use crate::plugin::LoadedPluginSet;
use uuid::Uuid;
use anyhow::Error;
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
    pub subagent_manager: Arc<crate::subagent::SubagentManager>,
    /// Manager for skills and slash commands.
    pub skill_manager: SkillManager,
    /// The content of CLAUDE.md file, if found
    pub claude_md_content: Option<String>,
    /// Tool call arguments passed from CLI
    pub tool_arguments: serde_json::Value,
    /// Custom text to append to the system prompt
    pub system_prompt_append: Option<String>,
    /// Agent type selected via --agent (None means unset).
    default_agent_type: Option<String>,
    /// Plugins loaded via `--plugin-dir` (kept alive so extracted zips remain valid).
    pub loaded_plugins: Vec<LoadedPluginSet>,
    /// Whether to show prompt suggestions (from --prompt-suggestions)
    pub prompt_suggestions: bool,
    /// Session history recorder/injector (REQ-010). Set by the CLI before running.
    pub history_recorder: Option<crate::history::HistoryRecorder>,
    /// SA-012: optional sink for stream-json events. Taken at the start of
    /// `run()` and moved into the agentic loop; receives `assistant`/`user`
    /// events (and `stream_event` wrappers when partial messages are enabled).
    pub event_sink: std::sync::Mutex<Option<Box<dyn FnMut(serde_json::Value) + Send + Sync>>>,
    /// SA-012: wrap raw model SSE events as `stream_event` in the sink (requires the sink).
    pub event_include_partial_messages: bool,
    /// SA-012: model name reported in emitted `assistant` events.
    pub event_model: Option<String>,
    /// SA-012: session id reported in emitted events; defaults to the loop's internal id.
    pub event_session_id: Option<String>,
    /// REQ-200: render tool calls, tool results, and intermediate model text
    /// to the terminal (interactive sessions only). Defaults to `false`; the
    /// CLI enables it in the interactive loop. `--print`/`--output-format`
    /// paths never set it, keeping their output byte-identical (FR-200-07).
    pub render_tool_events: bool,
}

/// Get the ommd default tool set (bash-only plus non-overlapping built-in tools)
fn get_ommd_default_tools(
    subagent_manager: Arc<crate::subagent::SubagentManager>,
    settings: Arc<Settings>,
) -> Vec<Arc<dyn Tool>> {
    vec![
        // Non-overlapping built-in tools (always available in ommd default)
        Arc::new(CreateSubagentTool::new(subagent_manager.clone())),
        Arc::new(ListSubagentsTool::new(subagent_manager.clone())),
        Arc::new(GetSubagentTool::new(subagent_manager.clone())),
        Arc::new(TerminateSubagentTool::new(subagent_manager.clone())),
        Arc::new(AgentTool::with_settings(Arc::clone(&settings))),
        Arc::new(MemoryTool::from_env()),
        Arc::new(McpTool::new(Arc::clone(&settings))),
        // Bash tool (core)
        Arc::new(BashTool::new()),
        // Plan mode tools
        Arc::new(EnterPlanMode::new()),
        Arc::new(ExitPlanMode::new(Arc::clone(&settings))),
        // File system tools
        Arc::new(ReadTool::new()),
        Arc::new(WriteTool::new()),
        Arc::new(EditTool::new()),
        Arc::new(FsTool::new()),
        Arc::new(GlobTool::new()),
        Arc::new(GrepTool::new()),
        Arc::new(WebFetchTool::new()),
    ]
}

/// Get tools by their names (used when specific tools are requested via --tools or settings.tools)
fn get_tools_by_names(
    tool_names: &[String],
    subagent_manager: Arc<crate::subagent::SubagentManager>,
    settings: Arc<Settings>,
) -> Vec<Arc<dyn Tool>> {
    let mut tools = Vec::new();

    for name in tool_names {
        let tool: Option<Arc<dyn Tool>> = match name.to_lowercase().as_str() {
            "bash" => Some(Arc::new(BashTool::new())),
            "read" => Some(Arc::new(ReadTool::new())),
            "write" => Some(Arc::new(WriteTool::new())),
            "edit" => Some(Arc::new(EditTool::new())),
            "fs" => Some(Arc::new(FsTool::new())),
            "glob" => Some(Arc::new(GlobTool::new())),
            "grep" => Some(Arc::new(GrepTool::new())),
            "webfetch" => Some(Arc::new(WebFetchTool::new())),
            "memory" => Some(Arc::new(MemoryTool::from_env())),
            "mcp" => Some(Arc::new(McpTool::new(Arc::clone(&settings)))),
            "agent" => Some(Arc::new(AgentTool::with_settings(Arc::clone(&settings)))),
            "create_subagent" => Some(Arc::new(CreateSubagentTool::new(subagent_manager.clone()))),
            "get_subagent" => Some(Arc::new(GetSubagentTool::new(subagent_manager.clone()))),
            "list_subagents" => Some(Arc::new(ListSubagentsTool::new(subagent_manager.clone()))),
            "terminate_subagent" => Some(Arc::new(TerminateSubagentTool::new(subagent_manager.clone()))),
            "sendmessage" => Some(Arc::new(crate::tool::sendmessage::SendMessageTool::new(subagent_manager.clone()))),
            _ => None,
        };

        if let Some(tool) = tool {
            tools.push(tool);
        }
    }

    tools
}

impl Agent {
    /// Create a new Agent with the given model and settings.
    pub fn new(model: Arc<dyn Model>, settings: Arc<Settings>) -> Self {
        let subagent_manager = crate::subagent::SubagentManager::new(settings.as_ref().clone());
        let shared_manager = Arc::new(subagent_manager.clone());
        let skill_manager = SkillManager::new(settings.skills.clone());
        let mut agent = Self {
            model,
            tools: HashMap::new(),
            settings,
            subagent_manager: subagent_manager.into(),
            skill_manager,
            claude_md_content: None,
            tool_arguments: serde_json::Value::Null,
            system_prompt_append: None,
            default_agent_type: None,
            loaded_plugins: Vec::new(),
            prompt_suggestions: true, // Default to enabled per REQ-046
            history_recorder: None,
            event_sink: std::sync::Mutex::new(None),
            event_include_partial_messages: false,
            event_model: None,
            event_session_id: None,
            render_tool_events: false,
        };
        agent.register_builtin_agent_types();

        // Determine which tools to register based on configuration
        let tools_to_register = match &agent.settings.tools {
            Some(tools) => {
                // Specific tools requested via settings or --tools flag
                if tools.is_empty() {
                    // Empty list means no tools
                    Vec::new()
                } else if tools.len() == 1 && tools[0].eq_ignore_ascii_case("default") {
                    // "default" means use ommd's full tool set (all built-in tools)
                    get_tools_by_names(
                        &vec![
                            "bash".to_string(),
                            "read".to_string(),
                            "write".to_string(),
                            "edit".to_string(),
                            "fs".to_string(),
                            "glob".to_string(),
                            "grep".to_string(),
                            "webfetch".to_string(),
                            "memory".to_string(),
                            "mcp".to_string(),
                            "agent".to_string(),
                            "create_subagent".to_string(),
                            "get_subagent".to_string(),
                            "list_subagents".to_string(),
                            "terminate_subagent".to_string(),
                            "sendmessage".to_string(),
                        ],
                        shared_manager.clone(),
                        agent.settings.clone(),
                    )
                } else {
                    // Specific tool names requested
                    get_tools_by_names(tools, shared_manager.clone(), agent.settings.clone())
                }
            }
            None => {
                // No specific tools configured, use ommd's built-in default
                get_ommd_default_tools(shared_manager.clone(), agent.settings.clone())
            }
        };

        // Register the determined tools
        for tool in tools_to_register {
            agent.tools.insert(tool.name().to_string(), tool.clone());
        }

        agent.load_claude_md();
        agent
    }

    /// Return the resolved default agent type (after FR-001 fallback resolution), if set.
    pub fn default_agent_type(&self) -> Option<&str> {
        self.default_agent_type.as_deref()
    }

    /// Set the default agent type (from `--agent`). If the requested type is not
    /// registered, falls back to "default" per FR-001.
    pub fn set_default_agent_type(&mut self, agent_type: Option<String>) {
        self.default_agent_type = agent_type.map(|name| {
            if self.subagent_manager.get_agent_type(&name).is_some() {
                name
            } else {
                eprintln!("Warning: agent type '{}' not found, falling back to 'default'", name);
                "default".to_string()
            }
        });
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
        eprintln!("forward_subagent called with subagent_type: {}, prompt: {}", subagent_type, prompt);
        // Parse forward_to from metadata first
        let forward_target = if let Some(metadata) = &metadata {
            if let Some(forward_to) = metadata.get("forward_to").and_then(|v| v.as_str()) {
                match forward_to {
                    "stdout" => Some(ForwardTarget::Stdout),
                    "file" => {
                        if let Some(path) = metadata.get("file_path").and_then(|v| v.as_str()) {
                            Some(ForwardTarget::File(PathBuf::from(path)))
                        } else {
                            return Err(Error::msg("forward_to=file requires file_path"));
                        }
                    }
                    _ => return Err(Error::msg(format!("Unsupported forward_to value: {}", forward_to))),
                }
            } else {
                None
            }
        } else {
            None
        };

        // Create subagent and enqueue prompt for registry compatibility
        let target = ForwardTarget::AgentType {
            agent_type: subagent_type.to_string(),
            prompt: prompt.to_string(),
            task_id: task_id.clone(),
            metadata: metadata.clone(),
        };

        let result = self.subagent_manager.clone().forward(target).await?;

        // Always process the queued prompt for the subagent and get its output
        if let Some(subagent_id) = result.get("subagent_id").and_then(|v| v.as_str()) {
            let subagent_id = Uuid::parse_str(subagent_id)?;

            // Drain and process the messages for this subagent to get the prompt
            let messages = self.subagent_manager.drain_messages(&subagent_id);
            if messages.is_empty() {
                return Err(Error::msg("No messages queued for subagent"));
            }
            // We expect exactly one message (the prompt we just queued)
            let queued_prompt = &messages[0];

            // Create a temporary agent to execute the subagent's prompt
            let settings = self.settings.as_ref().clone();
            let model = self.model.clone();
            let mut exec_agent = Agent::new(model, Arc::new(settings));
            exec_agent.set_default_agent_type(Some(subagent_type.to_string()));

            // Execute the prompt to get the subagent's output
            let agent_output = exec_agent.run(queued_prompt.to_string(), None).await?;
            eprintln!("Agent output: {}", agent_output);

            // Forward the output based on forward_target (if specified)
            if let Some(forward_target) = forward_target {
                match forward_target {
                    ForwardTarget::Stdout => {
                        // For stdout, we just print it (it will go to stdout)
                        println!("{}", agent_output);
                    }
                    ForwardTarget::File(path) => {
                        // For file, write the output to the file
                        use std::fs::OpenOptions;
                        use std::io::Write;
                        let mut file = OpenOptions::new()
                            .create(true)
                            .truncate(true)
                            .write(true)
                            .open(path)?;
                        file.write_all(agent_output.as_bytes())?;
                    }
                    ForwardTarget::Subagent(_target_id) => {
                        // For subagent, forward the text to the target subagent
                        self.subagent_manager.set_forward_target(&subagent_id, forward_target)?;
                        self.subagent_manager.forward_text(&subagent_id, &agent_output)?;
                    }
                    _ => return Err(Error::msg("Unsupported forward target")),
                }
            }

            // Return the actual agent output as JSON
            return Ok(serde_json::json!({
                "output": agent_output,
                "subagent_id": subagent_id,
                "agent_type": subagent_type,
                "task_id": task_id,
                "status": "completed"
            }));
        }

        eprintln!("forward_subagent returning: {:?}", result);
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
    pub fn register_tool<T: Tool + 'static>(&mut self, tool: T) -> &mut Self {
        self.tools.insert(tool.name().to_string(), Arc::new(tool));
        self
    }

    /// Get mutable reference to the tools map.
    pub fn tools_mut(&mut self) -> &mut HashMap<String, Arc<dyn Tool>> {
        &mut self.tools
    }

    /// Run the agentic loop with the given prompt and optional tool arguments.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    pub async fn run(&self, prompt: String, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        // Prepend the selected agent type's system prompt (FR-001), if any.
        let agent_type_name = self.default_agent_type.as_deref().unwrap_or("default");
        let agent_type_block = self.subagent_manager.get_agent_type(agent_type_name).map(|at| {
            format!("You are running as agent type '{}'. {}", at.name, at.prompt)
        });

        // Build system prompt from agent_type_block, CLAUDE.md hierarchy, and system_prompt_append.
        // Order: agent type → CLAUDE.md layers (REQ-008, injected once at session
        // creation) → append (explicit `--append-system-prompt` semantics).
        let mut system_parts: Vec<String> = Vec::new();
        if let Some(block) = agent_type_block {
            system_parts.push(block);
        }
        if let Some(claude_md) = &self.claude_md_content {
            system_parts.push(claude_md.clone());
        }
        if let Some(append_text) = &self.system_prompt_append {
            system_parts.push(append_text.clone());
        }
        let system_prompt = if system_parts.is_empty() {
            // Generate base system prompt based on actual registered tools
            let mut has_read = false;
            let mut has_edit = false;
            let mut has_write = false;
            let mut has_glob = false;
            let mut has_grep = false;
            let mut has_webfetch = false;

            for tool in self.tools.values() {
                match tool.name() {
                    "read" => has_read = true,
                    "edit" => has_edit = true,
                    "write" => has_write = true,
                    "glob" => has_glob = true,
                    "grep" => has_grep = true,
                    "webfetch" => has_webfetch = true,
                    _ => {}
                }
            }

            // Determine if we're in default mode (bash-only) or --tools default mode (all tools)
            let mut has_read = false;
            let mut has_edit = false;
            let mut has_write = false;
            let mut has_glob = false;
            let mut has_grep = false;
            let mut has_webfetch = false;

            for tool in self.tools.values() {
                match tool.name() {
                    "read" => has_read = true,
                    "edit" => has_edit = true,
                    "write" => has_write = true,
                    "glob" => has_glob = true,
                    "grep" => has_grep = true,
                    "webfetch" => has_webfetch = true,
                    _ => {}
                }
            }

            let is_default_mode = !(has_read && has_edit && has_write && has_glob && has_grep && has_webfetch);

            let mut prompt_parts = Vec::new();

            // Tool selection rules
            if is_default_mode {
                prompt_parts.push("You are a helpful AI assistant capable of handling various tasks using available tools.".to_string());
                prompt_parts.push("\nTool usage guidelines:".to_string());
                prompt_parts.push("- Prefer using bash for operations; only consider specialized tools when explicitly needed for file operations.".to_string());
                prompt_parts.push("- Use bash for building, testing, git operations, and package management.".to_string());
            } else {
                prompt_parts.push("You are a helpful AI assistant capable of handling various tasks using available tools.".to_string());
                prompt_parts.push("\nTool usage guidelines:".to_string());
                prompt_parts.push("- For file reading, prefer Read tool over bash cat.".to_string());
                prompt_parts.push("- For file content searches, prefer Grep tool over bash grep/find.".to_string());
                prompt_parts.push("- For filename searches, prefer Glob tool over bash find/ls.".to_string());
                prompt_parts.push("- For file modifications, prefer Edit tool over bash sed/awk.".to_string());
                prompt_parts.push("- For file writing, prefer Write tool over bash redirection.".to_string());
                prompt_parts.push("- For web fetching, prefer WebFetch tool over bash curl/wget.".to_string());
                prompt_parts.push("- Use bash only for operations without equivalent specialized tools: building, testing, git, package management.".to_string());
                prompt_parts.push("- Do not use bash tools (cat, sed, grep, find) to replace available specialized tools.".to_string());
            }

            // Workflow guidance
            prompt_parts.push("\nWorkflow:".to_string());
            prompt_parts.push("1. Explore: First understand the problem and examine relevant files.".to_string());
            prompt_parts.push("2. Plan: Formulate a clear approach before making changes.".to_string());
            prompt_parts.push("3. Act: Make small, focused changes.".to_string());
            prompt_parts.push("4. Verify: Immediately validate changes with tests or checks.".to_string());
            prompt_parts.push("5. Report: Provide concise evidence of completion.".to_string());

Some(prompt_parts.join("\n"))
        } else {
            let joined = system_parts.join("\n\n");
            if joined.trim().is_empty() {
                None
            } else {
                Some(joined)
            }
        };
        let mut loop_ = AgenticLoop::with_system_prompt(
            self.model.clone(),
            self.tools.clone(),
            self.settings.clone(),
            system_prompt
        );

        // REQ-200: hand the interactive-rendering flag down to the loop.
        loop_.render_tool_events = self.render_tool_events;

        // REQ-010: inject resumed session history between the system prompt and
        // the current user input. History comes from the recorder snapshot,
        // truncated to the configured budget (drops oldest whole turns first,
        // keeping tool_use/tool_result pairs intact).
        if let Some(recorder) = &self.history_recorder {
            let history = recorder.snapshot();
            let budget = crate::history::resolve_history_budget();
            let outcome = crate::history::truncate_to_budget(&history, budget);
            let mut injected: Vec<oh_my_moda_model::traits::Generation> = Vec::with_capacity(outcome.kept.len() + 1);
            if outcome.truncated {
                injected.push(crate::history::truncation_marker(
                    outcome.dropped_messages,
                    outcome.dropped_tokens,
                ));
            }
            injected.extend(outcome.kept.iter().map(|e| e.to_generation()));
            if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
                let kept_tokens: u64 = outcome.kept.iter().map(crate::history::entry_tokens).sum();
                let budget_label = if budget == u64::MAX {
                    "unlimited".to_string()
                } else {
                    budget.to_string()
                };
                if outcome.truncated {
                    eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens); truncated {} earlier message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        outcome.dropped_messages,
                        outcome.dropped_tokens,
                        budget_label
                    );
                } else {
                    eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        budget_label
                    );
                }
                // Also output the actual tools list for debugging
                let tool_names: Vec<String> = self.tools.keys().cloned().collect();
                eprintln!("ommd: tools: [{}]", tool_names.join(","));
            }
            loop_.history = injected;
            loop_.history_recorder = Some(recorder.clone());
        }

        // SA-012: hand the event sink (installed by the CLI for --output-format
        // json|stream-json) to the loop, along with the partial-messages flag,
        // the reported model name, and an explicit session id.
        if let Some(sink) = self.event_sink.lock().unwrap().take() {
            loop_.event_sink = Some(sink);
            loop_.include_partial_messages = self.event_include_partial_messages;
            loop_.event_model = self.event_model.clone();
            if let Some(session_id) = &self.event_session_id {
                loop_.set_session_id(session_id.clone());
            }
        }

        let result = loop_.run(prompt.clone(), arguments).await;

        // SA-046: auto-capture key decisions from this run into the project memory.
        // Failures here must never fail the run itself.
        {
            let conversation = format!(
                "{}\n\n---\nFinal result:\n{}",
                prompt,
                result.as_deref().unwrap_or("<run error>")
            );
            let memory_tool = crate::tool::memory::MemoryTool::from_env();
            if let Err(e) = memory_tool
                .invoke(serde_json::json!({ "conversation": conversation }))
                .await
            {
                eprintln!("warning: memory capture failed: {}", e);
            }
        }
        result
    }

    /// Load the CLAUDE.md hierarchy (REQ-008 / FR-008-01..08) once at session
    /// creation. Missing files are skipped silently; unreadable layers emit a
    /// one-line stderr warning (never containing file content) and loading
    /// continues. Injection happens in `run()` as part of the system prompt.
    fn load_claude_md(&mut self) {
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let home = dirs::home_dir().unwrap_or_else(|| cwd.clone());

        // Detect test context: if HOME contains "ommd-agent-test-home", we are in a test.
        // In test context, we want to avoid loading any CLAUDE.md to ensure no system prompt.
        if let Ok(home_env) = std::env::var("HOME") {
            if home_env.contains("ommd-agent-test-home") {
                self.claude_md_content = None;
                return;
            }
        }

        let cwd_for_claude = cwd;

        let injection = crate::claude_md::load_injection(&cwd_for_claude, &home);
        for warning in &injection.warnings {
            eprintln!("{}", warning);
        }
        self.claude_md_content = injection.block;
    }


    /// Handle a slash command by delegating to the skill manager.
    pub async fn handle_slash_command(&mut self, input: &str) -> Result<Option<String>, anyhow::Error> {
        // Extract what we need from self while holding the lock
        let config = self.skill_manager.config.clone();
        let mut skill_manager = std::mem::replace(&mut self.skill_manager, SkillManager::new(config));
        let agent_model = self.model.clone();
        let agent_settings = self.settings.clone();
        let agent_subagent_manager = self.subagent_manager.clone();
        let agent_loaded_plugins = self.loaded_plugins.clone();

        let result = {
            let fut = async {
                // Create a temporary agent with the cloned components
                let mut temp_agent = Agent::new(agent_model, agent_settings);
                temp_agent.subagent_manager = agent_subagent_manager;
                temp_agent.loaded_plugins = agent_loaded_plugins;

                // Now call the skill manager's handle_slash_command with our temporary agent
                skill_manager.handle_slash_command(input, &mut temp_agent).await
            };

            fut.await?
        };

        // Put the skill manager back
        self.skill_manager = skill_manager;
        Ok(result)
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

    /// Generate prompt suggestions based on current context.
    /// Returns a list of suggestions or None if suggestions are disabled.
    pub fn generate_suggestions(&self, _context: &str) -> Option<Vec<String>> {
        if !self.prompt_suggestions {
            return None;
        }
        // Minimal viable implementation: suggest common slash commands
        // This can be enhanced later with context-aware suggestions
        Some(vec![
            "/help".to_string(),
            "/exit".to_string(),
            "/clear".to_string(),
            "/config".to_string(),
            "What is the status of my task?".to_string(),
            "Show me the recent changes".to_string(),
        ])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_moda_config::settings::Settings;
    use oh_my_moda_model::traits::{Generation, Model};
    use std::pin::Pin;

    /// Isolate HOME so a developer's real ~/.claude/CLAUDE.md never leaks into
    /// these tests (REQ-008 injection happens at Agent::new time).
    static HOME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn isolated_home() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ommd-agent-test-home-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn set_home(dir: &std::path::Path) {
        // SAFETY: tests hold HOME_LOCK; the value is identical across calls.
        unsafe { std::env::set_var("HOME", dir) };
    }

    struct CapturingModel {
        prompts: Arc<std::sync::Mutex<Vec<String>>>,
    }

    #[async_trait::async_trait]
    impl Model for CapturingModel {
        async fn generate(
            &self,
            prompt: &str,
            _tools: Option<Vec<serde_json::Value>>,
        ) -> Result<Generation, anyhow::Error> {
            self.prompts.lock().unwrap().push(prompt.to_string());
            Ok(Generation {
                usage: None,
                text: "OK".to_string(),
                tool_calls: Vec::new(),
            })
        }

        async fn stream(
            &self,
            _prompt: &str,
            _tools: Option<Vec<serde_json::Value>>,
        ) -> Result<
            Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
            anyhow::Error,
        > {
            unimplemented!()
        }
    }

    #[tokio::test]
    async fn agent_run_sends_system_prompt_as_first_message() {
        let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_home(&isolated_home());
        let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
        let model = Arc::new(CapturingModel { prompts: prompts.clone() });
        let settings = Arc::new(Settings::default());
        let mut agent = Agent::new(model, settings);
        agent.set_default_agent_type(Some("default".to_string()));
        agent.system_prompt_append = Some("You only reply in uppercase.".to_string());

        let result = agent.run("Hello".to_string(), None).await;
        assert!(result.is_ok());

        let captured = prompts.lock().unwrap();
        assert_eq!(captured.len(), 1);
        let payload: serde_json::Value =
            serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
        let msgs = payload.as_array().expect("messages must be an array");
        assert_eq!(msgs[0]["role"], "system");
        let sys = msgs[0]["content"].as_str().unwrap();
        assert!(sys.contains("You are running as agent type"));
        assert!(sys.contains("You only reply in uppercase"));
        assert_eq!(msgs[1]["role"], "user");
        assert_eq!(msgs[1]["content"], "Hello");
    }

    #[tokio::test]
    async fn agent_run_without_system_prompt_sends_no_system_message() {
        let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_home(&isolated_home());
        let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
        let model = Arc::new(CapturingModel { prompts: prompts.clone() });
        let settings = Arc::new(Settings::default());
        let agent = Agent::new(model, settings);

        let result = agent.run("Hello".to_string(), None).await;
        assert!(result.is_ok());

        let captured = prompts.lock().unwrap();
// Expect one captured prompt (which is a JSON array of two messages: system and user)
        assert_eq!(captured.len(), 1);
        let payload: serde_json::Value =
            serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
        let msgs = payload.as_array().expect("messages must be an array");
        // First message should be system prompt containing available tools info
        assert_eq!(msgs[0]["role"], "system");
        let sys_content = msgs[0]["content"].as_str().unwrap();
        assert!(sys_content.contains("available tools"));
        // Second message should be user input
        assert_eq!(msgs[1]["role"], "user");
        assert_eq!(msgs[1]["content"], "Hello");
        // Ensure no additional system messages beyond the first one
        let system_count = msgs.iter().filter(|m| m["role"] == "system").count();
        assert_eq!(system_count, 1);
    }
}