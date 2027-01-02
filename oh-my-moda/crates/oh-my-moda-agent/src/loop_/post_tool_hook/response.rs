//! 工具結果換成 Claude Code 的 `tool_response`、`error`（SA-346；REQ-309 FR-309-01）。
//!
//! 欄位名稱與形狀以 Claude Code 2.1.358 實測為準；ommd 沒有的資訊不提供，不填假值。
//! 沒有對應形狀的工具送出原本的結果。

use crate::approval_prompt::file_change::diff::{changes, Change};
use crate::approval_prompt::file_change::{lines, read_regular, CONTEXT, MAX_EXISTING, NO_NEWLINE};
use crate::tool::bash::exit_is_valid;
use crate::tool::edit::{self, EditPlan};
use crate::tool::file_access::FileTarget;
use crate::tool::skill::SKILL_TOOL_NAME;
use serde_json::{json, Value};
use std::io::ErrorKind;

/// `write`、`edit` 執行前的檔案。
pub(super) enum FileBefore {
    /// 其他工具，或內容無法取得（過大、不是文字）。
    Unknown,
    /// 檔案不存在。
    Missing,
    Existing(String),
    Edit(EditPlan),
    /// `edit` 在寫入之前就會失敗，例如找不到字串。
    EditRefused,
}

impl FileBefore {
    pub(super) fn read(name: &str, args: &Value, target: Option<&FileTarget>) -> Self {
        let Some(path) = target.map(FileTarget::path) else { return Self::Unknown };
        let text = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default();
        match name {
            "write" => match std::fs::metadata(path) {
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Self::Missing,
                _ => read_regular(path, MAX_EXISTING)
                    .ok()
                    .and_then(|bytes| String::from_utf8(bytes).ok())
                    .map_or(Self::Unknown, Self::Existing),
            },
            "edit" => {
                let replace_all = edit::replace_all(args).unwrap_or(false);
                edit::plan(path, text("old_string"), text("new_string"), replace_all, |path| read_regular(path, u64::MAX))
                    .map_or(Self::EditRefused, Self::Edit)
            }
            _ => Self::Unknown,
        }
    }

    pub(super) fn edit_refused(&self) -> bool {
        matches!(self, Self::EditRefused)
    }
}

/// `PostToolUseFailure` 的 `error`；工具成功時為 `None`。
/// `grep` 沒有找到、`diff` 有差異等以 1 結束的情況算成功，與給模型的 `is_error` 無關。
pub(super) fn failure(name: &str, input: &Value, result: &Value, is_error: bool) -> Option<String> {
    if !is_error {
        return None;
    }
    if name != "bash" || result.get("status").is_none() {
        return Some(field(result, "error").map_or_else(|| result.to_string(), str::to_string));
    }
    let status = result["status"].as_i64();
    if exit_is_valid(field(input, "command").unwrap_or_default(), status.and_then(|s| i32::try_from(s).ok())) {
        return None;
    }
    let mut parts = vec![status.map_or_else(|| "Terminated without an exit code".to_string(), |code| format!("Exit code {code}"))];
    let output = ["stdout", "stderr", "note"].into_iter().filter_map(|key| field(result, key)).map(str::trim_end);
    parts.extend(output.filter(|text| !text.is_empty()).map(str::to_string));
    Some(parts.join("\n"))
}

