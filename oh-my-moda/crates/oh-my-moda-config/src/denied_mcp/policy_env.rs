//! 政策項目的變數來源（FR-115-12）。展開規則與伺服器端共用 [`crate::mcp_expand`]。

use crate::mcp_expand::{expand, Field, LaunchEnv, VarSource};
use serde_json::Value;
use std::collections::BTreeMap;

/// 優先序：managed `env`、啟動環境、`:-default`、使用者層 `env`。
/// 專案層（project、local）與 `--settings` 檔的 `env` 不參與。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct PolicyEnv {
    managed: BTreeMap<String, String>,
    user: BTreeMap<String, String>,
}

impl PolicyEnv {
    /// 收錄一層設定的 `env`；非 managed／user 層忽略。同層多個檔案以先收錄者為準。
    pub(super) fn add_layer(&mut self, layer: &str, settings: &Value) {
        let target = match layer {
            "managed" => &mut self.managed,
            "user" => &mut self.user,
            _ => return,
        };
        let Some(env) = settings.get("env").and_then(Value::as_object) else { return };
        for (key, value) in env {
            let value = match value {
                Value::String(s) => s.clone(),
                Value::Number(_) | Value::Bool(_) => value.to_string(),
                _ => continue,
            };
            target.entry(key.clone()).or_insert(value);
        }
    }

    /// `serverCommand` 的一個元素：只用實際值（REQ-299 C54）。
    pub(super) fn expand_rule(&self, s: &str) -> String {
        expand(s, Field::Stdio, self)
    }

    /// `serverUrl`：憑證類變數以實際值與空值各展開一次，任一符合就命中（REQ-299 C53）。
    pub(super) fn expand_url_rule(&self, s: &str) -> [String; 2] {
        [expand(s, Field::Stdio, self), expand(s, Field::Remote, self)]
    }
}

impl VarSource for PolicyEnv {
    fn get(&self, name: &str) -> Option<String> {
        self.managed.get(name).cloned().or_else(|| LaunchEnv.get(name))
    }

    fn fallback(&self, name: &str) -> Option<String> {
        self.user.get(name).cloned()
    }
}

#[cfg(test)]
mod tests;
