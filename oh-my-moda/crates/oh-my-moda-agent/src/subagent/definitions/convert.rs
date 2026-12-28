//! `--agents` JSON 轉 `AgentType`（含 ommd 舊格式相容）。

use serde_json::Value;

use super::super::AgentType;

/// 將 `validate_agents_json` 解析出的 `(name, value)` 項目轉為 `AgentType`。
/// `is_deprecated` 為 true 時（陣列或含 `name` 字串的單一物件），保留
/// `default_isolation` 等透過 serde 反序列化的欄位；新格式不收 `default_isolation`。
pub fn convert_items(
    raw_items: Vec<(String, Value)>,
    is_deprecated: bool,
) -> Vec<AgentType> {
    raw_items
        .into_iter()
        .map(|(name, val)| {
            let def = val.as_object().expect("已檢查為物件");
            if is_deprecated {
                // 舊格式：保留 default_isolation 等透過 serde 反序列化，name 以 raw_items 為準。
                let mut at: AgentType = serde_json::from_value(val.clone()).unwrap_or_else(|_| {
                    AgentType::new_empty(&name)
                });
                at.name = name;
                at
            } else {
                // 新格式：不收 default_isolation 欄位。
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
                    is_builtin: false,
                }
            }
        })
        .collect()
}

/// 從 serde 反序列化失敗時建立的空白 AgentType（舊格式保留用）。
impl AgentType {
    fn new_empty(name: &str) -> Self {
        AgentType {
            name: name.to_string(),
            description: String::new(),
            prompt: String::new(),
            tools: Vec::new(),
            model: None,
            default_isolation: None,
            initial_prompt: None,
            disallowed_tools: None,
            is_builtin: false,
        }
    }
}
