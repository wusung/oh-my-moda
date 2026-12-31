//! `--agents` JSON 轉 `AgentType`（含 ommd 舊格式相容）。

use serde_json::Value;

use crate::subagent::mcp_servers::parse as parse_mcp_servers;
use oh_my_moda_config::settings::PermissionMode;
use super::super::{AgentType, startup::Instructions};

/// 將 `validate_agents_json` 解析出的 `(name, value)` 項目轉為 `AgentType`。
/// 失敗時回傳 `Vec<String>` 問題，由呼叫方以 `AgentsError::Schema` 包裝。
/// `is_deprecated` 為 true 時（陣列或含 `name` 字串的單一物件），保留
/// `default_isolation` 等透過 serde 反序列化的欄位；新格式不收 `default_isolation`。
pub fn convert_items(
    raw_items: Vec<(String, Value)>,
    is_deprecated: bool,
) -> Result<Vec<AgentType>, Vec<String>> {
    let mut out: Vec<AgentType> = Vec::with_capacity(raw_items.len());
    let mut problems: Vec<String> = Vec::new();
    for (name, val) in raw_items {
        let def = val.as_object().expect("已檢查為物件");
        if is_deprecated {
            // 舊格式：保留 default_isolation 等透過 serde 反序列化，name 以 raw_items 為準。
            // 反序列化失敗時回報錯誤，不靜默產生空代理。
            let mut at: AgentType = match serde_json::from_value(val.clone()) {
                Ok(at) => at,
                Err(e) => {
                    problems.push(format!(
                        "{name}: Invalid input: failed to deserialize agent definition: {e}"
                    ));
                    continue;
                }
            };
            // `--agents` 定義：mcpServers 視為 from_flag=true
            if let Some(v) = def.get("mcpServers") {
                let (parsed, _w) = parse_mcp_servers(v, &format!("--agents/{name}"));
                at.mcp.refs = parsed.refs;
                at.mcp.inline = parsed.inline;
                at.mcp.from_flag = true;
            }
            out.push(at);
        } else {
            // 新格式：不收 default_isolation 欄位。
            let mut at = AgentType {
                name: name.clone(),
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
                initial_prompt: def
                    .get("initialPrompt")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                disallowed_tools: def
                    .get("disallowedTools")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    }),
                effort: def.get("effort").map(value_text),
                max_turns: def
                    .get("maxTurns")
                    .and_then(|v| v.as_u64())
                    .and_then(|n| u32::try_from(n).ok()),
                permission_mode: def
                    .get("permissionMode")
                    .and_then(|v| v.as_str())
                    .and_then(|s| PermissionMode::from_str_value(s).ok())
                    // bypassPermissions 一律轉為 None（不可越過主會話，裁決 1）。
                    .filter(|m| *m != PermissionMode::BypassPermissions),
                skills: def
                    .get("skills")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default(),
                instructions: match def.get("omitClaudeMd").and_then(|v| v.as_bool()) {
                    Some(true) => Instructions::ManagedOnly,
                    _ => Instructions::All,
                },
                is_builtin: false,
                from_repo: false,
                mcp: Default::default(),
            };
            // `--agents` 定義：mcpServers 視為 from_flag=true
            if let Some(v) = def.get("mcpServers") {
                let (parsed, _w) = parse_mcp_servers(v, &format!("--agents/{name}"));
                at.mcp.refs = parsed.refs;
                at.mcp.inline = parsed.inline;
                at.mcp.from_flag = true;
            }
            out.push(at);
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(out)
}

/// `effort` 可為字串或整數（驗證已限定），統一存成文字。
fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
