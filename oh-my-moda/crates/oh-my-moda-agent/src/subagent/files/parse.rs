//! 代理檔的 frontmatter 解析，轉成 `--agents` 的定義物件後交給既有的欄位驗證（REQ-332 FR-332-06、07）。
//!
//! 欄位規則只有一份：本檔負責「檔案格式」與「1a 尚未支援欄位的忽略與警告」，
//! 型別與值域檢查一律經 `definitions::definition_to_agent`。

use super::clean;
use crate::subagent::definitions::definition_to_agent;
use crate::subagent::{AgentType, startup::Instructions};
use oh_my_moda_config::printable::is_unprintable;
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_config::tool_rules::split_tool_list;
use serde_json::{Map, Value};
use std::path::Path;

/// 名稱長度上限（A7）。
const MAX_NAME_CHARS: usize = 256;

/// 1a 不生效的欄位，每檔各警告一則（FR-332-07）。`effort` 已解析保存但不套用（lead 裁決）；
/// `maxTurns` 已套用到子代理上限（SA-381 裁決 7）；`permissionMode` 已由 parse_file 分別處理
///（有效則套用，無效則警告並忽略，不略過整檔）。
/// `skills`、`omitClaudeMd`、`initialPrompt` 已由 parse_file 分別解析（不在此列）。
/// 其餘忽略。`hooks`、`mcpServers` 另加「不會執行」。
const UNSUPPORTED: &[&str] = &[
    "effort",
    "hooks",
    "mcpServers",
    "memory",
    "background",
    "isolation",
    "color",
    "autoCompactWindow",
    "experimental",
];

/// 單一檔案的解析結果。
pub(super) enum Outcome {
    /// 可用的代理；`warnings` 為此檔的忽略欄位警告（每檔一則）。
    Agent { agent: AgentType, warnings: Vec<String> },
    /// 說明文件（沒有 frontmatter，或沒有 `name`）：靜默，不列入略過（FR-332-03）。
    Silent,
    /// 略過，附原因（寫入 `Loaded::skipped`）。
    Skipped(String),
}

/// 解析一個代理檔的文字內容（已由 `scan::read_capped` 取得）。
pub(super) fn parse_file(path: &Path, raw: &str) -> Outcome {
    let text = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let (yaml, body) = match split_frontmatter(&text) {
        Ok(Some(parts)) => parts,
        Ok(None) => return Outcome::Silent,
        Err(reason) => return Outcome::Skipped(reason),
    };
    let front = match frontmatter_map(yaml) {
        Ok(Some(map)) => map,
        Ok(None) => return Outcome::Silent,
        Err(reason) => return Outcome::Skipped(reason),
    };
    let name = match front.get("name") {
        None | Some(Value::Null) => return Outcome::Silent,
        Some(Value::String(s)) if s.trim().is_empty() => return Outcome::Silent,
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Outcome::Skipped("name 不是字串".to_string()),
    };
    if let Err(reason) = check_name(&name) {
        return Outcome::Skipped(reason);
    }
    let description = match front.get("description") {
        Some(Value::String(s)) if !s.trim().is_empty() => clean(s),
        _ => return Outcome::Skipped("缺少 description".to_string()),
    };

    let mut def = Map::new();
    def.insert("description".to_string(), Value::String(description));
    def.insert("prompt".to_string(), Value::String(body.trim().to_string()));
    for key in ["model", "effort", "maxTurns"] {
        if let Some(v) = front.get(key) {
            def.insert(key.to_string(), v.clone());
        }
    }
    for key in ["tools", "disallowedTools"] {
        let Some(v) = front.get(key) else { continue };
        let names = names_value(v);
        let empty = names.as_array().is_some_and(|a| a.is_empty());
        if empty && key == "tools" {
            // 空的 tools 會被 AgentType 解讀為「全部工具」，因此整檔略過（fail-closed）。
            return Outcome::Skipped("tools 沒有任何可用的名稱".to_string());
        }
        if !empty {
            def.insert(key.to_string(), names);
        }
    }

    let mut agent = match definition_to_agent(&name, &def) {
        Ok(agent) => agent,
        Err(problems) => return Outcome::Skipped(problems.join("; ")),
    };
    let mut warnings: Vec<String> = unsupported_warning(path, &front).into_iter().collect();
    // 不放進 `def`：共用的驗證遇到無效值會略過整個檔，這裡只忽略該欄（FR-332-12）。
    match permission_mode(&front) {
        Ok(mode) => agent.permission_mode = mode,
        Err(value) => warnings.push(format!(
            "warning: 代理檔 {} 的 permissionMode 值 {value} 無效，已忽略（可用值：{}）",
            path.display(),
            oh_my_moda_config::permission_mode::VALID_PERMISSION_MODES
        )),
    }
    // skills：逗號字串或 YAML 清單，元素須全為字串，否則整欄無效（警告，不略過整檔）。
    if let Some(v) = front.get("skills") {
        let names = names_value(v);
        if let Some(arr) = names.as_array() {
            let mut skills: Vec<String> = Vec::new();
            let mut valid = true;
            for item in arr {
                match item {
                    Value::String(s) => skills.push(s.clone()),
                    _ => valid = false,
                }
            }
            if valid {
                agent.skills = skills;
            } else {
                warnings.push(format!(
                    "warning: 代理檔 {} 的 skills 欄位型別無效，已忽略（元素須為字串）",
                    path.display()
                ));
            }
        } else {
            warnings.push(format!(
                "warning: 代理檔 {} 的 skills 欄位型別無效，已忽略",
                path.display()
            ));
        }
    }
    // omitClaudeMd：布林；true → Instructions::None，false → Instructions::All。
    if let Some(v) = front.get("omitClaudeMd") {
        match v.as_bool() {
            Some(true) => agent.instructions = Instructions::None,
            Some(false) => agent.instructions = Instructions::All,
            None => warnings.push(format!(
                "warning: 代理檔 {} 的 omitClaudeMd 欄位型別無效，已忽略（須為布林）",
                path.display()
            )),
        }
    }
    // initialPrompt：字串；非字串則警告，不設定。
    if let Some(v) = front.get("initialPrompt") {
        match v.as_str() {
            Some(s) => agent.initial_prompt = Some(s.to_string()),
            None => warnings.push(format!(
                "warning: 代理檔 {} 的 initialPrompt 欄位型別無效，已忽略（須為字串）",
                path.display()
            )),
        }
    }
    Outcome::Agent { agent, warnings }
}

