use crate::agent::Agent;
use crate::plugin::LoadedPluginSet;
use crate::subagent::{AgentType, ForwardTarget, SubagentManager, DEFAULT_SUBAGENT_TYPE};
use crate::tool::bash::tasks;
use crate::tool::subagent_run::SubagentRunGuard;
use crate::tool::Tool;
use async_trait::async_trait;
use oh_my_moda_model::traits::Model;
use oh_my_moda_config::settings::Settings;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use uuid::Uuid;
use anyhow::{Error, Result};

mod depth;
mod listing;
mod parent_mode;
mod parent_model;

/// Tool for launching a new agent to handle complex, multi-step tasks.
pub struct AgentTool {
    /// REQ-175 FR-175-11：注入後，subagent 的 `model` 參數須通過
    /// availableModels／deniedModels 檢查；未注入（None）時僅保留既有列舉校驗。
    settings: Option<Arc<Settings>>,
    /// Manager for creating and tracking subagents.
    subagent_manager: Arc<SubagentManager>,
    /// 主會話的「不再詢問」規則（SA-355 c-2a）。
    session_rules: Mutex<crate::session_rules::SessionRules>,
    /// Model used to execute the subagent's prompt. D-037：預設依 settings 建
    /// `AnthropicModel`（與主 agent 同協定）；父 agent 每次 `run()` 以
    /// `set_model` 同步成父 agent 當下的 model（含 `/model` 切換）。
    model: Arc<Mutex<Arc<dyn Model>>>,
    /// REQ-071: forward subagent text/thinking blocks as assistant/user messages.
    forward_subagent_text: bool,
    /// REQ-071: forwards subagent events (with parent_tool_use_id) to the main sink.
    event_forwarder: Option<Arc<dyn Fn(Value) + Send + Sync>>,
    /// REQ-071: id of the tool_use that triggered this subagent, set before invoke.
    parent_tool_use_id: Arc<Mutex<Option<String>>>,
    /// D-111：本 turn 內所有 Agent 子代理共用的 `tool_use_id`（`agent_<助手訊息 id>`）。
    /// 由 `tag_agent_tool_call` 於該 turn 的首個 Agent tool_use 設定，其後續複用，
    /// 並在下一 turn 重置為 None。
    agent_group_id: Arc<Mutex<Option<String>>>,
    /// D-111：父代理的 session id（主對話的 session id），由 `tag_agent_tool_call`
    /// 於子代理建立時從 `AgenticLoop.session_id` 設定，供 `run_subagent` 寫入
    /// `tool_progress` 事件的 `session_id` 欄位。
    parent_session_id: Arc<Mutex<Option<String>>>,
    /// D-285：主 session 互動模式時為 true；子代理的工具呼叫與結果以同一路徑顯示於主 TUI。
    render_events: Arc<std::sync::atomic::AtomicBool>,
    /// 父 agent 的外掛：subagent 一律沿用（外掛 hook 不依賴 `Skill` 工具，SA-348 裁決 1）。
    parent_plugins: Mutex<Vec<LoadedPluginSet>>,
    /// 父 agent 是否有 `Skill` 工具；沒有時 subagent 也沒有（技能不外溢）。
    parent_has_skill: Mutex<bool>,
    /// D-292：父 agent 的 MCP session（`None`＝父 agent 尚未附 MCP）；每次 `run()` 同步。
    parent_mcp: Mutex<Option<Arc<crate::tool::McpSession>>>,
    /// D-313：父 agent 的權限模式狀態（與父會話共用）；每次 `run()` 同步，`None`＝尚未同步。
    parent_plan_mode: Mutex<Option<crate::plan_mode::PlanModeState>>,
}

/// D-037：subagent 預設 model——與 CLI `build_model` 相同的端點／憑證／模型名
/// 來源，走 Anthropic Messages 協定（原 `ModaModel` 打 `/chat/completions`，
/// 解析不到 Anthropic 回應，tool_use 被吞成空 output）。
pub(crate) fn default_model(settings: &Settings) -> Arc<dyn Model> {
    Arc::new(crate::model_access::anthropic(settings, settings.model_name()))
}

