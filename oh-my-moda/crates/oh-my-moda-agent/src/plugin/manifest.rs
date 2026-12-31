//! `plugin.json` 的欄位與型別（D-264，對齊 Claude Code 2.1.358 `plugin validate` 的實測結果）。
//!
//! 只供驗證使用：載入外掛時仍忽略壞欄位（REQ-147），由 [`super::layout`]、[`super::hooks`] 各自取用需要的鍵；
//! 新增載入的鍵或改變可接受的型別時，同步更新 [`FIELDS`]。

use oh_my_moda_config::printable::{is_unprintable, printable};
use serde_json::Value;

/// 欄位可接受的型別。
#[derive(Clone, Copy)]
enum Kind {
    /// 任何值；CC 不檢查型別。
    Any,
    Bool,
    Text,
    Object,
    TextList,
    ObjectList,
    /// 字串或物件的陣列。
    MixedList,
    /// 路徑，或路徑的陣列。
    Paths,
    /// 路徑、路徑的陣列，或物件。
    PathsOrObject,
    /// 路徑、行內物件，或兩者的陣列。
    PathsOrInline,
    /// 路徑，或物件的陣列。
    PathOrObjects,
}

/// 已知欄位，依字母序。
const FIELDS: &[(&str, Kind)] = &[
    ("$schema", Kind::Text),
    ("agents", Kind::Paths),
    ("author", Kind::Object),
    ("channels", Kind::ObjectList),
    ("commands", Kind::PathsOrObject),
    ("defaultEnabled", Kind::Bool),
    ("dependencies", Kind::MixedList),
    ("description", Kind::Text),
    ("displayName", Kind::Text),
    ("experimental", Kind::Any),
    ("homepage", Kind::Text),
    ("hooks", Kind::PathsOrInline),
    ("icon", Kind::Any),
    ("keywords", Kind::TextList),
    ("license", Kind::Text),
    ("lspServers", Kind::PathsOrInline),
    ("mcpServers", Kind::PathsOrInline),
    ("monitors", Kind::PathOrObjects),
    ("name", Kind::Text),
    ("outputStyles", Kind::Paths),
    ("repository", Kind::Text),
    ("settings", Kind::Object),
    ("skills", Kind::Paths),
    ("themes", Kind::Paths),
    ("userConfig", Kind::Object),
    ("version", Kind::Text),
    ("workflows", Kind::Paths),
];

impl Kind {
    fn accepts(self, value: &Value) -> bool {
        let list = |item: fn(&Value) -> bool| value.as_array().is_some_and(|items| items.iter().all(item));
        let mixed: fn(&Value) -> bool = |v| v.is_string() || v.is_object();
        match self {
            Kind::Any => true,
            Kind::Bool => value.is_boolean(),
            Kind::Text => value.is_string(),
            Kind::Object => value.is_object(),
            Kind::TextList => list(Value::is_string),
            Kind::ObjectList => list(Value::is_object),
            Kind::MixedList => list(mixed),
            Kind::Paths => value.is_string() || list(Value::is_string),
            Kind::PathsOrObject => mixed(value) || list(Value::is_string),
            Kind::PathsOrInline => mixed(value) || list(mixed),
            Kind::PathOrObjects => value.is_string() || list(Value::is_object),
        }
    }

    fn expected(self) -> &'static str {
        match self {
            Kind::Any => "任何值",
            Kind::Bool => "布林值",
            Kind::Text => "字串",
            Kind::Object => "物件",
            Kind::TextList => "字串的陣列",
            Kind::ObjectList => "物件的陣列",
            Kind::MixedList => "字串或物件的陣列",
            Kind::Paths => "字串或字串的陣列",
            Kind::PathsOrObject => "字串、字串的陣列或物件",
            Kind::PathsOrInline => "字串、物件，或兩者的陣列",
            Kind::PathOrObjects => "字串或物件的陣列",
        }
    }
}

/// 檢查結果；每一項以欄位名稱開頭。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ManifestProblems {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// 檢查已解析的 `plugin.json`，列出所有問題。
pub fn check(manifest: &Value) -> ManifestProblems {
    let mut out = ManifestProblems::default();
    let Some(fields) = manifest.as_object() else {
        out.errors.push(format!("最外層必須是物件，實際為{}", type_name(manifest)));
        return out;
    };
    // 載入時空白名稱視為沒有名稱（`loading::plugin_name`）。
    match fields.get("name") {
        None => out.errors.push("name：缺少必要欄位".to_string()),
        Some(Value::String(name)) if name.trim().is_empty() => out.errors.push("name：不得為空".to_string()),
        Some(_) => {}
    }
    for (field, value) in fields {
        let shown = printable(field);
        match FIELDS.iter().find(|(name, _)| name == field) {
            None => out.warnings.push(format!("{shown}：未知欄位，載入時會忽略")),
            Some((_, kind)) if kind.accepts(value) => out.errors.extend(value_error(field, value)),
            Some((_, kind)) => out.errors.push(wrong_type(&shown, *kind, value)),
        }
    }
    out
}

/// 已知欄位 `field` 的問題；沒有問題，或是未知欄位時為 `None`。
pub(super) fn field_error(field: &str, value: &Value) -> Option<String> {
    let (_, kind) = FIELDS.iter().find(|(name, _)| *name == field)?;
    if kind.accepts(value) { value_error(field, value) } else { Some(wrong_type(&printable(field), *kind, value)) }
}

/// 型別正確之後的內容檢查（D-267，對齊 CC 2.1.357 的實測結果）。
fn value_error(field: &str, value: &Value) -> Option<String> {
    match (field, value) {
        ("author", Value::Object(author)) => match author.get("name") {
            None => Some("author.name：缺少必要欄位".to_string()),
            Some(Value::String(name)) if name.is_empty() => Some("author.name：不得為空".to_string()),
            Some(Value::String(_)) => None,
            Some(other) => Some(wrong_type("author.name", Kind::Text, other)),
        },
        // 不限協定；`reqwest::Url` 與 CC 一樣依 WHATWG 規則解析。
        ("homepage", Value::String(url)) => {
            reqwest::Url::parse(url).is_err().then(|| "homepage：不是絕對網址（例：https://example.com）".to_string())
        }
        ("name", Value::String(name)) if !name.trim().is_empty() => {
            name.contains(|c| c == ' ' || is_unprintable(c)).then(|| "name：不得含空白或控制字元".to_string())
        }
        _ => None,
    }
}

fn wrong_type(field: &str, kind: Kind, value: &Value) -> String {
    format!("{field}：型別錯誤，應為{}，實際為{}", kind.expected(), type_name(value))
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "布林值",
        Value::Number(_) => "數字",
        Value::String(_) => "字串",
        Value::Array(_) => "陣列",
        Value::Object(_) => "物件",
    }
}

#[cfg(test)]
mod tests;
