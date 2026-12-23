//! `~/.claude/settings.json` 的 `env` 區塊後備查找。

use dirs::home_dir;
use std::collections::HashMap;

/// 讀取 `~/.claude/settings.json` 的 `env` 區塊（Claude Code 風格，缺失則回傳空映射）。
fn claude_settings_env() -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(home) = home_dir() {
        let path = home.join(".claude").join("settings.json");
        if let Ok(content) = crate::link_registry::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(env_obj) = v.get("env").and_then(|e| e.as_object()) {
                    for (k, v) in env_obj {
                        if let Some(s) = v.as_str() {
                            if !s.is_empty() {
                                map.insert(k.clone(), s.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    map
}
/// 依序查找 `key`：程序環境變數、舊名別補（一次警告）、`~/.claude/settings.json` 的 `env` 區塊。
pub(crate) fn env_or_claude(key: &str) -> Option<String> {
    if let Some(v) = crate::env::lookup_env(key) {
        return Some(v);
    }
    let claude = claude_settings_env();
    if let Some(v) = claude.get(key) {
        crate::env::warn_claude_settings_once();
        return Some(v.clone());
    }
    for legacy in crate::env::legacy_names(key) {
        if let Some(v) = claude.get(*legacy) {
            crate::env::warn_legacy_env_once();
            crate::env::warn_claude_settings_once();
            return Some(v.clone());
        }
    }
    None
}
