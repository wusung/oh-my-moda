//! 規則檔的 frontmatter：只讀 `paths`（REQ-182 FR-182-07）。

use serde_yaml::Value;

/// 解析結果；`paths` 已在大括號外的逗號切開。
#[derive(Debug, Default, PartialEq)]
pub(super) struct Parsed<'a> {
    pub paths: Vec<String>,
    /// 移除 frontmatter 後的內容；沒有 frontmatter 時是原文。
    pub body: &'a str,
    pub error: Option<String>,
}

pub(super) fn parse(text: &str) -> Parsed<'_> {
    let Some((yaml, body)) = split(text) else { return Parsed { body: text, ..Parsed::default() } };
    // 沒加引號的 `paths: **/*.ts` 不是合法 YAML；照 Claude Code，把單行的值當成文字再試一次。
    let value = serde_yaml::from_str::<Value>(yaml).or_else(|e| serde_yaml::from_str(&quoted(yaml)).map_err(|_| e));
    match value {
        Ok(value) => Parsed { paths: value.get("paths").map(list).unwrap_or_default(), body, error: None },
        Err(e) => Parsed { paths: Vec::new(), body, error: Some(e.to_string()) },
    }
}

/// 切成（YAML, 內容）；沒有結尾的 `---` 時不是 frontmatter。
fn split(text: &str) -> Option<(&str, &str)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.split_inclusive('\n');
    let start = lines.next().filter(|line| line.trim_end() == "---")?.len();
    let mut end = start;
    for line in lines {
        if line.trim_end() == "---" {
            return Some((&text[start..end], &text[end + line.len()..]));
        }
        end += line.len();
    }
    None
}

/// 把 `鍵: 值` 中含特殊字元、還沒加引號的值加上引號。
fn quoted(yaml: &str) -> String {
    let line = |line: &str| {
        let Some((key, value)) = line.split_once(':') else { return line.to_string() };
        let is_key = !key.is_empty() && key.chars().all(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '-'));
        let value = value.trim();
        let has_quotes = value.len() > 1 && ['"', '\''].iter().any(|q| value.starts_with(*q) && value.ends_with(*q));
        let special = value.contains(['{', '}', '[', ']', '*', '&', '#', '!', '|', '>', '%', '@', '`']) || value.contains(": ");
        if !is_key || has_quotes || !special {
            return line.to_string();
        }
        format!("{key}: \"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    };
    yaml.lines().map(line).collect::<Vec<_>>().join("\n")
}

/// 文字或清單；其他型別視為沒有 `paths`。
fn list(value: &Value) -> Vec<String> {
    match value {
        Value::String(text) => split_commas(text),
        Value::Sequence(items) => items.iter().filter_map(Value::as_str).flat_map(split_commas).collect(),
        _ => Vec::new(),
    }
}

fn split_commas(text: &str) -> Vec<String> {
    super::patterns::split_top_level(text).map(str::trim).filter(|item| !item.is_empty()).map(str::to_string).collect()
}

#[cfg(test)]
mod tests;
