//! hook 取代的工具結果：驗證結構，再換成 ommd 給模型的格式（SA-346；REQ-309 FR-309-12）。
//!
//! hook 收到與給出的都是 [`super::response`] 的形狀。必要欄位只限 ommd 一定會提供的，
//! 因此「讀進來、改內容、寫回去」的 hook 一定有效。給模型的內容只取自 hook 給的值與 [`Kept`]，
//! 原本結果的其他欄位可能指向或包含未遮蔽的完整輸出，一律不保留。

use crate::tool::mcp::McpServerTool;
use crate::tool::read::page;
use crate::tool::{bash, Tool};
use oh_my_moda_hooks::{claude_tool_name, OutputRewrite};
use serde_json::{json, Value};

const ABORTED: &str = "<error>Command was aborted before completion</error>";

/// 原本的結果中仍告訴模型的部分，都不是工具輸出的內容。
pub(super) struct Kept {
    /// Bash 的結束碼。
    status: Option<Value>,
    /// Read 只回傳了檔案的一部分；原本的提示文字不保留。
    partial: bool,
}

impl Kept {
    pub(super) fn new(result: &Value) -> Self {
        Self { status: result.get("status").cloned(), partial: result.get("notice").is_some() }
    }
}

/// 取代後給模型的結果。
pub(in crate::loop_) struct Rewritten {
    pub(in crate::loop_) text: String,
    /// hook 表示命令沒有執行完，模型收到的是錯誤。
    pub(in crate::loop_) aborted: bool,
}

