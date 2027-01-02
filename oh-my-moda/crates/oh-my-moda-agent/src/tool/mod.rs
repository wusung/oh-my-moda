pub mod bash;
pub mod read;
pub mod read_fence;
pub mod sandbox;
pub mod write;
pub mod edit;
pub mod glob;
pub mod grep;
pub mod loss;
pub mod webfetch;
pub mod mcp;
pub mod sendmessage;
pub mod skill;
pub mod structured_output;
pub mod subagent;
pub(crate) mod subagent_run;
pub mod task;
pub mod task_stop;
pub mod todo;
pub mod memory;
pub mod memory_dir;
pub mod notebook_edit;
pub mod output_limit;
pub mod agent;
pub mod ask_user_question;
pub mod enter_plan_mode;
pub mod enter_worktree_tool;
pub mod exit_plan_mode;
pub mod exit_worktree_tool;
pub mod file_access;
pub(crate) mod invalid_args;
#[cfg(test)]
pub(crate) mod test_cwd;
pub mod worktree_access;

pub use memory::MemoryTool;
pub use notebook_edit::NotebookEditTool;
pub use bash::BashTool;
pub use read::ReadTool;
pub use write::WriteTool;
pub use edit::EditTool;
pub use glob::GlobTool;
pub use grep::GrepTool;
pub use loss::Loss;
pub use webfetch::WebFetchTool;
pub use mcp::{McpSession, StartMode};
pub use sendmessage::SendMessageTool;
pub use skill::SkillTool;
pub use subagent::{CreateSubagentTool, GetSubagentTool, ListSubagentsTool, TerminateSubagentTool};
pub use task::{task_create::TaskCreate, task_get::TaskGet, task_list::TaskList, task_update::TaskUpdate};
pub use task_stop::TaskStopTool;
pub use todo::{TodoContext, TodoWrite};
pub use agent::AgentTool;
pub use ask_user_question::AskUserQuestion;
pub use enter_plan_mode::EnterPlanMode;
pub use enter_worktree_tool::EnterWorktreeTool;
pub use exit_plan_mode::ExitPlanMode;
pub use exit_worktree_tool::ExitWorktreeTool;
pub use file_access::FileUse;
pub use oh_my_moda_config::path_rules::{AccessKind, HiddenPaths};

use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use serde_json::{Map};
use std::collections::HashSet;
use std::sync::Arc;

/// Validates the given arguments against the tool's input schema.
///
/// # Arguments
///
/// * `args` - The arguments to validate.
/// * `schema` - The JSON Schema to validate against.
///
/// # Returns
///
/// `Ok(())` if validation passes, otherwise an error message.
pub fn validate_args(args: &Value, schema: &Value) -> Result<(), String> {
    // Check additionalProperties: false
    if let Some(additional_props) = schema.get("additionalProperties") {
        if additional_props == false {
            let allowed_props: HashSet<String> = schema["properties"]
                .as_object()
                .unwrap_or(&Map::new())
                .keys()
                .cloned()
                .collect();
            for key in args.as_object().unwrap_or(&Map::new()).keys() {
                if !allowed_props.contains(key) {
                    return Err(format!("Unexpected argument: '{}'", key));
                }
            }
        }
    }
    Ok(())
}

/// REQ-195：`CLAUDE_CODE_ENABLE_TASKS=0` 或 `OMD_ENABLE_TASKS=0` 時只保留 `todowrite`；
/// 未設 `=0` 時由四項 Task 工具取代 `todowrite` 註冊於預設會話。
pub fn tasks_enabled() -> bool {
    std::env::var("OMD_ENABLE_TASKS").map_or(true, |v| v != "0")
        && std::env::var("CLAUDE_CODE_ENABLE_TASKS").map_or(true, |v| v != "0")
}

/// 預設會話的任務工具集（`get_ommd_default_tools` 呼叫）。
/// 設了 `*_ENABLE_TASKS=0` 時只保留 `todowrite`，不註冊四項 Task 工具。
pub fn default_task_tools() -> Vec<Arc<dyn Tool>> {
    if tasks_enabled() {
        vec![
            Arc::new(TaskCreate::new()),
            Arc::new(TaskGet::new()),
            Arc::new(TaskList::new()),
            Arc::new(TaskUpdate::new()),
        ]
    } else {
        vec![Arc::new(TodoWrite::new())]
    }
}

/// 依名稱實例化任務工具（`--tools` / `settings.tools` 路徑）；未設 `=0` 時才認得。
pub fn task_tool_by_name(name: &str) -> Option<Arc<dyn Tool>> {
    if !tasks_enabled() {
        return None;
    }
    match name {
        "taskcreate" => Some(Arc::new(TaskCreate::new())),
        "taskget" => Some(Arc::new(TaskGet::new())),
        "tasklist" => Some(Arc::new(TaskList::new())),
        "taskupdate" => Some(Arc::new(TaskUpdate::new())),
        _ => None,
    }
}