impl AgentTool {
    pub fn new(subagent_manager: Arc<SubagentManager>, settings: &Settings) -> Self {
        let model = Arc::new(Mutex::new(default_model(&settings)));
        Self {
            settings: Some(Arc::new(settings.clone())),
            subagent_manager,
            session_rules: Mutex::new(crate::session_rules::SessionRules::default()),
            model,
            forward_subagent_text: false,
            event_forwarder: None,
            parent_tool_use_id: Arc::new(Mutex::new(None)),
            render_events: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            parent_plugins: Mutex::new(Vec::new()),
            parent_has_skill: Mutex::new(true),
            parent_mcp: Mutex::new(None),
            parent_plan_mode: Mutex::new(None),
            agent_group_id: Arc::new(Mutex::new(None)),
            parent_session_id: Arc::new(Mutex::new(None)),
        }
    }

    /// 父 agent 每次 `run()` 同步「不再詢問」規則（SA-355 c-2a），與模型同步相同。
    pub(crate) fn set_session_rules(&self, rules: crate::session_rules::SessionRules) {
        *self.session_rules.lock().unwrap() = rules;
    }

    /// 測試用：工具目前持有的會話規則。
    #[cfg(test)]
    pub(crate) fn session_rules_for_test(&self) -> crate::session_rules::SessionRules {
        self.session_rules.lock().unwrap().clone()
    }

    /// 子代理的 Agent：與主會話共用 [`crate::session_rules::SessionRules`]（取得同步後的目前值）。
    fn new_agent(&self, model: Arc<dyn Model>, settings: Arc<Settings>) -> Agent {
        let mut agent = Agent::new(model, settings);
        agent.session_rules = self.session_rules.lock().unwrap().clone();
        agent
    }

    /// REQ-175 FR-175-11：攜帶 settings 的建構子，供正式 agent 組裝使用。
    pub fn with_settings(
        subagent_manager: Arc<SubagentManager>,
        settings: Arc<Settings>,
    ) -> Self {
        let model = Arc::new(Mutex::new(default_model(&settings)));
        Self {
            settings: Some(settings.clone()),
            subagent_manager,
            model,
            session_rules: Mutex::new(crate::session_rules::SessionRules::default()),
            forward_subagent_text: false,
            event_forwarder: None,
            parent_tool_use_id: Arc::new(Mutex::new(None)),
            render_events: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            parent_plugins: Mutex::new(Vec::new()),
            parent_has_skill: Mutex::new(true),
            parent_mcp: Mutex::new(None),
            parent_plan_mode: Mutex::new(None),
            agent_group_id: Arc::new(Mutex::new(None)),
            parent_session_id: Arc::new(Mutex::new(None)),
        }
    }

    /// REQ-071: set the event forwarder (called for each forwarded subagent event).
    pub fn set_event_forwarder(&mut self, f: Arc<dyn Fn(Value) + Send + Sync>) {
        self.event_forwarder = Some(f);
    }

    /// D-037：設定 subagent 使用的 model（父 agent `run()` 時同步）。
    pub fn set_model(&self, model: Arc<dyn Model>) {
        *self.model.lock().unwrap() = model;
    }

    /// REQ-291：父 agent 每次執行前同步，見 `Agent::tools_for_run`。
    pub(crate) fn set_parent_plugins(&self, plugins: Vec<LoadedPluginSet>, has_skill: bool) {
        *self.parent_plugins.lock().unwrap() = plugins;
        *self.parent_has_skill.lock().unwrap() = has_skill;
    }

    /// D-292：父 agent 每次執行前同步其 MCP session，子代理據此取得 MCP 工具。
    pub(crate) fn set_parent_mcp(&self, mcp: Option<Arc<crate::tool::McpSession>>) {
        *self.parent_mcp.lock().unwrap() = mcp;
    }

    /// D-111：主迴圈在標記 Agent tool_use 時同步父 session id，供子代理
    /// `tool_progress` 事件使用。
    pub(crate) fn set_parent_session_id(&self, id: String) {
        *self.parent_session_id.lock().unwrap() = Some(id);
    }

    /// D-285：由主迴圈在呼叫前設定，與互動模式的工具顯示一致。
    pub fn set_render_tool_events(&self, on: bool) {
        self.render_events.store(on, std::sync::atomic::Ordering::Relaxed);
    }

    /// REQ-071: set the parent_tool_use_id before invoke.
    pub fn set_parent_tool_use_id(&self, id: String) {
        *self.parent_tool_use_id.lock().unwrap() = Some(id);
    }

