//! `--agents` 值的判讀、格式驗證與錯誤訊息（REQ-035 第 1 段）。
//!
//! 純本地運算：不發網路請求（NFR-035-01）；錯誤訊息僅寫 stderr（NFR-035-02）。
//! 對標 Claude Code `--agents` 的 record 格式與 `Invalid --agents configuration` 錯誤契約。

use crate::Agent;
use serde_json::{Map, Value};
use std::env;
use std::path::{Path, PathBuf};

use super::AgentType;

/// `--agents` 載入結果。
pub enum AgentsLoad {
    /// 解析通過的代理定義，由呼叫方逐一登記（`--agents` 優先覆蓋已登記的同名代理）。
    Loaded(Vec<AgentType>),
    /// ommd 舊 JSON 格式（陣列，或含 `name` 的單一物件）：過渡期保留（OQ-1），
    /// 不登記，呼叫方須於 stderr 印一次 `DEPRECATION_NOTICE`，下一個 minor 版本移除。
    Deprecated,
    /// 硬錯誤：呼叫方須於 stderr 印出 `AgentsError::render()` 並以 1 結束。
    Failed(AgentsError),
}

/// `--agents` 硬錯誤。
pub enum AgentsError {
    /// 互動模式下將非 JSON 值當作檔案路徑（CC t27 / AC-035-18）。
    FileInInteractive,
    /// 檔案不存在；訊息印絕對路徑（AC-035-04）。
    FileNotFound { path: PathBuf },
    /// JSON 解析失敗（AC-035-05）。
    Json { message: String },
    /// 定義欄位型別問題（AC-035-06）。
    Schema { problems: Vec<String> },
    /// 代理名問題（AC-035-08）。
    Names { problems: Vec<String> },
}

/// 舊格式 deprecation 訊息，呼叫方於 stderr 印一次（OQ-1）。
pub const DEPRECATION_NOTICE: &str =
    "Warning: --agents 使用 ommd 舊 JSON 格式（陣列或單一物件），已棄用：請改用 `--agents '{\"<名>\":{...}}'`（CC 格式），下一個 minor 版本將移除舊格式。";

const MAX_PROBLEM_LINES: usize = 20;

/// 判讀 `--agents` 值並驗證定義格式（FR-035-01／FR-035-02）。
///
/// `is_file` 為 true 時（`--agents-file`）值一律當檔案路徑讀取；
/// 否則以 `{` 開頭或可解析為 JSON 的值當行內 JSON，其餘當檔案路徑。
/// `interactive` 為 true 時，非 JSON 值的檔案路徑會回 `FileInInteractive`（CC：互動模式拒絕檔案）。
pub fn load_agents(value: &str, is_file: bool, interactive: bool) -> AgentsLoad {
    let content = match read_input(value, is_file, interactive) {
        Ok(c) => c,
        Err(e) => return AgentsLoad::Failed(e),
    };
    validate_agents_json(&content)
}

/// 處理 `--agents`／`--agents-file` 載入結果（REQ-035：safe mode 由呼叫方判斷是否呼叫）。
/// Loaded：逐一註冊代理；`--agents-file` 為 ommd 過渡期選項，使用時於 stderr 印一次
/// `DEPRECATION_NOTICE`（OQ-1）；Deprecated：印一次 deprecation；Failed：印 render() 並回傳
/// false，呼叫方據此以 1 結束（錯誤僅寫 stderr，NFR-035-02）。
/// `--agents-file` 與舊格式同時出現時僅印一次 deprecation。
pub fn apply_agents_load(
    agent: &Agent,
    value: &str,
    is_file: bool,
    interactive: bool,
) -> bool {
    match load_agents(value, is_file, interactive) {
        AgentsLoad::Loaded(defs) => {
            for def in defs {
                agent.subagent_manager.register_agent_type(def);
            }
            if is_file {
                eprintln!("{DEPRECATION_NOTICE}");
            }
            true
        }
        AgentsLoad::Deprecated => {
            eprintln!("{DEPRECATION_NOTICE}");
            true
        }
        AgentsLoad::Failed(e) => {
            eprintln!("{}", e.render());
            false
        }
    }
}

/// 讀取輸入內容；非行內 JSON 的值視為檔案路徑。
fn read_input(value: &str, is_file: bool, interactive: bool) -> Result<String, AgentsError> {
    if is_file {
        return std::fs::read_to_string(value).map_err(|_| AgentsError::FileNotFound {
            path: absolute_path(value),
        });
    }
    if value.starts_with('{') || serde_json::from_str::<Value>(value).is_ok() {
        return Ok(value.to_string());
    }
    if interactive {
        return Err(AgentsError::FileInInteractive);
    }
    std::fs::read_to_string(value).map_err(|_| AgentsError::FileNotFound {
        path: absolute_path(value),
    })
}

