//! `updatedToolOutput`、`updatedMCPToolOutput`：以 hook 的內容取代模型看到的工具結果（SA-346；REQ-309 FR-309-12）。
//!
//! 這裡只判斷欄位是否放在有效的位置；內容是否符合工具的結構由 agent 判斷，它才知道各工具的格式。
//! 無效時每次都警告：這個欄位常用來遮蔽機密，無聲忽略會讓 hook 看似有效。警告不含任何欄位值。
use super::super::decision::parse_stdout_json;
use super::super::stop;
use super::SUCCESS;
use serde_json::Value;

const ANY_TOOL: &str = "updatedToolOutput";
const MCP_ONLY: &str = "updatedMCPToolOutput";

/// 一個 hook 給的取代內容。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputRewrite {
    /// 警告中代表這個 hook 的文字。
    pub hook: String,
    pub field: &'static str,
    pub value: Value,
}

impl OutputRewrite {
    /// 是否只適用於 MCP 工具。
    pub fn mcp_only(&self) -> bool {
        self.field == MCP_ONLY
    }

    /// 不採用時的警告；`problem` 不得含欄位值或工具結果。
    pub fn warning(&self, problem: &str) -> String {
        ignored(SUCCESS, &self.hook, self.field, problem)
    }
}

pub(super) fn ignored(event: &str, hook: &str, field: &str, problem: &str) -> String {
    format!(
        "warning: {event} hook [{hook}]: {field} is ignored: {problem}; \
         the model receives the original tool output unless another hook replaces it"
    )
}

/// 輸出中的取代欄位；兩個都有時採用 `updatedToolOutput`（同 Claude Code）。`Err` 是不採用的原因。
pub(super) fn find(event: &str, stdout: &str) -> Option<(&'static str, Result<Value, String>)> {
    let output = parse_stdout_json(stdout)?;
    let pick = |from: &Value| [ANY_TOOL, MCP_ONLY].into_iter().find_map(|key| Some((key, from.get(key)?.clone())));
    let nested = output.get("hookSpecificOutput").and_then(pick);
    let inside = nested.is_some();
    let (field, value) = nested.or_else(|| pick(&output))?;
    let problem = if event != SUCCESS {
        "the output of a failed tool call cannot be replaced".to_string()
    } else if !inside {
        "it must be inside hookSpecificOutput".to_string()
    } else if output["hookSpecificOutput"]["hookEventName"] != event {
        format!("hookEventName must be \"{event}\"")
    } else if serde_json::from_str::<Value>(stdout.trim()).is_err() {
        "the hook output is not a single JSON object".to_string()
    } else if stop::parse(event, stdout).is_err() {
        "another field of the hook output is invalid".to_string()
    } else {
        return Some((field, Ok(value)));
    };
    Some((field, Err(problem)))
}

#[cfg(test)]
mod tests;
