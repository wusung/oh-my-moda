//! SKILL.md／命令檔的 frontmatter 解析；所有欄位皆可省略，沒有 frontmatter 時整份為內文。

use serde_yaml::{Mapping, Value};

#[derive(Debug, Default)]
pub(super) struct Parsed {
    pub name: Option<String>,
    pub description: Option<String>,
    pub when_to_use: Option<String>,
    pub disable_model_invocation: bool,
    pub user_invocable: bool,
    pub allowed_tools: Vec<String>,
    pub arguments: Vec<String>,
    pub body: String,
}

/// 解析整份檔案；frontmatter 未結束或不是合法 YAML 對應表時回錯誤。
pub(super) fn parse(content: &str) -> anyhow::Result<Parsed> {
    let content = content.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let (yaml, body) = split(&content)?;
    let map = match serde_yaml::from_str::<Value>(yaml)? {
        Value::Null => Mapping::new(),
        Value::Mapping(m) => m,
        _ => anyhow::bail!("frontmatter is not a mapping"),
    };
    let text = |key: &str| map.get(key).and_then(scalar).filter(|s| !s.is_empty());
    // 寫了欄位但不是真值（含空值）一律為否；沒寫才用預設（D-407）。
    let truthy = |s: String| ["true", "yes", "on", "1"].iter().any(|t| s.eq_ignore_ascii_case(t));
    let flag = |key: &str, default: bool| map.get(key).map_or(default, |v| scalar(v).is_some_and(truthy));
    Ok(Parsed {
        name: text("name"),
        description: text("description"),
        when_to_use: text("when_to_use"),
        disable_model_invocation: flag("disable-model-invocation", false),
        user_invocable: flag("user-invocable", true),
        allowed_tools: map.get("allowed-tools").map(tool_list).unwrap_or_default(),
        arguments: map.get("arguments").map(name_list).unwrap_or_default(),
        body: body.trim().to_string(),
    })
}

/// 切成 (YAML, 內文)。
fn split(content: &str) -> anyhow::Result<(&str, &str)> {
    let Some((first, rest)) = content.split_once('\n').filter(|(first, _)| first.trim_end() == "---") else {
        return Ok(("", content));
    };
    let mut offset = first.len() + 1;
    let start = offset;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Ok((&content[start..offset], &content[offset + line.len()..]));
        }
        offset += line.len();
    }
    anyhow::bail!("frontmatter is not terminated by '---'")
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// YAML 清單，或以空白分隔的文字。
fn name_list(v: &Value) -> Vec<String> {
    match v {
        Value::Sequence(items) => items.iter().filter_map(scalar).filter(|s| !s.is_empty()).collect(),
        other => scalar(other).map(|s| s.split_whitespace().map(str::to_string).collect()).unwrap_or_default(),
    }
}

fn tool_list(v: &Value) -> Vec<String> {
    match v {
        Value::Sequence(items) => items.iter().filter_map(scalar).filter(|s| !s.is_empty()).collect(),
        other => scalar(other).map(|s| oh_my_moda_config::tool_rules::split_tool_list(&s)).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests;
