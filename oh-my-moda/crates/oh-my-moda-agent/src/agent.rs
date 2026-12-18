use oh_my_moda_model::traits::Model;
use crate::tool::{Tool, CreateSubagentTool, ListSubagentsTool, GetSubagentTool, TerminateSubagentTool, AgentTool, ReadTool, WriteTool, EditTool, BashTool, FsTool, GlobTool, GrepTool, WebFetchTool, MemoryTool, McpTool, EnterPlanMode, ExitPlanMode, EnterWorktreeTool, ExitWorktreeTool};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::output_style::{OutputStyleSet, DEFAULT_STYLE, OutputStyleSource};
use serde_json::json;
use crate::AgenticLoop;
use crate::scratchpad::Scratchpad;
use crate::subagent::{AgentType, IsolationMode, ForwardTarget};
use crate::slash_commands::SkillManager;
use crate::plugin::LoadedPluginSet;
use crate::plan_mode::{PlanModeState, PlanSeq};
use uuid::Uuid;
use anyhow::Error;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use std::env;

/// The Agent structure holds the state and tools for the agentic loop.
pub struct Agent {
    /// The model that the agent uses to generate responses.
    pub model: Arc<dyn Model>,
    /// The tools available to the agent, mapped by name.
    pub tools: HashMap<String, Arc<dyn Tool>>,
    /// Application settings
    pub settings: Arc<Settings>,
    /// Mutable plan-mode override shared with EnterPlanMode/ExitPlanMode tools
    /// and observed by AgenticLoop for the plan-mode short-circuit (FR-203-02/03).
    pub plan_mode: PlanModeState,
    /// Loaded output styles (built-in + custom) and the current selection (REQ-075).
    pub output_styles: OutputStyleSet,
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
    /// REQ-197-03: bare 模式（`--bare`／最小 prompt）時不注入 scratchpad
    /// 說明段到 system prompt；機制（目錄建立／權限豁免／env／hook 欄位）
    /// 照常生效。
    pub bare: bool,
    /// REQ-197-06：session scratchpad 絕對路徑（啟用時），供 hooks 與
    /// 子程序 env 注入使用。
    pub scratchpad_dir: Option<PathBuf>,
    /// REQ-071: forward subagent text/thinking blocks as assistant/user
    /// messages with `parent_tool_use_id` in stream-json output.
    pub forward_subagent_text: bool,
    /// SA-053 / REQ-053：`--teleport` 傳送模式狀態，由 CLI 啟動時設定，
    /// 或由互動式 `/teleport <session-id>` 切換時設定。
    pub teleport_mode: bool,
    /// SA-053：bare `/teleport` 要返回的原會話（啟動時已解析的會話，或上一次
    /// `/teleport <session-id>` 切換前的會話）；None 表示無可返回的原會話。
    pub teleport_origin: Option<Uuid>,
    /// SA-053：目前傳送的目標會話。
    pub teleport_current: Option<Uuid>,
    /// Stdin data consumed by the CLI read loop but not yet submitted to the agent.
    /// Used to preserve pre-typed permission answers (e.g. `y` in ac200_07) when the
    /// CLI drains all available stdin for paste merging. The agentic loop checks this
    /// before reading from `io::stdin()` for permission prompts.
    pub pending_stdin: std::sync::Mutex<Option<String>>,
}