    /// D-111：設定本 turn 的 agent_group_id（`agent_<助手訊息 id>`），僅於首次設定，
    /// 其後續複用；下一 turn 由外部重置為 None。
    pub(crate) fn set_agent_group_id(&self, id: Option<String>) {
        *self.agent_group_id.lock().unwrap() = id;
    }

    /// D-111：agent_group_id 是否尚未設定（None），供外部判斷是否為本 turn 首個 Agent。
    pub(crate) fn agent_group_id_is_none(&self) -> bool {
        self.agent_group_id.lock().unwrap().is_none()
    }

}

/// D-084 Redo（REQ-035 FR-035-04／AC-035-17）：解析子代理執行用的模型。
/// 類型定義有 `model` 時使用之，仍須通過 availableModels／deniedModels（REQ-175
/// FR-175-11）；不套用 validate_args 的 sonnet／opus／haiku／fable 白名單。
/// 未設定時沿用父 agent 模型（D-037）。
fn subagent_model(
    subagent_manager: &SubagentManager,
    subagent_type: &str,
    parent_model: Arc<dyn Model>,
    settings: &Settings,
) -> Result<Arc<dyn Model>, Error> {
    let type_model: Option<String> = subagent_manager
        .get_agent_type(subagent_type)
        .and_then(|t| t.model);
    match type_model.as_deref() {
        Some(name) => {
            if !settings.model_allowed(name) {
                return Err(anyhow::anyhow!(format!(
                    "subagent 類型 '{subagent_type}' 的 model '{name}' 不被允許{}",
                    settings
                        .model_reject_message(name)
                        .map(|m| format!(": {m}"))
                        .unwrap_or_default()
                )));
            }
            Ok(Arc::new(crate::model_access::anthropic(
                settings,
                name.to_string(),
            )))
        }
        None => Ok(parent_model),
    }
}

impl AgentTool {
    /// `Agent(<名稱>)` deny 規則（REQ-332 FR-332-10）；設定未注入時為空。
    fn deny_rules(&self) -> Vec<String> {
        self.settings.as_ref().map(|s| s.permissions.deny.clone()).unwrap_or_default()
    }

    /// 目前可見的代理（未被 deny）：schema 列舉與清單文字共用。
    fn visible_types(&self) -> Vec<AgentType> {
        listing::visible(&self.subagent_manager, &self.deny_rules())
    }
}

#[async_trait]
impl Tool for AgentTool {
    fn name(&self) -> String {
        "Agent".to_string()
    }

    fn description(&self) -> String {
        "Launch a new agent to handle complex, multi-step tasks. Each agent type has specific capabilities and tools available to it.".to_string()
    }

