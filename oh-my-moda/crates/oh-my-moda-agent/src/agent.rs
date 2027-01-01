use oh_my_moda_model::traits::Model;
use crate::tool::{Tool, file_tools, CreateSubagentTool, ListSubagentsTool, GetSubagentTool, TerminateSubagentTool, AgentTool, AskUserQuestion, ReadTool, WriteTool, EditTool, BashTool, GlobTool, GrepTool, WebFetchTool, MemoryTool, NotebookEditTool, McpSession, EnterPlanMode, ExitPlanMode, EnterWorktreeTool, ExitWorktreeTool, SkillTool, TodoWrite};
use crate::tool::bash::sandbox_status;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::output_style::{OutputStyleSet, DEFAULT_STYLE, OutputStyleSource};
use serde_json::json;
use crate::AgenticLoop;
use crate::scratchpad::Scratchpad;
use crate::subagent::ForwardTarget;
use crate::slash_commands::SkillManager;
use crate::plugin::LoadedPluginSet;
use crate::plan_mode::{PlanModeState, PlanSeq};
use chrono::Local;
use uuid::Uuid;
use anyhow::Error;
use std::collections::HashMap;
use std::sync::Arc;
use std::path::PathBuf;
use std::env;

/// The Agent structure holds the state and tools for the agentic loop.
pub struct Agent {
    /// The model that the agent uses to generate responses.
    pub model: Arc<dyn Model>,
    /// The tools available to the agent, mapped by name.
    pub tools: HashMap<String, Arc<dyn Tool>>,
    /// MCP servers of this session (set by `attach_mcp`).
    pub mcp: Option<Arc<McpSession>>,
    /// 主會話代理的 `tools`／`disallowedTools` 條件（SA-035 P2）；內建與 MCP 工具共用。
    pub(crate) tool_filter: crate::subagent::tool_filter::ToolFilter,
    /// Application settings
    pub settings: Arc<Settings>,
    /// Mutable plan-mode override shared with EnterPlanMode/ExitPlanMode tools
    /// and observed by AgenticLoop for the plan-mode short-circuit (FR-203-02/03).
    pub plan_mode: PlanModeState,
    /// 「不再詢問」規則（SA-355 c-2a）。
    pub session_rules: crate::session_rules::SessionRules,
    /// Loaded output styles (built-in + custom) and the current selection (REQ-075).
    pub output_styles: OutputStyleSet,
    /// Manager for agent types and subagents.
    pub subagent_manager: Arc<crate::subagent::SubagentManager>,
    /// Manager for skills and slash commands.
    pub skill_manager: SkillManager,
    /// 專案指示檔區塊（AGENTS.md 等）；共用儲存，壓縮後可在 `&self` 下更新（REQ-310 裁決 12）。
    pub(crate) claude_md: system_prompt_parts::ClaudeMdCell,
    /// Tool call arguments passed from CLI
    pub tool_arguments: serde_json::Value,
    /// Custom text to append to the system prompt
    pub system_prompt_append: Option<String>,
    /// FR-030-01／02：`--system-prompt[-file]` 取代系統提示；內容改放使用者訊息。
    pub system_prompt_replace: Option<String>,
    /// OQ-6：原代理不在時沿用的代理提示，取代系統提示（不附加）。
    pub session_prompt: Option<String>,
    /// Agent type selected via --agent (None means unset).
    default_agent_type: Option<String>,
    /// 代理定義的 `maxTurns`：子代理上限取「既有上限」與此值中較小者（SA-381 裁決 7）。
    pub(crate) max_turns: Option<u32>,
    /// 以子代理身份執行時為 true；system prompt 才疊加 SUBAGENT_SUFFIX（REQ-239）。
    /// 主代理（預設 false）永不附加，避免每個主會話都誤以為自己是子代理。
    pub is_subagent: bool,
    /// Plugins loaded via `--plugin-dir` (kept alive so extracted zips remain valid).
    pub loaded_plugins: Vec<LoadedPluginSet>,
    /// Whether to show prompt suggestions (from --prompt-suggestions)
    pub prompt_suggestions: bool,
    /// Session history recorder/injector (REQ-010). Set by the CLI before running.
    pub history_recorder: Option<crate::history::HistoryRecorder>,
    /// D-205: history budget truncation notice shown at most once per session.
    pub history_budget_notice_shown: std::sync::atomic::AtomicBool,
    /// SA-012: optional sink for stream-json events. Taken at the start of
    /// `run()` and moved into the agentic loop; receives `assistant`/`user`
    /// events (and `stream_event` wrappers when partial messages are enabled).
    pub event_sink: std::sync::Mutex<Option<Box<dyn FnMut(serde_json::Value) + Send + Sync>>>,
    /// 工作中送來的訊息來源（D-199），以及下一個回合要附上的 `UserPromptSubmit` hook 內容（SA-346）。
    pub prompt_inputs: crate::loop_::PromptInputs,
    /// SA-012: wrap raw model SSE events as `stream_event` in the sink (requires the sink).
    pub event_include_partial_messages: bool,
    /// SA-012: model name reported in emitted `assistant` events.
    pub event_model: Option<String>,
    /// SA-012: session id reported in emitted events; defaults to the loop's internal id.
    pub event_session_id: Option<String>,
    /// D-124：目前會話 id（`bind_session` 設定），hook payload 與分類器用；未綁定時每次 `run` 隨機產生。
    pub(crate) session_id: Option<Uuid>,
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
    /// REQ-197-08：啟動時建立失敗，本 session 停用 scratchpad，之後不再嘗試。
    scratchpad_disabled: bool,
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
    pub goal: Option<crate::goal::GoalState>,
    /// SA-314：過長工具輸出的存檔位置；`bind_session` 前為私有暫存目錄。
    pub(crate) tool_results: Arc<crate::tool::output_limit::store::ToolResults>,
}

