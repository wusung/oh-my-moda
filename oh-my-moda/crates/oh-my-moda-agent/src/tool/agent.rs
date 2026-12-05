use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use anyhow::{Error, Result};
use oh_my_moda_config::settings::Settings;

/// Tool for launching a new agent to handle complex, multi-step tasks.
pub struct AgentTool {
    /// REQ-175 FR-175-11：注入後，subagent 的 `model` 參數須通過
    /// availableModels／deniedModels 檢查；未注入（None）時僅保留既有列舉校驗。
    settings: Option<Arc<Settings>>,
}

impl AgentTool {
    pub fn new() -> Self {
        Self { settings: None }
    }

    /// REQ-175 FR-175-11：攜帶 settings 的建構子，供正式 agent 組裝使用。
    pub fn with_settings(settings: Arc<Settings>) -> Self {
        Self {
            settings: Some(settings),
        }
    }
}

#[async_trait]
impl Tool for AgentTool {
    fn name(&self) -> &'static str {
        "Agent"
    }

    fn description(&self) -> &'static str {
        "Launch a new agent to handle complex, multi-step tasks. Each agent type has specific capabilities and tools available to it."
    }

    fn input_schema(&self) -> Value {
        json!({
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
                    "enum": ["fork", "claude", "claude-code-guide", "explore", "general-purpose", "plan", "statusline-setup"],
                    "description": "The type of specialized agent to use for this task"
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
        })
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
            let valid_types = ["fork", "claude", "claude-code-guide", "explore", "general-purpose", "plan", "statusline-setup"];
            if !valid_types.contains(&subagent_type) {
                return Err(format!(
                    "Invalid subagent_type: {}. Expected: 'fork' or one of [{}]",
                    subagent_type,
                    valid_types.join(", ")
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

        // Placeholder for actual agent creation logic
        Ok(json!({
            "status": "Agent tool invoked successfully",
            "args": args
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}