/// `PostToolUse` 的 `tool_response`；`input` 是 ommd 的參數。
pub(super) fn success(name: &str, input: &Value, result: &Value, before: &FileBefore) -> Value {
    match name {
        "bash" => bash(result),
        "read" => read(input, result),
        "write" => write(input, before),
        "edit" => edit(input, before),
        "glob" => {
            let files = result["files"].as_array().map_or(0, Vec::len);
            json!({"filenames": result["files"], "numFiles": files})
        }
        "grep" => {
            let found: Vec<&str> = result["matches"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            json!({"mode": "content", "numFiles": 0, "filenames": [], "content": found.join("\n"), "numLines": found.len()})
        }
        "Agent" => agent(input, result),
        SKILL_TOOL_NAME => json!({"success": true, "commandName": result["skill"]}),
        _ if name.starts_with("mcp__") => match result.get("structuredContent").filter(|v| !v.is_null()) {
            Some(structured) => json!(structured.to_string()),
            None => result.get("content").unwrap_or(result).clone(),
        },
        _ => result.clone(),
    }
}

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn bash(result: &Value) -> Value {
    let text = |key: &str| field(result, key).unwrap_or_default().trim_end_matches('\n');
    let mut out = json!({"stdout": text("stdout"), "stderr": text("stderr"), "interrupted": false, "isImage": false});
    if let Some(code) = result["status"].as_i64().filter(|code| *code != 0) {
        out["returnCodeInterpretation"] = json!(format!("Exit code {code} is not an error for this command"));
    }
    for (key, from) in [("backgroundTaskId", "task_id"), ("backgroundOutputPath", "output_file")] {
        if let Some(value) = field(result, from) {
            out[key] = json!(value);
        }
    }
    out
}

/// 內容去掉行號。空檔案或超出範圍時，工具回的是說明文字，沒有任何一行。
fn read(input: &Value, result: &Value) -> Value {
    let rows: Option<Vec<(u64, &str)>> = field(result, "content")
        .unwrap_or_default()
        .split('\n')
        .map(|row| row.split_once('\t').and_then(|(number, line)| Some((number.parse().ok()?, line))))
        .collect();
    let rows = rows.unwrap_or_default();
    let asked = |key: &str| input.get(key).and_then(Value::as_u64);
    let start = rows.first().map_or_else(|| asked("offset").unwrap_or(1).max(1), |(number, _)| *number);
    let content = rows.iter().map(|(_, line)| *line).collect::<Vec<_>>().join("\n");
    let mut file = json!({"filePath": input["path"], "content": content, "numLines": rows.len(), "startLine": start});
    // 只有整個檔案都讀到時才知道總行數。
    if asked("offset").is_none() && asked("limit").is_none() && result.get("notice").is_none() {
        file["totalLines"] = json!(rows.len());
    }
    json!({"type": "text", "file": file})
}

fn write(input: &Value, before: &FileBefore) -> Value {
    let content = field(input, "content").unwrap_or_default();
    let mut out = json!({"type": "update", "filePath": input["path"], "content": content, "userModified": false});
    match before {
        FileBefore::Missing => {
            out["type"] = json!("create");
            out["originalFile"] = Value::Null;
            out["structuredPatch"] = json!([]);
        }
        FileBefore::Existing(old) => {
            out["originalFile"] = json!(old);
            out["structuredPatch"] = json!(patch(old, content));
        }
        _ => {}
    }
    out
}

fn edit(input: &Value, before: &FileBefore) -> Value {
    let replace_all = edit::replace_all(input).unwrap_or(false);
    let mut out = json!({"filePath": input["path"], "oldString": input["old_string"], "newString": input["new_string"],
        "userModified": false, "replaceAll": replace_all});
    if let FileBefore::Edit(plan) = before {
        out["originalFile"] = json!(plan.before);
        out["structuredPatch"] = json!(patch(&plan.before, &plan.after));
    }
    out
}

fn agent(input: &Value, result: &Value) -> Value {
    let Some(output) = field(result, "output") else { return result.clone() };
    let mut content: Vec<Value> = Vec::new();
    if let Some(note) = result.get("harness_note").and_then(Value::as_str) {
        content.push(json!({"type": "text", "text": note}));
    }
    if !output.is_empty() {
        content.push(json!({"type": "text", "text": output}));
    }
    let content = if content.is_empty() { json!([]) } else { json!(content) };
    json!({"status": result["status"], "prompt": input["prompt"], "agentId": result["subagent_id"],
        "agentType": result["agent_type"], "content": content})
}

/// 差異分段，前後各附 3 行；相距不超過 6 行的改變合為一段。
fn patch(old: &str, new: &str) -> Vec<Value> {
    let (old, new) = (lines(old), lines(new));
    let mut groups: Vec<Vec<Change>> = Vec::new();
    for change in changes(&old, &new) {
        match groups.last_mut() {
            Some(group) if group.last().is_some_and(|last| change.old.start - last.old.end <= 2 * CONTEXT) => group.push(change),
            _ => groups.push(vec![change]),
        }
    }
    groups.iter().map(|group| hunk(&old, &new, group)).collect()
}

fn hunk(old: &[&str], new: &[&str], group: &[Change]) -> Value {
    let (first, last) = (&group[0], &group[group.len() - 1]);
    let lead = first.old.start.min(CONTEXT);
    let (old_start, new_start) = (first.old.start - lead, first.new.start - lead);
    let old_end = (last.old.end + CONTEXT).min(old.len());
    let new_end = last.new.end + old_end - last.old.end;
    let mut rows = Vec::new();
    let mut push = |mark: char, part: &[&str]| {
        for line in part {
            rows.push(format!("{mark}{}", line.trim_end_matches('\n')));
            if !line.ends_with('\n') {
                rows.push(NO_NEWLINE.to_string());
            }
        }
    };
    let mut at = old_start;
    for change in group {
        push(' ', &old[at..change.old.start]);
        push('-', &old[change.old.clone()]);
        push('+', &new[change.new.clone()]);
        at = change.old.end;
    }
    push(' ', &old[at..old_end]);
    json!({"oldStart": old_start + 1, "oldLines": old_end - old_start,
        "newStart": new_start + 1, "newLines": new_end - new_start, "lines": rows})
}

#[cfg(test)]
mod tests;