/// `-p`（`ommd --print`，`OMMD_NONINTERACTIVE=1`）／非互動段不提供
/// EnterPlanMode／ExitPlanMode，對齊 Claude Code（D-065）。
fn is_non_interactive() -> bool {
    matches!(env::var("OMMD_NONINTERACTIVE"), Ok(v) if v == "1")
}

/// Get the ommd default tool set (bash-only plus non-overlapping built-in tools)
pub(crate) fn get_ommd_default_tools(
    subagent_manager: Arc<crate::subagent::SubagentManager>,
    settings: Arc<Settings>,
    plan_mode: PlanModeState,
) -> Vec<Arc<dyn Tool>> {
    let mut tools: Vec<Arc<dyn Tool>> = Vec::new();
    // Non-overlapping built-in tools (always available in ommd default)
    tools.push(Arc::new(CreateSubagentTool::new(subagent_manager.clone())));
    tools.push(Arc::new(ListSubagentsTool::new(subagent_manager.clone())));
    tools.push(Arc::new(GetSubagentTool::new(subagent_manager.clone())));
    tools.push(Arc::new(TerminateSubagentTool::new(subagent_manager.clone())));
    tools.push(Arc::new(AgentTool::with_settings(
        Arc::clone(&subagent_manager),
        Arc::clone(&settings),
    )));
    tools.push(Arc::new(MemoryTool::from_env()));
    // Bash tool (core)
    let status = sandbox_status(&settings);
    let bash_tool = if settings.bare {
        BashTool::new().with_bare().with_sandbox_status(status)
    } else {
        BashTool::new().with_sandbox_status(status)
    };
    tools.push(Arc::new(bash_tool));
    // File system tools
    tools.extend(file_tools());
    // CLAUDE_CODE_DISABLE_WEB_FETCH=1 完全停用 WebFetch（FR-193-04，AC-193-03）。
    if !env::var("CLAUDE_CODE_DISABLE_WEB_FETCH").is_ok_and(|v| v == "1") {
        tools.push(Arc::new(WebFetchTool::with_settings(Arc::clone(&settings))));
    }
    tools.push(Arc::new(TodoWrite::new()));
    tools.push(Arc::new(SkillTool::new()));
    // Worktree tools (REQ-189)
    tools.push(Arc::new(EnterWorktreeTool::new(Arc::clone(&settings))));
    tools.push(Arc::new(ExitWorktreeTool::new()));
    // -p（OMMD_NONINTERACTIVE=1）／非互動段不註冊 EnterPlanMode／ExitPlanMode，對齊 Claude Code：
    // CC 2.1.353 在 -p 下不提供這兩個工具（D-065；REQ-203 FR-203-07／10、AC-203-02 非互動段）。
    if !is_non_interactive() {
        tools.push(Arc::new(AskUserQuestion));
        tools.push(Arc::new(EnterPlanMode::new(plan_mode.clone())));
        tools.push(Arc::new(ExitPlanMode::new(
            Arc::clone(&settings),
            plan_mode.clone(),
            Uuid::new_v4().to_string(),
            PlanSeq::default(),
        )));
    }
    tools
}

