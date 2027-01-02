//! 外掛附的 MCP 伺服器（REQ-333 FR-333-03～08）：代換外掛的三個路徑變數，並判定重複。

use super::{McpServer, McpServerEntry};
use crate::mcp_source::McpSource;
use crate::denied_mcp::url_match::same_url;
use crate::mcp_expand::{server_vars, RawServer, VarSource};
use std::collections::BTreeMap;

const ROOT: &str = "CLAUDE_PLUGIN_ROOT";
const DATA: &str = "CLAUDE_PLUGIN_DATA";
const PROJECT: &str = "CLAUDE_PROJECT_DIR";

/// 一個外掛代換用的名稱與路徑。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDirs {
    pub plugin: String,
    pub root: String,
    pub data: String,
    pub project: String,
}

impl PluginDirs {
    fn get(&self, name: &str) -> Option<&str> {
        match name {
            ROOT => Some(&self.root),
            DATA => Some(&self.data),
            PROJECT => Some(&self.project),
            _ => None,
        }
    }
}

/// 三個路徑變數回外掛的值，其餘交給 `base`。
struct PluginVars<'a, B> {
    dirs: &'a PluginDirs,
    base: B,
}

impl<B: VarSource> VarSource for PluginVars<'_, B> {
    fn get(&self, name: &str) -> Option<String> {
        self.dirs.get(name).map(str::to_string).or_else(|| self.base.get(name))
    }

    fn fallback(&self, name: &str) -> Option<String> {
        self.base.fallback(name)
    }

    /// 路徑不是機密：工具結果中的專案路徑不可換回變數名稱。
    fn is_public(&self, name: &str) -> bool {
        self.dirs.get(name).is_some()
    }
}

impl McpServer {
    /// 回傳（`plugin:<外掛>:<鍵>`，伺服器）。本機伺服器另收到三個路徑變數，外掛自己的 `env` 優先。
    pub fn from_plugin(key: &str, entry: McpServerEntry, dirs: &PluginDirs, origin: &str) -> (String, McpServer) {
        let name = format!("plugin:{}:{key}", dirs.plugin);
        let mut server = McpServer::new(&name, entry, &PluginVars { dirs, base: server_vars() }, origin, McpSource::Plugin);
        server.plugin = Some(dirs.plugin.clone());
        if server.expanded.command().is_some() {
            for (var, value) in [(ROOT, &dirs.root), (DATA, &dirs.data), (PROJECT, &dirs.project)] {
                server.expanded.default_env(var, value);
            }
        }
        (name, server)
    }

    /// 提供此伺服器的外掛；其他來源為 `None`。
    pub fn plugin(&self) -> Option<&str> {
        self.plugin.as_deref()
    }

    /// 與先前的伺服器是否重複。本機比命令與參數，`earlier` 也來自外掛時再比設定中的 `env`；
    /// 遠端只比正規化後的網址。
    pub fn duplicates(&self, earlier: &McpServer) -> bool {
        let (mine, theirs) = (self.expanded(), earlier.expanded());
        if let (Some(a), Some(b)) = (mine.url(), theirs.url()) {
            return same_url(a, b);
        }
        let line = mine.command_line();
        !line.is_empty()
            && line == theirs.command_line()
            && (earlier.plugin().is_none() || self.configured_env() == earlier.configured_env())
    }

    /// 設定裡列出的 `env`（代換後），不含自動補的路徑變數。
    fn configured_env(&self) -> BTreeMap<&str, &str> {
        let env = self.expanded.env();
        self.entry.env.keys().filter_map(|k| Some((k.as_str(), env.get(k)?.as_str()))).collect()
    }

    /// 本機伺服器的 `command`、`args`、`env` 引用的憑證類變數名稱。
    pub fn credential_names(&self) -> Vec<String> {
        if self.expanded.command().is_none() {
            return Vec::new();
        }
        let raw = RawServer {
            kind: "",
            command: self.entry.command.as_deref(),
            args: &self.entry.args,
            env: &self.entry.env,
            url: None,
            headers: &self.entry.headers,
        };
        raw.references().into_iter().filter(|u| u.credential && u.in_stdio).map(|u| u.name).collect()
    }
}

#[cfg(test)]
mod tests;
