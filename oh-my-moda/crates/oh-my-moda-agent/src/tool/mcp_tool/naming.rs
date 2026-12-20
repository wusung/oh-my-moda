//! SA-305 FR-287-02：MCP 工具名正規化（對標 Claude Code）。

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

/// `A-Z a-z 0-9 _ -` 以外的字元換成 `_`。
pub fn normalize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect()
}

/// 送給模型的工具名 `mcp__<server>__<tool>`（兩段皆正規化）。
pub fn tool_name(server: &str, tool: &str) -> String {
    oh_my_moda_config::mcp_rules::full_name(&normalize(server), &normalize(tool))
}

/// plugin 提供的 server：`mcp__plugin_<plugin>_<server>__<tool>`（plugin MCP 落地時使用）。
pub fn plugin_tool_name(plugin: &str, server: &str, tool: &str) -> String {
    format!("mcp__plugin_{}_{}__{}", normalize(plugin), normalize(server), normalize(tool))
}

/// [`crate::tool::Tool`] 以 `&'static str` 回傳名稱與說明；MCP 工具的字串在 session
/// 內只配置一次（同一字串重複出現時共用），`list_changed` 重整不會一再配置。
pub(crate) fn intern(s: &str) -> &'static str {
    static POOL: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut pool = POOL.get_or_init(Default::default).lock().unwrap();
    if let Some(existing) = pool.get(s) {
        return existing;
    }
    let leaked: &'static str = Box::leak(s.to_string().into_boxed_str());
    pool.insert(leaked);
    leaked
}
