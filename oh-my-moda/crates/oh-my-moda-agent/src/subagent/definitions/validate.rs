//! `--agents` 定義的欄位驗證（REQ-035 A.2 表格順序）。
//!
//! 錯誤順序：tools、disallowedTools、model、effort、permissionMode、mcpServers、
//! hooks、maxTurns、autoCompactWindow、skills、initialPrompt、memory、
//! background、omitClaudeMd、isolation。
//! 不認得的欄位靜默忽略。

use crate::subagent::agent_hooks::AgentHooks;
use serde_json::{Map, Value};

/// 最多保留 `MAX_PROBLEM_LINES` 行，超過則以 `…and N more` 結尾。
pub const MAX_PROBLEM_LINES: usize = 20;

/// 欄位型別與值域檢查的單一欄位：有給且不符合時回報
/// `{name}.{key}: Invalid input: expected <期望>, received <實際>`。
pub fn field_type(
    def: &Map<String, Value>,
    problems: &mut Vec<String>,
    name: &str,
    key: &str,
    expected: &str,
    check: fn(&Value) -> bool,
) {
    if let Some(v) = def.get(key) {
        if !check(v) {
            problems.push(format!(
                "{name}.{key}: Invalid input: expected {expected}, received {}",
                type_name(v)
            ));
        }
    }
}

/// 必填字串欄位：缺欄或非字串時回報 `{name}.{key}: Invalid input: expected string, received …`。
fn required_string(
    def: &Map<String, Value>,
    problems: &mut Vec<String>,
    name: &str,
    key: &str,
) {
    match def.get(key) {
        None => problems.push(format!(
            "{name}.{key}: Invalid input: expected string, received undefined"
        )),
        Some(v) if !v.is_string() => problems.push(format!(
            "{name}.{key}: Invalid input: expected string, received {}",
            type_name(v)
        )),
        _ => {}
    }
}

/// 列舉欄位：有給且不是字串，或字串不在允許集合內，回報
/// `{name}.{key}: Invalid option: expected one of "a"|"b"|"c"`。
/// `expected` 為以 `|` 分隔的允許值（不含引號），輸出時每個值加上雙引號。
pub fn enum_field(
    def: &Map<String, Value>,
    problems: &mut Vec<String>,
    name: &str,
    key: &str,
    allowed: &[&str],
) {
    let quoted: Vec<String> = allowed.iter().map(|s| format!("\"{s}\"")).collect();
    let listed = quoted.join("|");
    if let Some(v) = def.get(key) {
        if !matches!(v, Value::String(s) if allowed.contains(&s.as_str())) {
            problems.push(format!(
                "{name}.{key}: Invalid option: expected one of {listed}"
            ));
        }
    }
}

/// 整數欄位：整數時檢查下界；小數回報 `expected int, received number`；非數字
/// 回報 `expected number, received <型別>`。
pub fn int_field(
    def: &Map<String, Value>,
    problems: &mut Vec<String>,
    name: &str,
    key: &str,
    min: i64,
    msg: &str,
) {
    if let Some(v) = def.get(key) {
        match v {
            Value::Number(n) if n.is_i64() || n.is_u64() => {
                let x = if let Some(x) = n.as_i64() {
                    x
                } else {
                    n.as_u64().unwrap() as i64
                };
                if x < min {
                    problems.push(format!("{name}.{key}: {msg}"));
                }
            }
            Value::Number(_) => {
                problems.push(format!(
                    "{name}.{key}: Invalid input: expected int, received number"
                ));
            }
            _ => {
                problems.push(format!(
                    "{name}.{key}: Invalid input: expected number, received {}",
                    type_name(v)
                ));
            }
        }
    }
}

/// `tools`、`disallowedTools`、`skills`：陣列，元素必須是字串；非字串元素回報
/// `{name}.{key}.<索引>: Invalid input: expected string, received <型別>`。
pub fn array_of_strings(
    def: &Map<String, Value>,
    problems: &mut Vec<String>,
    name: &str,
    key: &str,
) {
    if let Some(Value::Array(arr)) = def.get(key) {
        for (i, v) in arr.iter().enumerate() {
            if !v.is_string() {
                problems.push(format!(
                    "{name}.{key}.{i}: Invalid input: expected string, received {}",
                    type_name(v)
                ));
            }
        }
    } else if let Some(v) = def.get(key) {
        problems.push(format!(
            "{name}.{key}: Invalid input: expected array, received {}",
            type_name(v)
        ));
    }
}

