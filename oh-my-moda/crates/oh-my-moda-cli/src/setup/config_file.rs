//! `--config` 設定檔（REQ-022、D-273）：只採用 `model` 與 `max_tokens`，其他鍵不生效並提示。

use crate::args::Args;
use serde_json::{Map, Value};
use std::path::Path;

#[cfg(test)]
mod tests;

const INVALID: &str = "invalid config file";

/// 設定檔中會採用的選項。
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Overrides {
    model: Option<String>,
    max_tokens: Option<String>,
    /// 不採用的鍵名。
    ignored: Vec<String>,
}

/// 讀取 JSON 或 YAML 設定檔。錯誤訊息不含檔案內的值：可能是金鑰。
pub(crate) fn load(path: &Path) -> Result<Overrides, String> {
    parse(&std::fs::read_to_string(path).map_err(|_| INVALID)?)
}

fn parse(text: &str) -> Result<Overrides, String> {
    let value: Value = serde_json::from_str(text).or_else(|_| serde_yaml::from_str(text)).map_err(|_| INVALID)?;
    let map = match value {
        Value::Object(map) => map,
        Value::Null => Map::new(), // 空檔
        _ => return Err(INVALID.into()),
    };
    let mut found = Overrides::default();
    for (key, value) in map {
        match (key.as_str(), value) {
            ("model" | "max_tokens", Value::Null) => {}
            ("model", Value::String(name)) if !name.trim().is_empty() => found.model = Some(name),
            ("model", _) => return Err(bad_value("model", "must be a non-empty string")),
            ("max_tokens", value) => match tokens(&value) {
                Some(n) => found.max_tokens = Some(n.to_string()),
                None => return Err(bad_value("max_tokens", "must be an integer from 1 to 4294967295")),
            },
            _ => found.ignored.push(key),
        }
    }
    Ok(found)
}

fn bad_value(key: &str, rule: &str) -> String {
    format!("--config: invalid value for '{key}': {rule}")
}

/// 接受整數與內容為整數的字串，範圍與 `--max-tokens` 相同。
fn tokens(value: &Value) -> Option<u32> {
    let number: Option<u32> = match value {
        Value::String(text) => text.parse().ok(),
        other => other.as_u64().and_then(|n| u32::try_from(n).ok()),
    };
    number.filter(|n| *n >= 1)
}

impl Overrides {
    /// 命令列旗標優先；不採用的鍵提示一次。
    pub(crate) fn apply(self, args: &mut Args) {
        if let Some(warning) = self.warning() {
            eprintln!("{warning}");
        }
        args.model = args.model.take().or(self.model);
        args.max_tokens = args.max_tokens.take().or(self.max_tokens);
    }

    /// 只列鍵名，不列值。
    fn warning(&self) -> Option<String> {
        let keys: Vec<String> = self.ignored.iter().map(|key| key.escape_debug().to_string()).collect();
        (!keys.is_empty()).then(|| {
            format!("warning: --config: only 'model' and 'max_tokens' are used; ignored: {}. Use --settings for other options.", keys.join(", "))
        })
    }
}
