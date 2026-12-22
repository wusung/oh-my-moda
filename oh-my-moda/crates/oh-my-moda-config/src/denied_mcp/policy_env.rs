//! `serverUrl`／`serverCommand` 的 `${VAR}`、`${VAR:-default}` 展開（FR-115-12）。

use serde_json::Value;
use std::collections::BTreeMap;

/// 政策項目的變數來源，優先序：managed `env`、啟動環境、`:-default`、使用者層 `env`。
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
            if !value.is_empty() {
                target.entry(key.clone()).or_insert(value);
            }
        }
    }

    /// 展開政策項目。
    pub(super) fn expand_rule(&self, s: &str) -> String {
        expand(s, |var, default| {
            self.managed
                .get(var)
                .cloned()
                .or_else(|| process_env(var))
                .or_else(|| default.map(str::to_string))
                .or_else(|| self.user.get(var).cloned())
        })
    }
}

/// 展開 server 設定值：只看行程環境。
pub(super) fn expand_server(s: &str) -> String {
    expand(s, |var, default| process_env(var).or_else(|| default.map(str::to_string)))
}

/// 空字串視同未設。ommd 不會把設定檔的 `env` 寫進自己的行程環境，因此這裡就是啟動環境。
fn process_env(var: &str) -> Option<String> {
    std::env::var(var).ok().filter(|v| !v.is_empty())
}

/// 逐一以 `lookup(變數名, default)` 取代；查不到換成空字串，未閉合的 `${` 保留原文。
fn expand(s: &str, lookup: impl Fn(&str, Option<&str>) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(pos) = rest.find("${") {
        out.push_str(&rest[..pos]);
        let body = &rest[pos + 2..];
        let Some(end) = body.find('}') else {
            out.push_str("${");
            rest = body;
            continue;
        };
        let inner = &body[..end];
        let (var, default) = match inner.split_once(":-") {
            Some((var, default)) => (var, Some(default)),
            None => (inner, None),
        };
        out.push_str(&lookup(var, default).unwrap_or_default());
        rest = &body[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests;
