//! `plugin validate` 的 Provides / Runs / Hosts 資料收集（SA-145）。
//!
//! 僅讀取外掛目錄內的檔案，不執行命令、不建立網路連線、不跨出外掛目錄。
//! 收集結果不在此輸出，供 `output.rs` 渲染三段區段。

use oh_my_moda_agent::plugin::{discover_loadable, display_url};
use oh_my_moda_config::printable::printable;
use reqwest::Url;
use serde_json::{json, Value};
use std::path::Path;

/// 從外掛目錄收集的驗證補充資訊。
#[derive(Debug, Default)]
pub struct Catalog {
    pub name: String,
    pub is_marketplace: bool,
    pub provides_hooks: Vec<String>,
    pub provides_mcp: Vec<String>,
    pub provides_skills: Vec<String>,
    pub provides_commands: Vec<String>,
    pub runs_mcp_env: Vec<(String, Vec<String>)>,
    pub runs_inline_shell: Vec<(String, String)>,
    pub hosts: Vec<String>,
}

/// 判斷目錄是否為 marketplace（含 `marketplace.json`，或 manifest 內有 `plugins` 鍵）。
fn is_marketplace_dir(root: &Path) -> bool {
    for name in ["marketplace.json", ".claude-plugin/marketplace.json"] {
        if root.join(name).is_file() {
            return true;
        }
    }
    read_manifest(root).is_some_and(|v| v.get("plugins").is_some())
}

/// 讀取外掛根目錄的 manifest（`.claude-plugin/plugin.json` 優先，其次根目錄 `plugin.json`）。
/// 不跟隨離開目錄的符號連結：僅讀位於目錄內的兩個固定位置。
fn read_manifest(root: &Path) -> Option<Value> {
    for name in ["plugin.json", ".claude-plugin/plugin.json"] {
        let p = root.join(name);
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_file()) {
            if let Ok(text) = std::fs::read_to_string(&p) {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    return Some(v);
                }
            }
        }
    }
    None
}

/// 外掛名稱：manifest `name`，否則目錄名稱。
fn plugin_name(root: &Path) -> String {
    read_manifest(root)
        .and_then(|v| {
            v.get("name")
                .and_then(|n| n.as_str())
                .map(|s| s.trim().to_string())
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| root.file_name().unwrap_or_default().to_string_lossy().into_owned())
}

/// 從 `commands` 欄位的單一項目取出命令名稱：字串取路徑最後一段，物件取 `name`。
fn command_name(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Path::new(s)
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.trim_end_matches(|c| c == '.' || c == '/' || c == '\\').to_string()),
        Value::Object(obj) => obj.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()),
        _ => None,
    }
}

/// 從 URL 字串取出主機（去帳密、查詢字串與片段；解析失敗則回傳 None）。
fn host_of(url: &str) -> Option<String> {
    Url::parse(url).ok().and_then(|u| u.host_str().map(|h| h.to_string()))
}

/// 顯示用網址：去帳密、查詢字串與片段；解析失敗則印原字串。
fn show_url(url: &str) -> String {
    Url::parse(url)
        .ok()
        .map(|u| display_url(&u))
        .unwrap_or_else(|| printable(url))
}

/// Hook 的 `command` 內容可能是明文憑證（SA-348：輸出不得洩漏金鑰）。疑似金鑰不原樣列在 `Provides`，改以 `<redacted>` 顯示；一般命令照 `printable` 輸出，與 CC 2.1.358 對齊。
fn display_command(command: &str) -> String {
    if is_likely_credential(command) {
        "<redacted>".to_string()
    } else {
        printable(command)
    }
}

/// 命令的第一個 token 以金鑰常見前綴（如 Anthropic `sk-` 開頭的 API 金鑰）開頭，視為疑似明文憑證。
fn is_likely_credential(command: &str) -> bool {
    command
        .split_whitespace()
        .next()
        .is_some_and(|token| token.starts_with("sk-"))
}

/// 收集外掛的 Provides / Runs / Hosts 資料。
pub fn collect(path: &Path) -> Catalog {
    let mut cat = Catalog::default();
    cat.is_marketplace = is_marketplace_dir(path);
    if cat.is_marketplace {
        return cat;
    }
    cat.name = plugin_name(path);
    let Ok(loadable) = discover_loadable(path) else {
        return cat;
    };

    // Provides: hooks
    for hook in &loadable.hooks {
        for cmd in &hook.group.hooks {
            match cmd.kind.as_str() {
                "http" => {
                    let url = printable(&cmd.http.url);
                    cat.provides_hooks
                        .push(format!("hooks: {} {} http {}", hook.event, hook.group.matcher, show_url(&cmd.http.url)));
                    if let Some(host) = host_of(&cmd.http.url) {
                        cat.hosts.push(host);
                    }
                }
                _ => cat.provides_hooks.push(format!(
                    "hooks: {} {} command \"{}\"",
                    hook.event,
                    hook.group.matcher,
                    display_command(&cmd.command)
                )),
            }
        }
    }

    // Provides: mcpServers；Runs: mcpServerEnv；Hosts: MCP http 主機
    for server in &loadable.mcp.servers {
        if let Some(url) = &server.entry.url {
            cat.provides_mcp
                .push(format!("mcpServers: {} http {}", server.key, show_url(url)));
            if let Some(host) = host_of(url) {
                cat.hosts.push(host);
            }
        } else if let Some(cmd) = &server.entry.command {
            let args_json = serde_json::to_string(&server.entry.args).unwrap_or_else(|_| "[]".to_string());
            cat.provides_mcp
                .push(format!("mcpServers: {} stdio {} {}", server.key, cmd, args_json));
        }
        if !server.entry.env.is_empty() {
            let keys: Vec<String> = server.entry.env.keys().cloned().collect();
            cat.runs_mcp_env.push((server.key.clone(), keys));
        }
    }

    // Provides: skills；Runs: inlineShell（技能 install 欄位）
    for skill in &loadable.skills {
        cat.provides_skills.push(format!("{}:{}", cat.name, skill.name));
        if let Some(install) = &skill.install {
            if !install.trim().is_empty() {
                cat.runs_inline_shell
                    .push((format!("{}:{}", cat.name, skill.name), install.clone()));
            }
        }
    }

    // Provides: commands（manifest 的 `commands` 欄位）
    if let Some(manifest) = read_manifest(path) {
        if let Some(commands) = manifest.get("commands") {
            match commands {
                Value::Array(items) => {
                    for item in items {
                        if let Some(name) = command_name(item) {
                            cat.provides_commands.push(format!("{}:{}", cat.name, name));
                        }
                    }
                }
                _ => {
                    if let Some(name) = command_name(commands) {
                        cat.provides_commands.push(format!("{}:{}", cat.name, name));
                    }
                }
            }
        }
    }

    cat
}

#[cfg(test)]
mod tests;