/// 欄位的位置、是否必要、值的檢查。
type Field = (&'static str, bool, fn(&Value) -> bool);

const BASH: &[Field] = &[
    ("/stdout", true, Value::is_string),
    ("/stderr", true, Value::is_string),
    ("/interrupted", true, Value::is_boolean),
    ("/isImage", false, Value::is_boolean),
    ("/backgroundTaskId", false, Value::is_string),
    ("/backgroundOutputPath", false, Value::is_string),
];
const READ: &[Field] = &[
    ("/type", true, |v| v == "text"),
    ("/file/filePath", true, Value::is_string),
    ("/file/content", true, Value::is_string),
    ("/file/numLines", true, Value::is_u64),
    ("/file/startLine", true, Value::is_u64),
    ("/file/totalLines", false, Value::is_u64),
];
const WRITE: &[Field] = &[
    ("/type", true, |v| v == "create" || v == "update"),
    ("/filePath", true, Value::is_string),
    ("/content", true, Value::is_string),
];
const EDIT: &[Field] =
    &[("/filePath", true, Value::is_string), ("/oldString", true, Value::is_string), ("/newString", true, Value::is_string)];
const GLOB: &[Field] = &[("/filenames", true, is_strings), ("/numFiles", true, Value::is_u64)];
const GREP: &[Field] = &[
    ("/mode", false, |v| v == "content"),
    ("/numFiles", true, Value::is_u64),
    ("/filenames", true, is_strings),
    ("/content", true, Value::is_string),
];

fn is_strings(value: &Value) -> bool {
    value.as_array().is_some_and(|items| items.iter().all(Value::is_string))
}

fn is_mcp(name: &str) -> bool {
    name.starts_with("mcp__")
}

/// 最後一個有效的取代內容，與其餘無效者的警告。
pub(super) fn select(name: &str, rewrites: Vec<OutputRewrite>) -> (Option<Value>, Vec<String>) {
    let (mut accepted, mut refused) = (None, Vec::new());
    for rewrite in rewrites {
        match check(name, &rewrite) {
            Ok(()) => accepted = Some(rewrite.value),
            Err(problem) => refused.push(rewrite.warning(&problem)),
        }
    }
    (accepted, refused)
}

/// `Err` 是不採用的原因，只含欄位名稱。
fn check(name: &str, rewrite: &OutputRewrite) -> Result<(), String> {
    if is_mcp(name) {
        return Ok(());
    }
    let tool = claude_tool_name(name);
    if rewrite.mcp_only() {
        return Err(format!("it only applies to MCP tools, not {tool}"));
    }
    let fields = match name {
        "bash" => BASH,
        "read" => READ,
        "write" => WRITE,
        "edit" => EDIT,
        "glob" => GLOB,
        "grep" => GREP,
        _ => return Err(format!("replacing the output of {tool} is not supported")),
    };
    if !rewrite.value.is_object() {
        return Err(format!("the value for {tool} must be an object with the fields of tool_response"));
    }
    let wrong = mismatches(fields, &rewrite.value);
    if !wrong.is_empty() {
        return Err(format!("missing or invalid fields for {tool}: {}", wrong.join(", ")));
    }
    Ok(())
}

/// 缺少或型別不符的欄位；`null` 視同沒有。
fn mismatches(fields: &[Field], value: &Value) -> Vec<String> {
    let wrong = fields.iter().filter(|(at, required, valid)| match value.pointer(at) {
        None | Some(Value::Null) => *required,
        Some(found) => !valid(found),
    });
    wrong.map(|(at, ..)| at[1..].replace('/', ".")).collect()
}

/// 把通過 [`select`] 的內容換成 ommd 給模型的格式，並套用該工具的長度上限。
pub(super) fn build(tool: Option<&dyn Tool>, name: &str, value: &Value, kept: &Kept) -> Rewritten {
    let result = match name {
        "bash" => bash_result(value, kept),
        "read" => read_result(&value["file"], kept),
        "write" if value["type"] == "create" => done(format!("File created successfully at: {}", text(value, "filePath"))),
        "write" | "edit" => done(format!("The file {} has been updated successfully.", text(value, "filePath"))),
        "glob" => json!({"files": value["filenames"]}),
        "grep" => {
            let content = text(value, "content");
            let matches: Vec<&str> = if content.is_empty() { Vec::new() } else { content.split('\n').collect() };
            json!({"matches": matches})
        }
        _ => {
            let result = json!({"content": mcp_content(name, value)});
            match tool.and_then(|t| t.as_any().downcast_ref::<McpServerTool>()) {
                Some(tool) => tool.limit(result),
                None => result,
            }
        }
    };
    Rewritten { text: result.to_string(), aborted: name == "bash" && value["interrupted"] == true }
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn done(message: String) -> Value {
    json!({"success": true, "message": message})
}

fn bash_result(value: &Value, kept: &Kept) -> Value {
    let (task, output_file) = (value["backgroundTaskId"].as_str(), value["backgroundOutputPath"].as_str());
    let aborted = value["interrupted"] == true;
    let (mut stdout, mut stderr) = bash::limit_text(text(value, "stdout").to_string(), text(value, "stderr").to_string());
    if aborted {
        let separator = if stderr.is_empty() || stderr.ends_with('\n') { "" } else { "\n" };
        stderr = format!("{stderr}{separator}{ABORTED}");
    } else if stdout.is_empty() && stderr.is_empty() && task.is_none() {
        stdout = "(Bash completed with no output)".to_string();
    }
    let mut out = json!({"stdout": stdout, "stderr": stderr});
    if let Some(status) = &kept.status {
        out["status"] = status.clone();
    }
    if let Some(task) = task {
        out["task_id"] = json!(task);
        out["message"] = json!("The command is running in the background.");
    }
    if let Some(path) = output_file {
        out["output_file"] = json!(path);
    }
    out
}

fn read_result(file: &Value, kept: &Kept) -> Value {
    let number = |key: &str| file[key].as_u64();
    let (start, lines) = (number("startLine").unwrap_or(1), number("numLines").unwrap_or(0));
    let content = text(file, "content");
    if content.is_empty() && lines == 0 {
        return json!({"content": page::no_content(start, number("totalLines"))});
    }
    let mut out = json!({"content": page::number_lines(content, start)});
    if kept.partial {
        let next = start.saturating_add(lines);
        out["notice"] = json!(format!("PARTIAL view: the file has more lines. To continue, call read with offset={next}."));
    }
    out
}

/// 字串與內容區塊陣列原樣採用，其他值以 JSON 文字表示（同 Claude Code）。
fn mcp_content(name: &str, value: &Value) -> Value {
    let block = |text: String| json!([{"type": "text", "text": text}]);
    match value {
        Value::Array(blocks) if !blocks.is_empty() => value.clone(),
        Value::String(text) if !text.is_empty() => block(text.clone()),
        Value::Null | Value::Array(_) | Value::String(_) => block(format!("({name} completed with no output)")),
        _ => block(value.to_string()),
    }
}

#[cfg(test)]
mod tests;
