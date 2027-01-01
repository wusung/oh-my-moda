//! `allowedMcpServers`、`allowManagedMcpServersOnly`（REQ-295）。項目格式與比對沿用 `deniedMcpServers`。

use super::policy_env::PolicyEnv;
use super::url_match::url_allows;
use super::{parse_entry, DeniedMcpRule, SettingsLayer};
use crate::mcp_expand::{expand_pieces, ExpandedServer};
use anyhow::{bail, Result};
use serde_json::Value;

mod url_value;

const KEY: &str = "allowedMcpServers";
const MANAGED_ONLY: &str = "allowManagedMcpServersOnly";

/// 一個白名單項目與它的位置。
#[derive(Debug, Clone, PartialEq, Eq)]
struct AllowRule {
    /// 例如 `managed settings: allowedMcpServers[0]`。
    at: String,
    rule: DeniedMcpRule,
}

/// 有效來源的白名單聯集；沒有任何來源設定時為 None（不限制）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct AllowedMcpServers {
    rules: Option<Vec<AllowRule>>,
}

fn is_project(layer: &str) -> bool {
    matches!(layer, "project" | "local")
}

/// managed 設定是否要求只採用 managed 的白名單；寫在其他層時不生效（FR-295-03）。
fn managed_only(layers: &[SettingsLayer]) -> bool {
    let mut only = false;
    for source in layers.iter().filter(|s| s.value.get(MANAGED_ONLY) == Some(&Value::Bool(true))) {
        if source.layer == "managed" {
            only = true;
        } else {
            crate::debug::log("mcp", format!("{MANAGED_ONLY} in {} settings is ignored: managed settings only", source.layer));
        }
    }
    only
}

/// 新增伺服器前檢查白名單；不符合時回錯誤（FR-295-09）。只讀 `allowedMcpServers`，不檢查黑名單。
pub fn check_addable(name: &str, server: &ExpandedServer) -> Result<()> {
    let layers = crate::settings::broken_files::read_policy_files().layers;
    let mut env = PolicyEnv::default();
    layers.iter().for_each(|source| env.add_layer(&source.layer, &source.value));
    let allowed = AllowedMcpServers::from_layers(&layers, crate::trust::project_allow_applies())?;
    if !allowed.permits(name, server, &env) {
        bail!("MCP server '{name}' 不在 {KEY} 允許的清單內，沒有新增");
    }
    Ok(())
}

impl AllowedMcpServers {
    /// `project_trusted`：資料夾確切受信任；否則忽略專案層的白名單（FR-295-11）。
    /// 被忽略的來源仍檢查格式（FR-295-10）。
    pub(super) fn from_layers(layers: &[SettingsLayer], project_trusted: bool) -> Result<Self> {
        let only = managed_only(layers);
        let mut rules: Option<Vec<AllowRule>> = None;
        for source in layers {
            let Some(list) = source.value.get(KEY).filter(|v| !v.is_null()) else { continue };
            let parsed = parse_list(source, list)?;
            let ignored = (only && source.layer != "managed") || (is_project(&source.layer) && !project_trusted);
            if !ignored {
                rules.get_or_insert_default().extend(parsed);
            }
        }
        if only && rules.is_none() {
            crate::debug::log("mcp", format!("{MANAGED_ONLY} is set without a managed {KEY}: MCP servers are not restricted"));
        }
        Ok(Self { rules })
    }

    /// 伺服器是否可以載入（FR-295-05）。同類型的項目存在時不看名稱，即使該項目因變數而無效。
    pub(super) fn permits(&self, name: &str, server: &ExpandedServer, env: &PolicyEnv) -> bool {
        let Some(rules) = &self.rules else { return true };
        let remote = server.transport().is_remote();
        let mut typed = rules
            .iter()
            .map(|r| &r.rule)
            .filter(|r| if remote { matches!(r, DeniedMcpRule::Url(_)) } else { matches!(r, DeniedMcpRule::Command(_)) })
            .peekable();
        if typed.peek().is_none() {
            return rules.iter().any(|r| matches!(&r.rule, DeniedMcpRule::Name(n) if n == name));
        }
        // 用連線時的解析結果比對，避免特殊寫法讓比對與連線看到不同主機
        let url = server.url().and_then(|u| url::Url::parse(u).ok());
        let command = server.command_line();
        typed.any(|rule| match rule {
            DeniedMcpRule::Name(_) => false,
            DeniedMcpRule::Url(pattern) => {
                let pattern = expand_pieces(pattern, env).and_then(|pieces| url_value::join_checked(&pieces));
                pattern.ok().zip(url.as_ref()).is_some_and(|(p, u)| url_allows(&p, u.as_str()))
            }
            DeniedMcpRule::Command(words) => {
                words.len() == command.len()
                    && words.iter().zip(&command).all(|(w, c)| {
                        expand_pieces(w, env).is_ok_and(|pieces| pieces.iter().map(|p| p.text.as_str()).collect::<String>() == *c)
                    })
            }
        })
    }
}

impl AllowedMcpServers {
    /// 在 debug log 記錄因變數而無效的項目；不記錄變數值（FR-295-06）。
    pub(super) fn log_ignored(&self, env: &PolicyEnv) {
        for entry in self.rules.iter().flatten() {
            if let Some(problem) = problem(&entry.rule, env) {
                crate::debug::log("mcp", format!("{} matches no server: {problem}", entry.at));
            }
        }
    }
}

/// 項目因變數而無效的原因；只含變數名稱。
fn problem(rule: &DeniedMcpRule, env: &PolicyEnv) -> Option<String> {
    let unset = |name: String| format!("variable {name} is not set");
    match rule {
        DeniedMcpRule::Name(_) => None,
        DeniedMcpRule::Command(words) => words.iter().find_map(|w| expand_pieces(w, env).err()).map(unset),
        DeniedMcpRule::Url(pattern) => match expand_pieces(pattern, env) {
            Err(name) => Some(unset(name)),
            Ok(pieces) => url_value::join_checked(&pieces)
                .err()
                .map(|name| format!("the value of variable {name} does not fit its part of the URL")),
        },
    }
}

/// 一般名稱只含英數、`-`、`_`；外掛伺服器以 `plugin:<外掛>:<伺服器>` 比對（REQ-333 FR-333-09）。
fn allowable_name(name: &str) -> bool {
    let plugin_server = name.strip_prefix("plugin:").and_then(|rest| rest.split_once(':'));
    plugin_server.is_some_and(|(plugin, server)| !plugin.is_empty() && !server.is_empty())
        || name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

fn parse_list(source: &SettingsLayer, list: &Value) -> Result<Vec<AllowRule>> {
    let (layer, path) = (&source.layer, source.path.display());
    let Some(items) = list.as_array() else {
        bail!("{layer} settings: {KEY} in {path} must be an array, got {list}");
    };
    let mut rules = Vec::with_capacity(items.len());
    for (idx, entry) in items.iter().enumerate() {
        let rule = parse_entry(source, KEY, idx, entry)?;
        if let DeniedMcpRule::Name(name) = &rule {
            if !allowable_name(name) {
                bail!("{layer} settings: {KEY}[{idx}] in {path}: 'serverName' may only contain letters, digits, '-' and '_', got {name:?}");
            }
        }
        rules.push(AllowRule { at: format!("{layer} settings: {KEY}[{idx}]"), rule });
    }
    Ok(rules)
}

#[cfg(test)]
mod tests;