/// `permissionMode` 的值；沒有設定或為 `bypassPermissions`（一律忽略）時為 `None`，無效時回傳原值。
/// 舊值 `accept` 不是代理檔的合法值，與 `--agents` 相同。
fn permission_mode(front: &Map<String, Value>) -> Result<Option<PermissionMode>, String> {
    let value = match front.get("permissionMode") {
        None | Some(Value::Null) => return Ok(None),
        Some(value) => value,
    };
    let text = value.as_str().filter(|text| !text.eq_ignore_ascii_case("accept"));
    match text.map(PermissionMode::from_str_value) {
        Some(Ok(PermissionMode::BypassPermissions)) => Ok(None),
        Some(Ok(mode)) => Ok(Some(mode)),
        _ => Err(value.to_string()),
    }
}

/// 切出 frontmatter：第一行須為 `---`（A7），以下一個 `---` 結束。
/// 回傳 `(YAML 文字, 內文)`；沒有 frontmatter 為 `Ok(None)`。
fn split_frontmatter(text: &str) -> Result<Option<(&str, &str)>, String> {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else { return Ok(None) };
    if first.trim_end() != "---" {
        return Ok(None);
    }
    let yaml_start = first.len();
    let mut offset = yaml_start;
    for line in lines {
        if line.trim_end() == "---" {
            return Ok(Some((&text[yaml_start..offset], &text[offset + line.len()..])));
        }
        offset += line.len();
    }
    Err("frontmatter 未以 --- 結束".to_string())
}

/// 解析 YAML 為對應表（JSON 物件）。空的 frontmatter 為 `Ok(None)`。
fn frontmatter_map(yaml: &str) -> Result<Option<Map<String, Value>>, String> {
    let yaml_value: serde_yaml::Value =
        serde_yaml::from_str(yaml).map_err(|e| format!("YAML 無法解析：{e}"))?;
    if yaml_value.is_null() {
        return Ok(None);
    }
    match serde_json::to_value(yaml_value) {
        Ok(Value::Object(map)) => Ok(Some(map)),
        Ok(_) => Err("frontmatter 不是對應表".to_string()),
        Err(e) => Err(format!("frontmatter 無法轉換：{e}")),
    }
}

/// 名稱規則（A7）：不以 `-` 開頭、不含 `:`、不超過 256 字元、不含不可印字元。空白與非 ASCII 允許（A8）。
fn check_name(name: &str) -> Result<(), String> {
    if name.starts_with('-') {
        return Err("name 不可以 - 開頭".to_string());
    }
    if name.contains(':') {
        return Err("name 不可含 :".to_string());
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(format!("name 超過 {MAX_NAME_CHARS} 字元"));
    }
    if name.chars().any(is_unprintable) {
        return Err("name 含控制字元".to_string());
    }
    Ok(())
}

/// `tools`／`disallowedTools`：字串以 `split_tool_list` 拆成清單；陣列去掉空白項目。
/// 其餘型別原樣保留，交給驗證回報型別錯誤。
fn names_value(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::Array(
            split_tool_list(s)
                .into_iter()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .map(Value::String)
                .collect(),
        ),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .filter(|i| !matches!(i, Value::String(s) if s.trim().is_empty()))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

/// 此檔含 1a 未支援欄位時產生一則警告（FR-332-07：指出檔案與欄位；hooks、mcpServers 寫明不會執行）。
fn unsupported_warning(path: &Path, front: &Map<String, Value>) -> Option<String> {
    let parts: Vec<String> = UNSUPPORTED
        .iter()
        .filter(|k| front.contains_key(**k))
        .map(|k| match *k {
            "hooks" | "mcpServers" => format!("{k}（不會執行）"),
            "effort" => format!("{k}（已保存，目前不會套用）"),
            _ => (*k).to_string(),
        })
        .collect();
    if parts.is_empty() {
        return None;
    }
    Some(clean(&format!(
        "warning: 代理檔 {} 的欄位目前不會生效：{}",
        path.display(),
        parts.join("、")
    )))
}