/// The trait that defines the interface for a tool.
#[async_trait]
pub trait Tool: Send + Sync {
    /// The name of the tool (dynamic for per-server MCP tools such as
    /// `mcp__<server>__<tool>`).
    fn name(&self) -> String;
    /// A description of what the tool does.
    fn description(&self) -> String;
    /// The JSON Schema of the tool's parameters.
    ///
    /// # Returns
    ///
    /// A JSON Value representing the OpenAPI-compatible JSON Schema for the tool's parameters.
    fn input_schema(&self) -> Value {
        // Default implementation returns an empty object schema
        json!({
            "type": "object",
            "properties": {}
        })
    }
    /// Validates the given arguments against the tool's input schema.
    fn validate_args(&self, args: &Value) -> Result<(), String> {
        validate_args(args, &self.input_schema())
    }
    /// Invoke the tool with the given arguments.
    ///
    /// # Arguments
    ///
    /// * `args` - The arguments to pass to the tool, as a JSON object.
    ///
    /// # Returns
    ///
    /// The result of the tool execution, as a JSON value.
    async fn invoke(&self, args: Value) -> anyhow::Result<Value>;
    /// 這次呼叫會讓使用者失去什麼（D-249），或會放寬什麼（D-095）；都沒有時為 `None`。只讀取，不改變任何內容。
    /// 有損失的呼叫需要權限，核准畫面會附上說明。參數無效時回 `None`，由 `invoke` 拒絕。
    fn loss(&self, _args: &Value) -> Option<Loss> {
        None
    }
    /// `auto` 模式下必須由本機使用者核准的內容（REQ-189 FR-189-13 `auto` 欄，REGRESS-37f7cf48f Q3）；`None` 照一般流程。
    /// 回傳時不送權限分類器，`-p` 拒絕。核准後改以這一份作為 [`Tool::invoke_approved`] 的 `approved`，不使用 [`Tool::loss`]。
    fn auto_ask(&self, _args: &Value) -> Option<Loss> {
        None
    }
    /// 同 `invoke`；`approved` 是權限判定之前 `loss`（或 `auto_ask`）的結果，也就是使用者核准的內容。
    /// 覆寫 `loss` 的工具執行前必須重新檢查，與 `approved` 不同就拒絕。
    async fn invoke_approved(&self, args: Value, _approved: Option<&Loss>) -> anyhow::Result<Value> {
        self.invoke(args).await
    }
    /// 這次呼叫存取哪個路徑（D-148）。會碰檔案的工具必須覆寫，權限規則才比對得到。
    fn file_use(&self, _args: &Value) -> FileUse {
        FileUse::Undeclared
    }
    /// 同 `invoke`，但結果不得含 `hidden` 的檔案，也不得先讀取再過濾。搜尋與列出類工具必須覆寫。
    async fn invoke_filtered(&self, args: Value, _hidden: &HiddenPaths) -> anyhow::Result<Value> {
        self.invoke(args).await
    }
    /// Downcast the tool to a concrete type.
    fn as_any(&self) -> &(dyn Any + 'static);

    /// REQ-071: configure subagent text forwarding on the Agent tool.
    /// Default implementation is a no-op; only `AgentTool` overrides it.
    fn set_forward_subagent_text(
        &mut self,
        _v: bool,
        _forwarder: Option<std::sync::Arc<dyn Fn(serde_json::Value) + Send + Sync>>,
    ) {
    }

    /// 是否需要使用者權限確認（Manual 模式的逐次 y/n 等）。
    ///
    /// 回傳 `false` 時，造成損失的呼叫（[`Tool::loss`]）仍需要確認。
    ///
    /// 預設 `true`（fail-safe，保守）：未明確覆寫的工具一律走完整權限流程。
    /// 對標 Claude Code 工具表，唯讀或副作用極低的工具（read／glob／grep、
    /// todowrite、Agent／subagent 家族、sendmessage、enter_plan_mode…）應覆寫為 `false`。
    /// `classify_tool` 依此屬性判斷；settings 的 deny／ask 規則仍優先於此屬性
    ///（deny 一律擋，見 `crate::permission::decide`）。
    fn requires_permission(&self) -> bool {
        true
    }

    /// 工具自己宣告只讀取、不改變任何內容（D-314）。plan 模式據此照一般權限規則處理；預設 `false`。
    fn read_only_hint(&self) -> bool {
        false
    }
}

/// 以路徑參數存取單一檔案的工具集，供 `get_ommd_default_tools` 與 `get_tools_by_names` 共用。
pub(crate) fn file_tools() -> Vec<Arc<dyn Tool>> {
    vec![
        Arc::new(ReadTool::new()),
        Arc::new(WriteTool::new()),
        Arc::new(EditTool::new()),
        Arc::new(GlobTool::new()),
        Arc::new(GrepTool::new()),
        Arc::new(NotebookEditTool),
    ]
}