/// 驗證 JSON 內容為 `--agents` 定義。
fn validate_agents_json(content: &str) -> AgentsLoad {
    let parsed: Value = match serde_json::from_str(content) {
        Ok(v) => v,
        Err(e) => {
            return AgentsLoad::Failed(AgentsError::Json {
                message: e.to_string(),
            })
        }
    };

    let map = match parsed {
        Value::Array(_) => return AgentsLoad::Deprecated,
        Value::Object(map) => map,
        value => {
            return AgentsLoad::Failed(AgentsError::Schema {
                problems: vec![format!(
                    "Invalid input: expected record, received {}",
                    type_name(&value)
                )],
            })
        }
    };

    // ommd 舊格式：單一含 `name` 的定義物件（CC 將頂層每個鍵當代理名，此處視舊格式）。
    if map.get("name").is_some() {
        return AgentsLoad::Deprecated;
    }

    let mut problems: Vec<String> = Vec::new();
    for (name, val) in &map {
        match val {
            Value::Object(def) => problems.extend(validate_definition(name, def)),
            value => problems.push(format!(
                "{name}: Invalid input: expected object, received {}",
                type_name(value)
            )),
        }
    }

    if !problems.is_empty() {
        return AgentsLoad::Failed(AgentsError::Schema {
            problems: truncate(problems),
        });
    }

    // 第一類（JSON）與第二類（schema）皆無誤時，才檢查代理名。
    let name_problems: Vec<String> = map
        .keys()
        .filter(|name| name.starts_with('-'))
        .map(|name| format!("{name}: agent names must not start with '-'"))
        .collect();
    if !name_problems.is_empty() {
        return AgentsLoad::Failed(AgentsError::Names {
            problems: truncate(name_problems),
        });
    }

    AgentsLoad::Loaded(
        map.into_iter()
            .map(|(name, val)| {
                let def = val.as_object().expect("已檢查為物件");
                AgentType {
                    name,
                    description: def
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    prompt: def.get("prompt").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    tools: def
                        .get("tools")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default(),
                    model: def.get("model").and_then(|v| v.as_str()).map(String::from),
                    default_isolation: None,
                }
            })
            .collect(),
    )
}

/// 單一代理定義的欄位驗證（欄位須固定順序，讓錯誤行可重現）。
fn validate_definition(name: &str, def: &Map<String, Value>) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    match def.get("description") {
        None => problems.push(format!(
            "{name}.description: Invalid input: expected string, received undefined"
        )),
        Some(v) if !v.is_string() => problems.push(format!(
            "{name}.description: Invalid input: expected string, received {}",
            type_name(v)
        )),
        _ => {}
    }

    match def.get("prompt") {
        None => problems.push(format!(
            "{name}.prompt: Invalid input: expected string, received undefined"
        )),
        Some(v) if !v.is_string() => problems.push(format!(
            "{name}.prompt: Invalid input: expected string, received {}",
            type_name(v)
        )),
        _ => {}
    }

    // CC 列舉的 frontmatter 欄位，僅做型別檢查；不認得的欄位（color、experimental…）靜默忽略。
    let checks: &[(&str, &str, Box<dyn Fn(&Value) -> bool>)] = &[
        ("autoCompactWindow", "string", Box::new(|v| v.is_string())),
        ("background", "boolean", Box::new(|v| v.is_boolean())),
        ("disallowedTools", "array", Box::new(|v| v.is_array())),
        ("effort", "string", Box::new(|v| v.is_string())),
        ("hooks", "object", Box::new(|v| v.is_object())),
        ("initialPrompt", "string", Box::new(|v| v.is_string())),
        ("isolation", "string", Box::new(|v| v.is_string())),
        ("maxTurns", "number", Box::new(|v| v.is_number())),
        ("mcpServers", "object", Box::new(|v| v.is_object())),
        ("memory", "object", Box::new(|v| v.is_object())),
        ("model", "string", Box::new(|v| v.is_string())),
        ("omitClaudeMd", "boolean", Box::new(|v| v.is_boolean())),
        ("permissionMode", "string", Box::new(|v| v.is_string())),
        ("skills", "array", Box::new(|v| v.is_array())),
        ("tools", "array", Box::new(|v| v.is_array())),
    ];
    for (key, expected, check) in checks {
        match def.get(&key[..]) {
            None => {}
            Some(v) if !check(v) => problems.push(format!(
                "{name}.{key}: Invalid input: expected {expected}, received {}",
                type_name(v)
            )),
            Some(_) => {}
        }
    }

    problems
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// 最多保留 `MAX_PROBLEM_LINES` 行，超過則以 `…and N more` 結尾。
fn truncate(mut problems: Vec<String>) -> Vec<String> {
    if problems.len() <= MAX_PROBLEM_LINES {
        return problems;
    }
    let extra = problems.len() - MAX_PROBLEM_LINES;
    problems.truncate(MAX_PROBLEM_LINES);
    problems.push(format!("…and {extra} more"));
    problems
}

impl AgentsError {
    /// 渲染為 stderr 訊息（第一行 `Error: Invalid --agents configuration:` 等）。
    pub fn render(&self) -> String {
        match self {
            AgentsError::FileInInteractive => {
                "Error: --agents takes a JSON object, or a file path only with --print (-p). \
                 Pass the agents as inline JSON, or run with -p to read them from a file."
                    .to_string()
            }
            AgentsError::FileNotFound { path } => format!(
                "Error: --agents file not found: {} (a value that is not a JSON object is read as a file path)",
                path.display()
            ),
            AgentsError::Json { message } => {
                format!("Error: Invalid --agents configuration:\ninvalid JSON: {message}")
            }
            AgentsError::Schema { problems } | AgentsError::Names { problems } => {
                let mut out = "Error: Invalid --agents configuration:\n".to_string();
                for problem in problems {
                    out.push_str(problem);
                    out.push('\n');
                }
                out
            }
        }
    }
}

/// 將使用者輸入的路徑轉為絕對路徑（cwd 解析相對路徑）。
fn absolute_path(value: &str) -> PathBuf {
    let p = Path::new(value);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    let base = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut out = base;
    for comp in p.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            comp => out.push(comp),
        }
    }
    out
}
