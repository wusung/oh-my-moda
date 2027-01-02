//! `Skill` 工具（REQ-291 B 節）：讓模型載入技能的 SKILL.md 內文。
//!
//! 只回傳指示文字，不執行技能目錄內的 `run.sh`／`script`（FR-291-15）。`invoke` 回傳
//! 結構化結果；工具結果之後的 user 文字由 `loop_::skill_call` 送出。

mod arguments;
mod binding;
mod cli_commands;
pub(crate) mod launch;
mod messages;

pub(crate) use messages::{already_loaded, needs_approval, BLOCKED_BY_RULES, CONTENT_PREFIX};

use crate::skill_catalog::{SkillCatalog, SkillEntry};
use self::launch::Launch;
use crate::skill_listing::ListingCache;
use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::{Arc, Mutex};

pub const SKILL_TOOL_NAME: &str = "Skill";

const DESCRIPTION: &str = "Load a skill: a packaged set of instructions for a particular kind of task.\n\n\
- First check the list of available skills in the conversation. When the task matches one, call this tool before starting the work.\n\
- Only use a name from that list, or a name the user typed explicitly (for example `/name`). Never guess names. Plugin skills are named `plugin:skill`.\n\
- `args` optionally passes arguments to the skill.\n\
- After the skill loads, its instructions follow the tool result; follow them.\n\
- Built-in CLI commands such as /help or /clear are not skills.";

/// 一次成功的載入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SkillLaunch {
    pub name: String,
    pub args: String,
    /// 工具結果之後送出的全文。
    pub content: String,
}

/// 可呼叫的技能與本次呼叫的資訊（供權限判斷）。
pub(crate) struct SkillCall {
    pub skill: SkillEntry,
    pub invoked: String,
    pub args: String,
}

impl SkillCall {
    /// 工具結果；`content` 是送給模型的全文。
    pub(crate) fn loaded(&self, content: String) -> Value {
        json!({"skill": self.skill.name, "args": self.args, "content": content})
    }
}

/// 目錄由 `Agent::tools_for_run` 於每次執行前更新。
#[derive(Default)]
pub struct SkillTool {
    catalog: Mutex<Arc<SkillCatalog>>,
    /// 由此目錄產生的技能清單。
    pub(crate) listing: ListingCache,
    /// 子代理所屬的主會話 id（`inherit_skills` 設定），供 `${CLAUDE_SESSION_ID}` 使用。
    parent_session: Mutex<Option<String>>,
}

impl SkillTool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_catalog(&self, catalog: Arc<SkillCatalog>) {
        *self.catalog.lock().unwrap() = catalog;
    }

    pub(crate) fn catalog(&self) -> Arc<SkillCatalog> {
        self.catalog.lock().unwrap().clone()
    }

    /// 解析呼叫；不可呼叫時回傳要給模型的錯誤文字。
    pub(crate) fn resolve_call(&self, args: &Value) -> Result<SkillCall, String> {
        let invoked = args.get("skill").and_then(Value::as_str).unwrap_or_default().trim();
        let invoked = invoked.strip_prefix('/').unwrap_or(invoked);
        if invoked.is_empty() {
            return Err("Missing or invalid 'skill' parameter".to_string());
        }
        let catalog = self.catalog();
        match catalog.resolve(invoked) {
            Some(skill) => {
                if skill.disable_model_invocation {
                    return Err(messages::model_invocation_disabled(&skill.name));
                }
                if !skill.skill_override.model_invocable() {
                    return Err(messages::disabled_by_override(&skill.name));
                }
                Ok(SkillCall {
                    skill: skill.clone(),
                    invoked: invoked.to_string(),
                    args: args.get("args").and_then(Value::as_str).unwrap_or_default().trim().to_string(),
                })
            }
            None => {
                // 裸名若對應多個外掛技能（<外掛>:<技能>）：回報歧義，列出全部完全比對。
                let ambiguous = catalog.ambiguous_plugin_names(invoked);
                if ambiguous.len() >= 2 {
                    return Err(format!(
                        "Unknown skill: {invoked}. Several skills match that name: {} — invoke one by its full name.",
                        ambiguous.join(", ")
                    ));
                }
                return Err(if cli_commands::is_builtin(invoked) {
                    messages::builtin_command(invoked)
                } else {
                    messages::unknown(invoked)
                });
            }
        }
    }
}

/// 從 [`SkillTool::invoke`] 的結果取回載入內容。
pub(crate) fn launch_from_result(result: &Value) -> Option<SkillLaunch> {
    let field = |key: &str| result.get(key).and_then(Value::as_str).map(str::to_string);
    Some(SkillLaunch { name: field("skill")?, args: field("args")?, content: field("content")? })
}

/// 成功時的 `tool_result` 文字。
pub(crate) fn launch_text(name: &str) -> String {
    messages::launching(name)
}

#[async_trait]
impl Tool for SkillTool {
    fn name(&self) -> String {
        SKILL_TOOL_NAME.to_string()
    }

    fn description(&self) -> String {
        DESCRIPTION.to_string()
    }

    /// 核准與否依技能而定，由 `AgenticLoop::skill_permission` 判斷。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "skill": {"type": "string", "description": "Name of a skill from the list of available skills"},
                "args": {"type": "string", "description": "Optional arguments for the skill"}
            },
            "required": ["skill"],
            "additionalProperties": false
        })
    }

    /// 在 agent 之外呼叫時不執行內嵌命令，保留原文；agent 用 `AgenticLoop::load_skill`。
    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let call = self.resolve_call(&args).map_err(anyhow::Error::msg)?;
        Ok(call.loaded(Launch::new(&call.skill, &call.args).literal()))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[cfg(test)]
mod tests;
