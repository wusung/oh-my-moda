//! `--agents` 值的判讀、格式驗證與錯誤訊息（REQ-035 第 1 段）。
//!
//! 純本地運算：不發網路請求（NFR-035-01）；錯誤訊息僅寫 stderr（NFR-035-02）。
//! 對標 Claude Code `--agents` 的 record 格式與 `Invalid --agents configuration` 錯誤契約。
//! 欄位驗證見 `validate`，JSON 轉 `AgentType` 见 `convert`。

use crate::Agent;
use serde_json::{Map, Value};
use std::env;
use std::path::{Path, PathBuf};

use super::AgentType;
use crate::subagent::agent_hooks::AgentHooks;
use super::mcp_servers::AgentMcp;

mod convert;
mod validate;

/// `--agents` 載入結果。
pub enum AgentsLoad {
    /// 解析通過的代理定義（CC 新格式 `{<名>: {...}}`），由呼叫方逐一登記（`--agents` 優先覆蓋已登記的同名代理）。
    Loaded(Vec<AgentType>),
    /// ommd 舊 JSON 格式（陣列，或含 `name` 字串的單一物件）：過渡期保留（OQ-1），
    /// 照常登記，呼叫方須於 stderr 印一次 `DEPRECATION_NOTICE`，下一個 minor 版本移除。
    Deprecated(Vec<AgentType>),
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
        AgentsLoad::Deprecated(defs) => {
            for def in defs {
                agent.subagent_manager.register_agent_type(def);
            }
            eprintln!("{DEPRECATION_NOTICE}");
            true
        }
        AgentsLoad::Failed(e) => {
            eprintln!("{}", e.render());
            false
        }
    }
}

/// 判斷 `value` 是行內 JSON（而非檔案路徑）。
/// `is_file` 為 true 時（`--agents-file`）值一律當檔案路徑；
/// 否則以 `{` 開頭或可解析為 JSON 的值當行內 JSON，其餘當檔案路徑。
pub fn is_inline(value: &str, is_file: bool) -> bool {
    if is_file {
        return false;
    }
    value.starts_with('{') || serde_json::from_str::<Value>(value).is_ok()
}

/// 讀取輸入內容；非行內 JSON 的值視為檔案路徑。
fn read_input(value: &str, is_file: bool, interactive: bool) -> Result<String, AgentsError> {
    if is_file {
        return std::fs::read_to_string(value).map_err(|_| AgentsError::FileNotFound {
            path: absolute_path(value),
        });
    }
    if is_inline(value, is_file) {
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

    // 取得 (代理名, 定義值) 列表，並判斷是否為 ommd 舊格式：
    // 陣列，或單一且 `name` 欄位為字串的物件（CC 會把頂層每個鍵當代理名，
    // 此處視舊格式；`{"name":{...}}` 的 `name` 為物件時屬新格式，`name` 即代理名稱）。
    let (raw_items, is_deprecated): (Vec<(String, Value)>, bool) = match parsed {
        Value::Array(arr) => {
            let items: Vec<(String, Value)> = arr
                .into_iter()
                .map(|val| {
                    let name = val
                        .as_object()
                        .and_then(|o| o.get("name").and_then(|v| v.as_str()))
                        .unwrap_or("")
                        .to_string();
                    (name, val)
                })
                .collect();
            (items, true)
        }
        Value::Object(map) => {
            if map.get("name").map(|v| v.is_string()).unwrap_or(false) {
                let name = map
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                (vec![(name, Value::Object(map))], true)
            } else {
                (map.into_iter().collect(), false)
            }
        }
        value => {
            return AgentsLoad::Failed(AgentsError::Schema {
                problems: vec![format!(
                    "Invalid input: expected record, received {}",
                    validate::type_name(&value)
                )],
            })
        }
    };

    let mut problems: Vec<String> = Vec::new();
    for (name, val) in &raw_items {
        match val {
            Value::Object(def) => problems.extend(validate::validate_definition(&name, def)),
            value => problems.push(format!(
                "{name}: Invalid input: expected object, received {}",
                validate::type_name(value)
            )),
        }
    }

    if !problems.is_empty() {
        return AgentsLoad::Failed(AgentsError::Schema {
            problems: validate::truncate(problems),
        });
    }

    // 第一類（JSON）與第二類（schema）皆無誤時，才檢查代理名。
    let mut name_problems: Vec<String> = Vec::new();
    for (name, _) in &raw_items {
        // 舊格式：沒有 name、name 不是字串或只有空白時，報 `missing a non-empty 'name'`。
        if is_deprecated && name.trim().is_empty() {
            name_problems.push(format!("{name}: missing a non-empty 'name'"));
        } else if name.starts_with('-') {
            name_problems.push(format!("{name}: agent names must not start with '-'"));
        }
    }
    if !name_problems.is_empty() {
        return AgentsLoad::Failed(AgentsError::Names {
            problems: validate::truncate(name_problems),
        });
    }

    let defs = match convert_with_servers(raw_items, is_deprecated) {
        Ok(defs) => defs,
        Err(problems) => {
            return AgentsLoad::Failed(AgentsError::Schema {
                problems: validate::truncate(problems),
            });
        }
    };

    if is_deprecated {
        AgentsLoad::Deprecated(defs)
    } else {
        AgentsLoad::Loaded(defs)
    }
}

/// `convert_items` 加上 `mcpServers`（代理檔另外處理這個欄位）。
fn convert_with_servers(raw_items: Vec<(String, Value)>, is_deprecated: bool) -> Result<Vec<AgentType>, Vec<String>> {
    let servers: Vec<AgentMcp> = raw_items.iter().map(|(name, def)| AgentMcp::from_flag(name, def)).collect();
    // `--agents` 的 `hooks`：convert_items 會移動 `raw_items`，故先解析每個定義的 hooks（SA-392）。
    let hooks_per_agent: Result<Vec<Option<AgentHooks>>, Vec<String>> = raw_items
        .iter()
        .map(|(name, def)| match def.get("hooks") {
            Some(Value::Object(table)) => AgentHooks::parse(&Value::Object(table.clone()), name)
                .map(Some)
                .map_err(|e| vec![format!("{name}: {e}")]),
            _ => Ok(None),
        })
        .collect();
    let hooks_per_agent = hooks_per_agent?;
    let mut agents = convert::convert_items(raw_items, is_deprecated)?;
    for (agent, hooks) in agents.iter_mut().zip(hooks_per_agent) {
        if let Some(parsed) = hooks {
            agent.hooks = parsed;
        }
    }
    // 成功時，每個定義依原順序各產生一個代理。
    for (agent, mcp) in agents.iter_mut().zip(servers) {
        agent.mcp = mcp;
    }
    Ok(agents)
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
                for (i, problem) in problems.iter().enumerate() {
                    if i > 0 {
                        out.push('\n');
                    }
                    out.push_str(problem);
                }
                out
            }
        }
    }
}

/// 單一代理定義（JSON 物件）→ `AgentType`：與 `--agents` 新格式共用同一份欄位驗證與轉換
/// （REQ-332 FR-332-06，不複製規則）。失敗時回傳問題列表，由呼叫方決定略過與否。
pub(crate) fn definition_to_agent(
    name: &str,
    def: &Map<String, Value>,
) -> Result<AgentType, Vec<String>> {
    let problems = validate::validate_definition(name, def);
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut defs = convert::convert_items(vec![(name.to_string(), Value::Object(def.clone()))], false)?;
    defs.pop().ok_or_else(|| vec![format!("{name}: 轉換失敗")])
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