    /// 副本／Agent 工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Task 系列）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        let visible = self.visible_types();
        let mut schema = json!({
            "type": "object",
            "properties": {
                "description": {
                    "type": "string",
                    "description": "A short (3-5 word) description of the task"
                },
                "prompt": {
                    "type": "string",
                    "description": "The task for the agent to perform"
                },
                "subagent_type": {
                    "type": "string",
                    // D-050：由實際登記清單產生（內建＋使用者自訂）；REQ-332 FR-332-09：被 deny 的不列。
                    "enum": visible.iter().map(|t| t.name.clone()).collect::<Vec<_>>(),
                    "description": format!(
                        "The type of specialized agent to use for this task (default: {})\nAvailable agent types:\n{}",
                        DEFAULT_SUBAGENT_TYPE,
                        listing::list_text(&visible)
                    )
                },
                "model": {
                    "type": "string",
                    "enum": ["sonnet", "opus", "haiku", "fable"],
                    "description": "Optional model override for this agent"
                },
                "effort": {
                    "type": "string",
                    "enum": ["low", "medium", "high", "xhigh", "max"],
                    "description": "Reasoning effort for this agent"
                },
                "isolation": {
                    "type": "string",
                    "enum": ["worktree", "remote"],
                    "description": "Isolation mode"
                }
            },
            "required": ["description", "prompt"],
            "additionalProperties": false
        });
        // 全部代理都被 deny 時不輸出空的 enum（部分模型端點拒絕空列舉，REQ-332 FR-332-09）。
        if visible.is_empty() {
            if let Some(props) = schema.get_mut("properties").and_then(|p| p.get_mut("subagent_type")).and_then(|v| v.as_object_mut()) {
                props.remove("enum");
            }
        }
        schema
    }

    fn validate_args(&self, args: &Value) -> Result<(), String> {
        // Check required fields
        if !args.get("description").map_or(false, |v| v.is_string()) {
            return Err("Invalid description: missing required field. Expected: non-empty string".to_string());
        }
        if !args.get("prompt").map_or(false, |v| v.is_string()) {
            return Err("Invalid prompt: missing required field. Expected: non-empty string".to_string());
        }

        // Check subagent_type
        if let Some(subagent_type) = args.get("subagent_type").and_then(|v| v.as_str()) {
            // D-050：與 schema enum 同一來源（SubagentManager 登記清單）。
            if self.subagent_manager.get_agent_type(subagent_type).is_none() {
                // 錯誤列出的名稱與 schema 列舉同一來源，被 deny 的代理不列（REQ-332 FR-332-09）。
                let names: Vec<String> = self.visible_types().iter().map(|t| t.name.clone()).collect();
                return Err(format!(
                    "Invalid subagent_type: {}. Expected one of [{}]",
                    subagent_type,
                    names.join(", ")
                ));
            }
        }

        // REQ-332 AC-332-07（B3）：套用 tools 與 disallowedTools 後沒有任何可用工具時拒絕，不送子代理請求。
        let type_name = args.get("subagent_type").and_then(|v| v.as_str()).unwrap_or(DEFAULT_SUBAGENT_TYPE);
        // REQ-332 B5：`Agent(<名稱>)` deny 規則擋下時回錯誤，不送子代理請求。
        if let Some(rule) = listing::denied_by(&self.deny_rules(), type_name) {
            return Err(format!("Agent type '{type_name}' has been denied by permission rule '{rule}'."));
        }
        if let Some(def) = self.subagent_manager.get_agent_type(type_name) {
            let mcp_names: std::collections::HashSet<String> = self
                .parent_mcp
                .lock()
                .map(|m| m.clone())
                .unwrap_or(None)
                .map(|m| m.tools().iter().map(|t| oh_my_moda_config::tool_names::canonical(&t.name())).collect())
                .unwrap_or_default();
            let settings = self.settings.clone();
            let usable = |n: &str| {
                let builtin_ok = oh_my_moda_config::tool_names::is_builtin(n)
                    && !settings.as_deref().is_some_and(|s| oh_my_moda_config::tool_rules::builtin_fully_denied(s, n));
                builtin_ok || mcp_names.contains(&oh_my_moda_config::tool_names::canonical(n))
            };
            if crate::subagent::tool_filter::no_usable_tools(&def.tools, def.disallowed_tools.as_deref(), usable) {
                return Err(format!(
                    "Agent '{type_name}' would be spawned with zero tools — refusing. Its tools and disallowedTools leave no usable tool; fix the agent definition."
                ));
            }
        }

        // Check model
        if let Some(model) = args.get("model").and_then(|v| v.as_str()) {
            let valid_models = ["sonnet", "opus", "haiku", "fable"];
            if !valid_models.contains(&model) {
                return Err(format!(
                    "Invalid model: {}. Expected: 'sonnet', 'opus', 'haiku', or 'fable'",
                    model
                ));
            }
            // REQ-175 FR-175-11：subagent 的 model 參數同受 availableModels／deniedModels
            // 約束；違規 → 拒絕該次 spawn（含允許清單），主 session 不受影響。
            if let Some(settings) = &self.settings {
                if !settings.model_allowed(model) {
                    let detail = settings
                        .model_reject_message(model)
                        .unwrap_or_else(|| format!("模型 '{model}' 不被允許"));
                    return Err(format!(
                        "subagent 模型 '{}' 不被允許，已拒絕 spawn。{}",
                        model, detail
                    ));
                }
            }
        }

        // Check effort
        if let Some(effort) = args.get("effort").and_then(|v| v.as_str()) {
            let valid_efforts = ["low", "medium", "high", "xhigh", "max"];
            if !valid_efforts.contains(&effort) {
                return Err(format!(
                    "Invalid effort: {}. Expected: 'low', 'medium', 'high', 'xhigh', or 'max'",
                    effort
                ));
            }
        }

        // Check isolation
        if let Some(isolation) = args.get("isolation").and_then(|v| v.as_str()) {
            let valid_isolations = ["worktree", "remote"];
            if !valid_isolations.contains(&isolation) {
                return Err(format!(
                    "Invalid isolation: {}. Expected: 'worktree' or 'remote'",
                    isolation
                ));
            }
        }

        Ok(())
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        // Validate arguments before invoking
        if let Err(e) = self.validate_args(&args) {
            return Err(anyhow::anyhow!(e));
        }
        // D-293：巢狀深度達上限時拒絕 spawn，回工具錯誤（is_error），不建立子代理。
        if depth::at_limit() {
            return Err(anyhow::anyhow!(
                "子代理巢狀深度超過上限（{}），已拒絕 spawn。",
                depth::MAX_NESTED_DEPTH
            ));
        }
        let prompt = args
            .get("prompt")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'prompt' parameter"))?;
        let subagent_type = args
            .get("subagent_type")
            .and_then(|v| v.as_str())
            .unwrap_or(DEFAULT_SUBAGENT_TYPE)
            .to_string();

        let parent_id = self.parent_tool_use_id.lock().unwrap().clone();

        // Create subagent and enqueue prompt for registry compatibility
        let target = ForwardTarget::AgentType {
            agent_type: subagent_type.clone(),
            prompt: prompt.to_string(),
            task_id: None,
            metadata: None,
        };

        let result = self.subagent_manager.clone().forward(target).await?;

        if let Some(subagent_id) = result.get("subagent_id").and_then(|v| v.as_str()) {
            let subagent_id = Uuid::parse_str(subagent_id)?;
            let _running = self.subagent_manager.running(subagent_id); // 結束後不再計入模式列

            // Drain and process the messages for this subagent to get the prompt
            let messages = self.subagent_manager.drain_messages(&subagent_id);
            if messages.is_empty() {
                return Err(Error::msg("No messages queued for subagent"));
            }
            let queued_prompt = &messages[0];

            let mut exec_agent = self.build_exec_subagent(&subagent_type)?;

            // REQ-071: when forward_subagent_text is enabled and we have a parent
            // tool_use id, forward the subagent's assistant events to the main sink,
            // tagged with parent_tool_use_id.
            if self.forward_subagent_text && parent_id.is_some() {
                let parent = parent_id.clone();
                let forwarder = self.event_forwarder.clone();
                exec_agent.event_sink = std::sync::Mutex::new(Some(Box::new(move |event: serde_json::Value| {
                    // D-111：subagent 內部的工具不送心跳。
                    if event.get("type").and_then(|t| t.as_str()) == Some("tool_progress") {
                        return;
                    }
                    let mut event = event;
                    if let Some(msg) = event.get_mut("message") {
                        msg["parent_tool_use_id"] = json!(parent);
                    }
                    // SA-039：對標 Claude Code SDK 訊息，parent_tool_use_id 在事件頂層。
                    event["parent_tool_use_id"] = json!(parent);
                    if let Some(f) = &forwarder {
                        f(event);
                    }
                })));
            }

            // Execute the prompt to get the subagent's output. D-111：以 subagent_request
            // 標記子代理執行，讓重試時送出 `tool_progress`（含 `subagent_retry`）；
            // 恢復後再送一則不含 `subagent_retry` 的 `tool_progress`（重試用盡時不送）。
            return self.run_subagent(
                &mut exec_agent,
                queued_prompt,
                &parent_id,
                &subagent_type,
                &subagent_id,
            ).await;
        } else {
            Err(Error::msg("Failed to create subagent"))
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    /// REQ-071／SA-039：`Tool` trait hook to configure forwarding from the CLI.
    /// 必須實作在 `impl Tool` 內：CLI 透過 `&mut dyn Tool` 呼叫，放在 inherent
    /// impl 會落到 trait 預設的 no-op，旗標永不生效。
    fn set_forward_subagent_text(
        &mut self,
        v: bool,
        forwarder: Option<std::sync::Arc<dyn Fn(serde_json::Value) + Send + Sync>>,
    ) {
        self.forward_subagent_text = v;
        if let Some(f) = forwarder {
            self.event_forwarder = Some(f);
        }
    }
}

/// D-111：以 subagent_request 標記子代理執行，讓重試時送出 `tool_progress`（含 `subagent_retry`）；
/// 恢復後再送一則不含 `subagent_retry` 的 `tool_progress`（重試用盡時不送）。
impl AgentTool {
    /// 建立子代理執行用的 Agent：解析模型、沿用父權限模式、套用代理檔的 permission_mode、
    /// 並設定子代理相關屬性（D-313、SA-381、D-084、D-292）。
    fn build_exec_subagent(&self, subagent_type: &str) -> Result<Agent, Error> {
        let settings = self.settings.as_ref().unwrap().clone();
        let model = subagent_model(&self.subagent_manager, subagent_type, self.model.lock().unwrap().clone(), &settings)?;
        let mut exec_agent = self.new_subagent(model, settings.clone()); // D-313：沿用父模式、無計畫模式工具；SA-355：沿用父 session_rules
        // SA-381：套用代理檔的 permission_mode（與 agent.rs::build_exec_agent 共用 agent_mode::apply_permission_mode）。
        if let Some(def) = self.subagent_manager.get_agent_type(subagent_type) {
            crate::subagent::agent_mode::apply_permission_mode(&mut exec_agent, &def, &settings);
            exec_agent.max_turns = def.max_turns; // SA-381 裁決 7：子代理上限取 min(既有上限, maxTurns)
        }
        exec_agent.subagent_manager = self.subagent_manager.clone();
        exec_agent.set_default_agent_type(Some(subagent_type.to_string()));
        exec_agent.is_subagent = true;
        exec_agent.render_tool_events = self.render_events.load(std::sync::atomic::Ordering::Relaxed);
        exec_agent.inherit_skills(self.parent_plugins.lock().unwrap().clone(), *self.parent_has_skill.lock().unwrap());
        // D-292：沿用父代理的 MCP 工具，再由 tool_filter 套用類型白名單（D-084）。
        // 不設定 `exec_agent.mcp`：loop 的 mcp_refresh 會把全部 MCP 工具重新加回，繞過白名單。
        let mcp = self.parent_mcp.lock().unwrap().clone();
        mcp.iter().for_each(|mcp| mcp.offer_in(&mut exec_agent.tools));
        crate::subagent::tool_filter::apply_with(&mut exec_agent, mcp.as_deref());
        Ok(exec_agent)
    }

    async fn run_subagent(
        &self,
        exec_agent: &mut Agent,
        queued_prompt: &str,
        parent_id: &Option<String>,
        subagent_type: &str,
        subagent_id: &uuid::Uuid,
    ) -> anyhow::Result<serde_json::Value> {
        let session_id = crate::retry_event::main_session()
            .or_else(|| exec_agent.event_session_id.clone())
            .or_else(|| self.parent_session_id.lock().unwrap().clone())
            .or_else(|| exec_agent.session_id.map(|s| s.to_string()))
            .unwrap_or_default();
        // D-111：tool_use_id 為本 turn 共用的 agent_group_id（`agent_<助手訊息 id>`），
        // 平行子代理共用同一個值；沒有 group_id 時退回以 parent_id 構建。
        let tool_use_id = self
            .agent_group_id
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_else(|| format!("agent_{}", parent_id.clone().unwrap_or_default()));
        let retry_ctx = crate::retry_event::SubagentRetryCtx {
            parent_tool_use_id: parent_id.clone().unwrap_or_default(),
            subagent_type: subagent_type.to_string(),
            agent_id: subagent_id.to_string(),
            tool_use_id,
            session_id,
            started_at: Instant::now(),
            retried: Arc::new(AtomicBool::new(false)),
        };
        // D-284：子代理在自己的執行單元內，EnterWorktree 只改寫它自己的目錄與狀態。
        // D-293：深度 +1 的範圍包住整個子代理執行（錯誤與取消時自動還原）。
        // 子代理 future 放堆上（Box::pin），避免每層巢狀 future 把狀態內嵌進 invoke() 的堆疊框。
        // SA-191：with_subagent_starter 讓子代理啟動的背景任務登記為 Starter::Subagent；
        // SubagentRunGuard Drop 時停止其背景任務，主對話的不受影響（lead 督導 B-7、T4）。
        let _guard = SubagentRunGuard::new(*subagent_id);
        let child = Box::pin(exec_agent.run(queued_prompt.to_string(), None));
        let run = Box::pin(tasks::with_subagent_starter(*subagent_id, crate::retry_event::subagent_request(
            retry_ctx.clone(),
            child,
        )));
        let agent_output = depth::scope_child(crate::tool::worktree_access::state::scope_unit(run)).await?;

        Ok(serde_json::json!({
            "output": agent_output,
            "subagent_id": subagent_id,
            "agent_type": subagent_type,
            "status": "completed"
        }))
    }
}