/// 單一代理定義的欄位驗證（欄位須固定順序，讓錯誤行可重現）。
pub fn validate_definition(name: &str, def: &Map<String, Value>) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    required_string(def, &mut problems, name, "description");
    required_string(def, &mut problems, name, "prompt");

    // 欄位型別與值域檢查，順序依 REQ-035 A.2 表格（同一代理多個錯誤依此順序回報）。
    // 不認得的欄位（color、experimental…）靜默忽略。
    array_of_strings(def, &mut problems, name, "tools");
    array_of_strings(def, &mut problems, name, "disallowedTools");
    validate_model(def, &mut problems, name);
    validate_effort(def, &mut problems, name);
    enum_field(
        def,
        &mut problems,
        name,
        "permissionMode",
        &["acceptEdits", "auto", "bypassPermissions", "default", "dontAsk", "plan"],
    );
    validate_mcp_servers(def, &mut problems, name);
    validate_hooks(def, &mut problems, name);
    int_field(
        def, &mut problems, name, "maxTurns", 1, "Too small: expected number to be >0",
    );
    int_field(
        def, &mut problems, name, "autoCompactWindow", 100000, "Too small: expected number to be >=100000",
    );
    // skills：陣列，元素必須是字串（放在 autoCompactWindow 與 initialPrompt 之間）。
    array_of_strings(def, &mut problems, name, "skills");

    field_type(def, &mut problems, name, "initialPrompt", "string", |v| v.is_string());
    enum_field(
        def,
        &mut problems,
        name,
        "memory",
        &["user", "project", "local"],
    );
    field_type(def, &mut problems, name, "background", "boolean", |v| v.is_boolean());
    field_type(def, &mut problems, name, "omitClaudeMd", "boolean", |v| v.is_boolean());
    enum_field(
        def,
        &mut problems,
        name,
        "isolation",
        &["worktree", "remote"],
    );

    problems
}

/// `model`：非空字串，否則 `Model cannot be empty` 或型別錯誤。
fn validate_model(def: &Map<String, Value>, problems: &mut Vec<String>, name: &str) {
    if let Some(v) = def.get("model") {
        match v {
            Value::String(s) if s.is_empty() => {
                problems.push(format!("{name}.model: Model cannot be empty"));
            }
            Value::String(_) => {}
            _ => problems.push(format!(
                "{name}.model: Invalid input: expected string, received {}",
                type_name(v)
            )),
        }
    }
}

/// `effort`：字串只收 low/medium/high/xhigh/max；數字只收整數；其他 `Invalid input`。
fn validate_effort(def: &Map<String, Value>, problems: &mut Vec<String>, name: &str) {
    if let Some(v) = def.get("effort") {
        match v {
            Value::String(s) if matches!(s.as_str(), "low" | "medium" | "high" | "xhigh" | "max") => {}
            Value::Number(n) if n.is_i64() || n.is_u64() => {}
            _ => problems.push(format!("{name}.effort: Invalid input")),
        }
    }
}

/// `mcpServers`：陣列；元素是數字時回報 `{key}.<索引>: Invalid input`。
fn validate_mcp_servers(def: &Map<String, Value>, problems: &mut Vec<String>, name: &str) {
    if let Some(v) = def.get("mcpServers") {
        match v {
            Value::Array(arr) => {
                for (i, elem) in arr.iter().enumerate() {
                    if elem.is_number() {
                        problems.push(format!("{name}.mcpServers.{i}: Invalid input"));
                    }
                }
            }
            _ => problems.push(format!(
                "{name}.mcpServers: Invalid input: expected array, received {}",
                type_name(v)
            )),
        }
    }
}

/// `hooks`：物件（expected record），並經代理定義的共用解析（與 `--agents` 相同規則）。
fn validate_hooks(def: &Map<String, Value>, problems: &mut Vec<String>, name: &str) {
    if let Some(v) = def.get("hooks") {
        if !v.is_object() {
            problems.push(format!(
                "{name}.hooks: Invalid input: expected record, received {}",
                type_name(v)
            ));
        } else if let Err(e) = AgentHooks::parse(v, name) {
            problems.push(e);
        }
    }
}

pub(crate) fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

pub(crate) fn truncate(mut problems: Vec<String>) -> Vec<String> {
    if problems.len() <= MAX_PROBLEM_LINES {
        return problems;
    }
    let extra = problems.len() - MAX_PROBLEM_LINES;
    problems.truncate(MAX_PROBLEM_LINES);
    problems.push(format!("…and {extra} more"));
    problems
}