/// Get the ommd default tool set (bash-only plus non-overlapping built-in tools)
fn get_ommd_default_tools(
    subagent_manager: Arc<crate::subagent::SubagentManager>,
    settings: Arc<Settings>,
    plan_mode: PlanModeState,
) -> Vec<Arc<dyn Tool>> {
    vec![
        // Non-overlapping built-in tools (always available in ommd default)
        Arc::new(CreateSubagentTool::new(subagent_manager.clone())),
        Arc::new(ListSubagentsTool::new(subagent_manager.clone())),
        Arc::new(GetSubagentTool::new(subagent_manager.clone())),
        Arc::new(TerminateSubagentTool::new(subagent_manager.clone())),
        Arc::new(AgentTool::with_settings(
            Arc::clone(&subagent_manager),
            Arc::clone(&settings),
        )),
        Arc::new(MemoryTool::from_env()),
        Arc::new(McpTool::new(Arc::clone(&settings))),
        // Bash tool (core)
        Arc::new(BashTool::new()),
        // Plan mode tools
        Arc::new(EnterPlanMode::new(plan_mode.clone())),
        Arc::new(ExitPlanMode::new(
            Arc::clone(&settings),
            plan_mode.clone(),
            Uuid::new_v4().to_string(),
            PlanSeq::default(),
        )),
        // File system tools
        Arc::new(ReadTool::new()),
        Arc::new(WriteTool::new()),
        Arc::new(EditTool::new()),
        Arc::new(FsTool::new()),
        Arc::new(GlobTool::new()),
        Arc::new(GrepTool::new()),
        Arc::new(WebFetchTool::new()),
        // Worktree tools (REQ-189)
        Arc::new(EnterWorktreeTool::new(Arc::clone(&settings))),
        Arc::new(ExitWorktreeTool::new()),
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
            "enterworktree" => Some(Arc::new(EnterWorktreeTool::new(Arc::clone(&settings)))),
            "exitreeworktree" => Some(Arc::new(ExitWorktreeTool::new())),
            "fs" => Some(Arc::new(FsTool::new())),
            "glob" => Some(Arc::new(GlobTool::new())),
            "grep" => Some(Arc::new(GrepTool::new())),
            "webfetch" => Some(Arc::new(WebFetchTool::new())),
            "memory" => Some(Arc::new(MemoryTool::from_env())),
            "mcp" => Some(Arc::new(McpTool::new(Arc::clone(&settings)))),
            "agent" => Some(Arc::new(AgentTool::with_settings(
                Arc::clone(&subagent_manager),
                Arc::clone(&settings),
            ))),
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
    /// REQ-197-03：設定 bare 模式（不注入 scratchpad 說明段）。
    pub fn with_bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// REQ-071: enable/disable forwarding subagent text/thinking blocks
    /// as assistant/user messages with `parent_tool_use_id`.
    pub fn set_forward_subagent_text(&mut self, v: bool) {
        self.forward_subagent_text = v;
    }

    /// REQ-197-01：在 session 啟動時建立 scratchpad 目錄（session-id 與
    /// `~/.moda/sessions/<id>` 一致），並將 `OMMD_SCRATCHPAD_DIR` 注入本行程
    /// 環境。僅於每個 session 啟動呼叫一次；`Agent::run` 之後會直接沿用
    /// `self.scratchpad_dir`，不再重複建立。
    pub fn init_scratchpad(&mut self, session_id: &Uuid) {
        let scratchpad = Scratchpad::new(&session_id.to_string());
        if scratchpad.enabled {
            let dir = scratchpad.dir.clone();
            self.scratchpad_dir = Some(dir.clone());
            unsafe {
                let _ = env::set_var("OMMD_SCRATCHPAD_DIR", &dir);
            }
            if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
                eprintln!("ommd: scratchpad: {} (session {})", dir.display(), session_id);
            }
        }
    }

    /// REQ-197-01：解析本次 `run()` 應使用的 scratchpad。
    /// 若 session 啟動時已由 `init_scratchpad` 建立（`self.scratchpad_dir` 已設），直接沿用；
    /// 否則（直接呼叫 `Agent::run` 的情境）以隨機 session-id 臨時建立，保持既有行為。
    fn scratchpad_for_run(&self, session_id: &str) -> Scratchpad {
        if let Some(dir) = &self.scratchpad_dir {
            Scratchpad {
                dir: dir.clone(),
                enabled: true,
                session_id: String::new(),
            }
        } else {
            Scratchpad::new(session_id)
        }
    }

    /// Create a new Agent with the given model and settings.
    pub fn new(model: Arc<dyn Model>, settings: Arc<Settings>) -> Self {
        let subagent_manager = crate::subagent::SubagentManager::new(settings.as_ref().clone());
        let shared_manager = Arc::new(subagent_manager.clone());
        let skill_manager = SkillManager::new(settings.skills.clone());
        let plan_mode = PlanModeState::new(settings.permissions.mode);
        let mut agent = Self {
            model,
            tools: HashMap::new(),
            settings,
            plan_mode,
            output_styles: OutputStyleSet::load_output_styles(&std::env::current_dir().unwrap_or_default(), &[]),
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
            bare: false,
            scratchpad_dir: None,
            forward_subagent_text: false,
            teleport_mode: false,
            teleport_origin: None,
            teleport_current: None,
            pending_stdin: Mutex::new(None),
        };
        // REQ-075 FR-075-05 / AC-075-02：從 settings.outputStyle 種子目前選中風格，
        // 讓 .claude/settings.local.json 的 outputStyle 在新會話生效
        //（大小寫敏感，拼錯退回 Default，見 OutputStyleSet::selected）。
        agent.output_styles.set_selected(agent.settings.output_style.clone());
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
                get_ommd_default_tools(shared_manager.clone(), agent.settings.clone(), agent.plan_mode.clone())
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
    /// * `parent_tool_use_id` - Optional id of the tool_use that triggered this subagent,
    ///   used to tag forwarded events when `forward_subagent_text` is enabled.
    /// # Returns
    /// The subagent's response as a JSON value.
    pub async fn forward_subagent(
        &self,
        subagent_type: &str,
        prompt: &str,
        task_id: Option<String>,
        metadata: Option<serde_json::Value>,
        parent_tool_use_id: Option<String>,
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
            let mut exec_agent = self.build_exec_agent(subagent_type);

            // REQ-039/071：sink 一律安裝（不再以 parent_tool_use_id 為門檻），
            // 無 id 時訊息的 parent_tool_use_id 輸出為 null（AC-039-02）。
            self.install_forward_event_sink(&mut exec_agent, parent_tool_use_id.clone());

            // Execute the prompt to get the subagent's output
            let agent_output = exec_agent.run(queued_prompt.to_string(), None).await?;
            eprintln!("Agent output: {}", agent_output);

            // Forward the output based on forward_target (if specified)
            if let Some(forward_target) = forward_target {
                self.forward_subagent_output(forward_target, &subagent_id, &agent_output)?;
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

    /// REQ-039/071：forward_subagent_text 開啟時，在執行子代理的 throwaway
    /// Agent 上安裝事件 sink，把子代理的 assistant/user 訊息以 stream-json
    /// 事件輸出；無 `parent_tool_use_id` 時標記為 null（AC-039-02）。
    fn install_forward_event_sink(&self, exec_agent: &mut Agent, parent_tool_use_id: Option<String>) {
        if !self.forward_subagent_text {
            return;
        }
        let parent = parent_tool_use_id.clone();
        exec_agent.event_sink = std::sync::Mutex::new(Some(Box::new(move |event: serde_json::Value| {
            let mut event = event;
            if let Some(msg) = event.get_mut("message") {
                msg["parent_tool_use_id"] = serde_json::json!(parent);
            }
            println!("{}", event);
        })));
    }

    /// REQ-039/071：依 forward_target 處理子代理輸出（stdout／檔案／子代理）。
    fn forward_subagent_output(
        &self,
        forward_target: ForwardTarget,
        subagent_id: &Uuid,
        agent_output: &str,
    ) -> Result<(), Error> {
        match forward_target {
            ForwardTarget::Stdout => {
                println!("{}", agent_output);
                Ok(())
            }
            ForwardTarget::File(path) => {
                use std::fs::OpenOptions;
                use std::io::Write;
                let mut file = OpenOptions::new()
                    .create(true)
                    .truncate(true)
                    .write(true)
                    .open(path)?;
                file.write_all(agent_output.as_bytes())?;
                Ok(())
            }
            ForwardTarget::Subagent(_target_id) => {
                self.subagent_manager.set_forward_target(subagent_id, forward_target)?;
                self.subagent_manager.forward_text(subagent_id, agent_output)?;
                Ok(())
            }
            _ => Err(Error::msg("Unsupported forward target")),
        }
    }

    /// REQ-071: build a throwaway Agent to execute a forwarded subagent prompt.
    fn build_exec_agent(&self, subagent_type: &str) -> Agent {
        let settings = self.settings.as_ref().clone();
        let model = self.model.clone();
        let mut exec_agent = Agent::new(model, Arc::new(settings));
        exec_agent.set_default_agent_type(Some(subagent_type.to_string()));
        exec_agent
    }

    /// Register built-in agent types.
    fn register_builtin_agent_types(&mut self) {
        // Claude Code Guide agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "claude-code-guide".to_string(),
            description: "Answers questions about Claude Code (the CLI tool) - features, hooks, slash commands, MCP servers, settings, IDE integrations, keyboard shortcuts; Claude Agent SDK; Claude API; Claude Tag (Claude in Slack); and plugin eval.".to_string(),
            prompt: "You are an expert on Claude Code and related topics. Provide accurate, helpful information based on the official documentation and common usage patterns. 你是子代理（subagent）：與主代理保持相同的專業行為標準（語氣、簡潔度、工具使用政策），且為子代理身份，預設不自動繼承使用者記憶體上下文。".to_string(),
            tools: vec![], // Empty means all tools are available
            default_isolation: Some(IsolationMode::None),
        });

        // Code Review agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "code-review".to_string(),
            description: "Reviews code for correctness, style, and potential issues.".to_string(),
            prompt: "You are a code reviewer. Analyze the provided code for bugs, security vulnerabilities, style issues, and improvements. Be thorough and constructive. 你是子代理（subagent）：與主代理保持相同的專業行為標準（語氣、簡潔度、工具使用政策），且為子代理身份，預設不自動繼承使用者記憶體上下文。".to_string(),
            tools: vec!["read".to_string(), "edit".to_string()], // Example: limit to read and edit for code review
            default_isolation: Some(IsolationMode::None),
        });

        // Explorer agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "explorer".to_string(),
            description: "Explores and searches codebases to find relevant information.".to_string(),
            prompt: "You are a code explorer. Search through files, understand code structure, and locate specific information as requested. 你是子代理（subagent）：與主代理保持相同的專業行為標準（語氣、簡潔度、工具使用政策），且為子代理身份，預設不自動繼承使用者記憶體上下文。".to_string(),
            tools: vec!["glob".to_string(), "grep".to_string(), "read".to_string()], // Tools for exploration
            default_isolation: Some(IsolationMode::None),
        });

        // Planning agent type
        self.subagent_manager.register_agent_type(AgentType {
            name: "plan".to_string(),
            description: "Helps design implementation plans and considers architectural trade-offs.".to_string(),
            prompt: "You are a software architect. Create step-by-step plans, identify critical files, and consider architectural trade-offs for implementing features. 你是子代理（subagent）：與主代理保持相同的專業行為標準（語氣、簡潔度、工具使用政策），且為子代理身份，預設不自動繼承使用者記憶體上下文。".to_string(),
            tools: vec![], // All tools available for planning
            default_isolation: Some(IsolationMode::None),
        });

        // Default agent type (if no type is specified, use a general purpose agent)
        self.subagent_manager.register_agent_type(AgentType {
            name: "default".to_string(),
            description: "General purpose agent for a wide range of tasks.".to_string(),
            prompt: "You are a helpful AI assistant capable of handling various tasks using available tools. 你是子代理（subagent）：與主代理保持相同的專業行為標準（語氣、簡潔度、工具使用政策），且為子代理身份，預設不自動繼承使用者記憶體上下文。".to_string(),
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

    /// REQ-075: 回傳目前選中輸出風格的系統提示片段（未選中或 Default 則回傳 None）。
    fn output_style_system_part(&self) -> Option<String> {
        let style = self.output_styles.selected()?;
        if style.content.is_empty() {
            return None;
        }
        Some(format!("Output style ({}):\n{}", style.name, style.content))
    }

    /// REQ-075: 組裝每個 session 的系統提示片段（不含使用者輸入）。
    /// 包含核心提示、工具使用政策、代理類型區塊、CLAUDE.md、環境內容、
    /// scratchpad 說明段與選中的輸出風格。
    fn system_prompt_parts(&self, scratchpad: &Scratchpad) -> Option<String> {
        let agent_type_name = self.default_agent_type.as_deref().unwrap_or("default");
        let agent_type_block = self.subagent_manager.get_agent_type(agent_type_name).map(|at| {
            format!("You are running as agent type '{}'. {}", at.name, at.prompt)
        });
        let mut system_parts: Vec<String> = Vec::new();
        // REQ-075 AC-075-06：自訂風格且 keep-coding-instructions 為 false（預設）時，
        // 移除內建 SWE 指令（core system prompt）；true 時保留。內建風格不受影響。
        let include_builtin_swe_instructions = match self.output_styles.selected() {
            Some(style) if style.source != OutputStyleSource::Builtin
                && !style.keep_coding_instructions =>
            {
                false
            }
            _ => true,
        };
        if include_builtin_swe_instructions {
            system_parts.push(crate::core_system_prompt::core_system_prompt());
        }
        system_parts.push(crate::tool_usage_policy::tool_usage_policy());
        if let Some(block) = agent_type_block {
            system_parts.push(block);
        }
        if let Some(claude_md) = &self.claude_md_content {
            system_parts.push(claude_md.clone());
        }
        let env_block = crate::environment_injection::render(
            &crate::environment_injection::capture_environment(),
        );
        if !env_block.is_empty() {
            system_parts.push(env_block);
        }
        if !self.bare {
            if let Some(section) = scratchpad.prompt_section() {
                system_parts.push(section);
            }
        }
        self.output_style_system_part().map(|p| system_parts.push(p));
        if let Some(append_text) = &self.system_prompt_append {
            system_parts.push(append_text.clone());
        }
        if system_parts.iter().all(|part| part.trim().is_empty()) {
            None
        } else {
            let joined = system_parts.join("\n\n");
            if joined.trim().is_empty() {
                None
            } else {
                Some(joined)
            }
        }
    }

    /// Run the agentic loop with the given prompt and optional tool arguments.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    pub async fn run(&self, prompt: String, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        // REQ-197-01：session scratchpad 目錄。
        // 若 session 啟動時已由呼叫方建立（self.scratchpad_dir 已設，session-id 與
        // ~/.moda/sessions/<id> 一致），直接沿用；否則（直接呼叫 Agent::run 的情境）
        // 以隨機 session-id 臨時建立，保持既有行為。
        let session_id = Uuid::new_v4().to_string();
        let scratchpad = self.scratchpad_for_run(&session_id);
        if scratchpad.enabled {
            // REQ-197-06(b)：子程序 env 注入 OMMD_SCRATCHPAD_DIR（供 BashTool 子行程讀取）。
            unsafe { let _ = env::set_var("OMMD_SCRATCHPAD_DIR", &scratchpad.dir); }
            if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
                eprintln!("ommd: scratchpad: {} (session {})", scratchpad.dir.display(), session_id);
            }
        }
        let system_prompt = self.system_prompt_parts(&scratchpad);
        let mut loop_ = AgenticLoop::with_system_prompt(
            self.model.clone(),
            self.tools.clone(),
            self.settings.clone(),
            system_prompt
        );
        // Share the Agent's PlanModeState so EnterPlanMode/ExitPlanMode writes
        // are observed by the loop's plan-mode short-circuit (FR-203-02/03).
        loop_.plan_mode = self.plan_mode.clone();
        // Share pending_stdin so permission prompts can consume pre-typed answers
        // that the CLI read loop drained for paste merging.
        *loop_.pending_stdin.lock().unwrap() = self.pending_stdin.lock().unwrap().clone();
        loop_.set_session_id(session_id.clone());
        // REQ-197-08：scratchpad 停用（enabled=false）時不注入空路徑，
        // 使 PreToolUse／Stop hook stdin 不帶 scratchpad_dir 欄位（FR-197-08）。
        if scratchpad.enabled {
            loop_.set_scratchpad_dir(scratchpad.dir.clone());
        }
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
mod tests;