/// Get tools by their names (used when specific tools are requested via --tools or settings.tools)
fn get_tools_by_names(
    tool_names: &[String],
    subagent_manager: Arc<crate::subagent::SubagentManager>,
    settings: Arc<Settings>,
    plan_mode: &PlanModeState,
) -> Vec<Arc<dyn Tool>> {
    let mut tools = Vec::new();
    for name in tool_names {
        let tool: Option<Arc<dyn Tool>> = match oh_my_moda_config::tool_names::canonical(name).as_str() {
            // 與預設集合相同：非互動（-p）不提供計畫模式工具（D-065）。
            "askuserquestion" if !is_non_interactive() => Some(Arc::new(AskUserQuestion)),
            "enterplanmode" if !is_non_interactive() => Some(Arc::new(EnterPlanMode::new(plan_mode.clone()))),
            "exitplanmode" if !is_non_interactive() => Some(Arc::new(ExitPlanMode::new(
                Arc::clone(&settings),
                plan_mode.clone(),
                Uuid::new_v4().to_string(),
                PlanSeq::default(),
            ))),
            "bash" => Some(Arc::new(if settings.bare {
                BashTool::new().with_bare().with_sandbox_status(sandbox_status(&settings))
            } else {
                BashTool::new().with_sandbox_status(sandbox_status(&settings))
            })),
            "read" => Some(Arc::new(ReadTool::new())),
            "write" => Some(Arc::new(WriteTool::new())),
            "edit" => Some(Arc::new(EditTool::new())),
            "notebookedit" => Some(Arc::new(NotebookEditTool)),
            "enterworktree" => Some(Arc::new(EnterWorktreeTool::new(Arc::clone(&settings)))),
            "exitworktree" => Some(Arc::new(ExitWorktreeTool::new())),
            "glob" => Some(Arc::new(GlobTool::new())),
            "grep" => Some(Arc::new(GrepTool::new())),
            "webfetch" if !env::var("CLAUDE_CODE_DISABLE_WEB_FETCH").is_ok_and(|v| v == "1") => {
                Some(Arc::new(WebFetchTool::with_settings(Arc::clone(&settings))))
            }
            "memory" => Some(Arc::new(MemoryTool::from_env())),
            "agent" => Some(Arc::new(AgentTool::with_settings(
                Arc::clone(&subagent_manager),
                Arc::clone(&settings),
            ))),
            "createsubagent" => Some(Arc::new(CreateSubagentTool::new(subagent_manager.clone()))),
            "getsubagent" => Some(Arc::new(GetSubagentTool::new(subagent_manager.clone()))),
            "listsubagents" => Some(Arc::new(ListSubagentsTool::new(subagent_manager.clone()))),
            "terminatesubagent" => Some(Arc::new(TerminateSubagentTool::new(subagent_manager.clone()))),
            "sendmessage" => Some(Arc::new(crate::tool::sendmessage::SendMessageTool::new(subagent_manager.clone()))),
            "skill" => Some(Arc::new(SkillTool::new())),
            "todowrite" => Some(Arc::new(TodoWrite::new())),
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
    /// REQ-015 FR-015-04：bare 模式另載入 `--add-dir` 目錄的 CLAUDE.md／AGENTS.md。
    /// REQ-021 FR-021-04：裸模式不載入自動探索的 CLAUDE.md／AGENTS.md（專案／使用者層）。
    pub fn with_bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        if bare {
            // 裸模式不載入自動探索的 CLAUDE.md／AGENTS.md（專案／使用者層），
            // 只保留 --add-dir 明確指定的指令檔（REQ-015）。
            claude_md_load::load_into(&self.claude_md, true, &self.settings);
            // FR-021-07：裸模式內建工具上限為 Bash、Edit、Read；--tools 只能再縮小。
            self.tools.retain(|name, _| matches!(name.as_str(), "bash" | "read" | "edit"));
            // FR-021-01：兩個變數皆設為 1，讓子程序與 hook 環境可觀察（AC-021-08／09）。
            unsafe {
                let _ = std::env::set_var("OMMD_SIMPLE", "1");
                let _ = std::env::set_var("CLAUDE_CODE_SIMPLE", "1");
            }
        }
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
    /// `self.scratchpad_dir`，不再重複建立；失敗則本 session 停用（REQ-197-08）。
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
        } else {
            self.scratchpad_disabled = true;
            // 由另一個 ommd 的 Bash 工具啟動時，不沿用外層 session 的路徑。
            unsafe { env::remove_var("OMMD_SCRATCHPAD_DIR"); }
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
        } else if self.scratchpad_disabled {
            Scratchpad::default()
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
            mcp: None,
            tool_filter: Default::default(),
            settings,
            plan_mode, session_rules: crate::session_rules::SessionRules::default(),
            output_styles: OutputStyleSet::load_output_styles(&std::env::current_dir().unwrap_or_default(), &[]),
            subagent_manager: subagent_manager.into(),
            skill_manager,
            claude_md: system_prompt_parts::new_claude_md_cell(None),
            tool_arguments: serde_json::Value::Null,
            system_prompt_append: None,
            system_prompt_replace: None,
            session_prompt: None,
            default_agent_type: None,
            max_turns: None,
            is_subagent: false,
            loaded_plugins: Vec::new(),
            prompt_suggestions: true, // Default to enabled per REQ-046
            history_recorder: None,
            history_budget_notice_shown: std::sync::atomic::AtomicBool::new(false),
            event_sink: std::sync::Mutex::new(None),
            prompt_inputs: Default::default(),
            event_include_partial_messages: false,
            event_model: None,
            event_session_id: None,
            session_id: None,
            render_tool_events: false,
            bare: false,
            scratchpad_dir: None,
            scratchpad_disabled: false,
            forward_subagent_text: false,
            teleport_mode: false,
            teleport_origin: None,
            teleport_current: None,
            goal: None,
            tool_results: Arc::new(crate::tool::output_limit::store::ToolResults::private()),
        };
        // REQ-075 FR-075-05 / AC-075-02：從 settings.outputStyle 種子目前選中風格，
        // 讓 .claude/settings.local.json 的 outputStyle 在新會話生效
        //（大小寫敏感，拼錯退回 Default，見 OutputStyleSet::selected）。
        agent.output_styles.set_selected(agent.settings.output_style.clone());

        // SA-017：工具登記的唯一位置。`settings.tools` 已由 CLI 的 apply_tool_selection 決定（`--tools`
        // 覆寫設定檔；`default` 單獨出現時為 None）。子代理複製同一份 settings，因此繼承同一份清單。
        let explicit = match &agent.settings.tools {
            Some(tools) if !(tools.len() == 1 && tools[0].eq_ignore_ascii_case("default")) => Some(tools.clone()),
            _ => None,
        };
        let mut tools_to_register = match explicit {
            Some(tools) if tools.is_empty() => Vec::new(),
            Some(tools) => get_tools_by_names(
                &oh_my_moda_config::removed_tools::replace_fs(&tools),
                shared_manager.clone(),
                agent.settings.clone(),
                &agent.plan_mode,
            ),
            None => get_ommd_default_tools(shared_manager.clone(), agent.settings.clone(), agent.plan_mode.clone()),
        };
        // SA-017／REQ-050 FR-050-02：`--restricted` 移除的工具（bash、webfetch，除非 --tools 指名）。
        let removals = agent.settings.tool_removals.clone();
        tools_to_register.retain(|t| !removals.contains(&oh_my_moda_config::tool_names::canonical(&t.name())));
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
            let _running = self.subagent_manager.running(subagent_id); // 結束後不再計入模式列

            // Drain and process the messages for this subagent to get the prompt
            let messages = self.subagent_manager.drain_messages(&subagent_id);
            if messages.is_empty() {
                return Err(Error::msg("No messages queued for subagent"));
            }
            // We expect exactly one message (the prompt we just queued)
            let queued_prompt = &messages[0];

            // Create a temporary agent to execute the subagent's prompt
            let mut exec_agent = crate::subagent::transcript::recorded(self.build_exec_agent(subagent_type), self.history_recorder.as_ref().and_then(|r| r.transcript_path()).as_deref(), &subagent_id);

            // REQ-039/071：sink 一律安裝（不再以 parent_tool_use_id 為門檻），
            // 無 id 時訊息的 parent_tool_use_id 輸出為 null（AC-039-02）。
            self.install_forward_event_sink(&mut exec_agent, parent_tool_use_id.clone());

            // Execute the prompt to get the subagent's output
            let agent_output =
                crate::subagent::preload::run_delegated(&exec_agent, queued_prompt.to_string()).await?;
            oh_my_moda_config::terminal_output::print(|| eprintln!("Agent output: {}", crate::terminal_text::for_stderr(&agent_output)));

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

        oh_my_moda_config::terminal_output::print(|| eprintln!("forward_subagent returning: {:?}", result));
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
            // D-111：subagent 內部的工具不送心跳。
            if event.get("type").and_then(|t| t.as_str()) == Some("tool_progress") {
                return;
            }
            let mut event = event;
            if let Some(msg) = event.get_mut("message").filter(|m| m.is_object()) {
                msg["parent_tool_use_id"] = serde_json::json!(parent);
            }
            event["parent_tool_use_id"] = serde_json::json!(parent);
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
                println!("{}", crate::terminal_text::for_stdout(agent_output));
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
    pub(crate) fn build_exec_agent(&self, subagent_type: &str) -> Agent {
        let settings = crate::subagent::param_deny::for_type(self.settings.clone(), &self.subagent_manager, subagent_type);
        let model = self.model.clone();
        let mut exec_agent = Agent::new(model, settings);
        exec_agent.plan_mode = self.plan_mode.clone(); // D-313：與父會話共用權限模式
        exec_agent.strip_main_session_tools(); exec_agent.claude_md.omit_memory(); // D-313：subagent 不得改變父會話的模式；SA-178：子代理不帶入 MEMORY.md
        exec_agent.share_subagent_types(&self.subagent_manager); // D-084：認得自訂類型
        exec_agent.set_default_agent_type(Some(subagent_type.to_string()));
        exec_agent.is_subagent = true; exec_agent.session_rules = self.session_rules.clone(); // 子代理共用規則（SA-355 c-2a）
        exec_agent.inherit_skills(self.loaded_plugins.clone(), self.tools.contains_key("Skill"), self.session_id.map(|id| id.to_string()));
        crate::subagent::tool_filter::apply_with(&mut exec_agent, self.mcp.as_deref());
        // SA-381：套用代理檔的 permission_mode、max_turns、指示檔範圍（與 tool/agent.rs 的 invoke 共用 startup::apply）。
        if let Some(def) = self.subagent_manager.get_agent_type(subagent_type) {
            crate::subagent::startup::apply(&mut exec_agent, &def, &self.settings);
        }
        exec_agent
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

    /// REQ-075: 組裝系統提示片段：核心提示、工具使用政策、代理類型、AGENTS.md、環境、輸出風格。
    fn system_prompt_parts(&self, scratchpad: &Scratchpad, skill_listing: Option<String>) -> SystemPromptParts {
        if let Some(text) = &self.system_prompt_replace {
            return system_prompt_override::parts(self, text, skill_listing);
        }
        // FR-021-08：裸模式系統提示只含身分句、CWD、Date，再疊加 --append-system-prompt；
        // 不加 scratchpad、輸出風格、工具使用指引、環境區塊等其他段落。
        if self.bare {
            let cwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| ".".to_string());
            let date = Local::now().format("%Y-%m-%d").to_string();
            // FR-021-04／REQ-015：自動探索的 CLAUDE.md／AGENTS.md 不載入；指示檔位於 before 與 after 之間，
            // 只疊加 --add-dir 明確指定的指令檔內容。
            let before = vec![
                "You are ommd, an AI assistant running in the terminal.".to_string(),
                format!("CWD: {}", cwd),
                format!("Date: {}", date),
            ];
            let after = self.system_prompt_append.iter().cloned().collect();
            return SystemPromptParts { before, after, reminder: None };
        }
        let mut system_parts: Vec<String> = Vec::new();
        if let Some(prompt) = self.replacement_prompt() {
            // 主會話代理 prompt 非空且非內建：整段取代系統提示，不加前綴（FR-035-06、AC-035-20）。
            system_parts.push(prompt);
        } else {
            // 未選代理或內建代理：使用預設系統提示。
            // REQ-075 AC-075-06：自訂風格且 keep-coding-instructions 為 false（預設）時，
            // 移除內建 SWE 指令（core system prompt）；true 時保留。內建風格不受影響。
            let include_builtin = match self.output_styles.selected() {
                Some(style) if style.source != OutputStyleSource::Builtin
                    && !style.keep_coding_instructions => false,
                _ => true,
            };
            if include_builtin {
                system_parts.push(crate::core_system_prompt::core_system_prompt());
            }
            system_parts.push(crate::tool_usage_policy::sections(self.is_subagent));
            system_parts.push(crate::git_pr_flow::git_pr_flow());
            // 子代理：疊加代理 prompt（含 SUBAGENT_SUFFIX）；主代理未選代理時不加代理區塊。
            if self.is_subagent {
                let agent_type_name = self.default_agent_type.as_deref().unwrap_or("default");
                if let Some(at) = self.subagent_manager.get_agent_type(agent_type_name) {
                    let prompt = format!("{}{}", at.prompt, crate::subagent::builtin::SUBAGENT_SUFFIX);
                    system_parts.push(format!("You are running as agent type '{}'. {}", at.name, prompt));
                }
            }
        }
        // 指示檔位於 before 與 after 之間（REQ-310 裁決 12）；這裡之後的段落都進 after。
        let mut after: Vec<String> = Vec::new();
        after.extend(skill_listing); // REQ-291：放在會變動的環境資訊之前
        // REQ-314／REQ-319 FR-319-18：servers 的 instructions 每次請求填入此位置（見 `loop_::mcp_refresh`）。
        if self.mcp.is_some() {
            after.push(crate::tool::mcp::SECTION_SLOT.to_string());
        }
        let env_block = crate::environment_injection::render(
            &crate::environment_injection::capture_environment(),
        );
        if !env_block.is_empty() {
            after.push(env_block);
        }
        if let Some(section) = scratchpad.prompt_section() {
            after.push(section);
        }
        // REQ-242：將偵測到的專案程式碼慣例寫入系統提示。
        crate::code_conventions::prompt::system_prompt_segment().map(|s| after.push(s));
        self.output_style_system_part().map(|p| after.push(p));
        if let Some(append_text) = &self.system_prompt_append {
            after.push(append_text.clone());
        }
        SystemPromptParts { before: system_parts, after, reminder: None }
    }

    /// 目前 session 的系統提示文字（含最新的指示檔區塊）；與 `new_loop` 組出的內容相同。
    pub(crate) fn system_prompt_text(&self, scratchpad: &Scratchpad, skill_listing: Option<String>) -> Option<String> {
        let claude_md = system_prompt_parts::read_claude_md(&self.claude_md);
        self.system_prompt_parts(scratchpad, skill_listing).render(claude_md.as_deref())
    }

    /// Run the agentic loop until the model returns a final answer.
    pub async fn run(&self, prompt: String, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        self.run_prompts(vec![prompt], arguments, false).await
    }

    /// 同 [`Self::run`]，一個回合可含多則使用者訊息（D-198）：各自存進會話紀錄，
    /// 請求中為同一則 user 訊息的獨立文字區塊。訊息中的 `@路徑` 會附上檔案（REQ-301）。
    pub async fn run_messages(&self, prompts: Vec<String>, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        self.run_prompts(prompts, arguments, true).await
    }

    /// 同 [`Self::run_messages`]；`expand_mentions` 為否時不展開 `@路徑`，用於模型產生的提示。
    pub async fn run_prompts(
        &self,
        prompts: Vec<String>,
        arguments: Option<serde_json::Value>,
        expand_mentions: bool,
    ) -> Result<String, anyhow::Error> {
        // REQ-197-01：session scratchpad 目錄。
        // 若 session 啟動時已由呼叫方建立（self.scratchpad_dir 已設，session-id 與
        // ~/.moda/sessions/<id> 一致），直接沿用；否則（直接呼叫 Agent::run 的情境）
        // 以隨機 session-id 臨時建立，保持既有行為。
        let session_id = self.session_id.unwrap_or_else(Uuid::new_v4).to_string();
        let scratchpad = self.scratchpad_for_run(&session_id);
        if scratchpad.enabled {
            // REQ-197-06(b)：子程序 env 注入 OMMD_SCRATCHPAD_DIR（供 BashTool 子行程讀取）。
            unsafe { let _ = env::set_var("OMMD_SCRATCHPAD_DIR", &scratchpad.dir); }
            if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
                eprintln!("ommd: scratchpad: {} (session {})", scratchpad.dir.display(), session_id);
            }
        }
        let mut loop_ = self.new_loop(&session_id, &scratchpad).await;
        self.inject_history(&mut loop_);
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
        let said = prompts.join("\n\n");
        let mut prompts = prompts;
        let last = prompts.pop().unwrap_or_default();
        loop_.earlier_prompts = prompts;
        loop_.expand_mentions = expand_mentions;
        let result = self.with_output_context(crate::tool_render::turn(self.render_tool_events, loop_.run(last, arguments))).await;
        // SA-046: auto-capture key decisions from this run into the project memory.
        // Failures here must never fail the run itself. `auto_memory::enabled` already
        // accounts for safe mode and the auto-memory switch (SA-178).
        if oh_my_moda_config::auto_memory::enabled() {
            let conversation = format!(
                "{}\n\n---\nFinal result:\n{}",
                said,
                result.as_deref().unwrap_or("<run error>")
            );
            let memory_tool = crate::tool::memory::MemoryTool::from_env();
            if let Err(e) = memory_tool
                .invoke(serde_json::json!({ "conversation": conversation }))
                .await
            {
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: memory capture failed: {}", e));
            }
        }
        result
    }

    /// Load the AGENTS.md hierarchy (REQ-008 / FR-008-01..08) once at session
    /// creation. Missing files are skipped silently; unreadable layers emit a
    /// one-line stderr warning (never containing file content) and loading
    /// continues. Injection happens in `run()` as part of the system prompt.
    fn load_claude_md(&self) {
        // 建構時還沒呼叫 `with_bare`，以設定判斷；否則 `--bare` 會為不載入的檔案印匯入警告。
        let bare = self.bare || self.settings.bare;
        claude_md_load::load_into(&self.claude_md, bare, &self.settings);
    }

    /// 切換本會話的輸出風格，下一次請求起生效。只改風格，不動其他設定（D-159）。
    pub fn set_output_style(&mut self, name: Option<String>) {
        Arc::make_mut(&mut self.settings).output_style = name.clone();
        self.output_styles.set_selected(name);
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

        let style = self.settings.output_style.clone();
        let (result, new_style) = {
            let fut = async {
                // Create a temporary agent with the cloned components
                let mut temp_agent = Agent::new(agent_model, agent_settings);
                temp_agent.subagent_manager = agent_subagent_manager;
                temp_agent.loaded_plugins = agent_loaded_plugins;
                temp_agent.history_recorder = self.history_recorder.clone(); temp_agent.tool_results = self.tool_results.clone();
                temp_agent.plan_mode = self.plan_mode.clone(); temp_agent.session_rules = self.session_rules.clone(); // FR-203-05：/plan 切換須寫回本 session 的模式
                temp_agent.mcp = self.mcp.clone(); // REQ-299：/mcp 列出缺少的環境變數

                // Now call the skill manager's handle_slash_command with our temporary agent
                let r = skill_manager.handle_slash_command(input, &mut temp_agent).await;
                (r, temp_agent.settings.output_style.clone())
            };

            fut.await
        };

        // D-159：`/output-style` 改的是暫存 agent，選定的風格要寫回本 session。
        if new_style != style {
            self.set_output_style(new_style);
        }

        // Put the skill manager back (also on error, so loaded skills survive a failed command)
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
pub(crate) mod claude_md_load;
mod compact_entry;
mod history_injection;
mod loop_setup;
mod session_prompt;
mod skill_prompt;
mod system_prompt_override;
pub(crate) mod system_prompt_parts;
use system_prompt_parts::SystemPromptParts;
#[cfg(test)]
pub(crate) mod tests;
