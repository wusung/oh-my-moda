//! `plugin validate` 的 Provides / Runs / Hosts 輸出（SA-145）。
//!
//! 三段區段依序輸出：`Provides:`、`Runs:`、`Hosts:`。marketplace 目錄不輸出任何區段。

use super::catalog::Catalog;
use oh_my_moda_config::printable::printable;

const INDENT: &str = "  ❯ ";

/// 渲染 Provides 區段；無項目時僅保留標題與空行。
pub fn render_provides(cat: &Catalog) -> String {
    let mut out = String::from("Provides:\n\n");
    for line in &cat.provides_hooks {
        out.push_str(&format!("{}{}\n", INDENT, line));
    }
    for line in &cat.provides_mcp {
        out.push_str(&format!("{}{}\n", INDENT, line));
    }
    for line in &cat.provides_skills {
        out.push_str(&format!("{}skills: {}\n", INDENT, line));
    }
    for line in &cat.provides_commands {
        out.push_str(&format!("{}commands: {}\n", INDENT, line));
    }
    out
}

/// 渲染 Runs 區段；無項目時僅保留標題與空行。
pub fn render_runs(cat: &Catalog) -> String {
    let mut out = String::from("Runs:\n\n");
    for (server, keys) in &cat.runs_mcp_env {
        let keys_json = serde_json::to_string(keys).unwrap_or_else(|_| "[]".to_string());
        out.push_str(&format!("{}mcpServerEnv: {} {}\n", INDENT, server, keys_json));
    }
    for (skill, content) in &cat.runs_inline_shell {
        out.push_str(&format!("{}inlineShell: {} \"{}\"\n", INDENT, skill, printable(content)));
    }
    out
}

/// 渲染 Hosts 區段；無主機時回傳空字串（不輸出 `Hosts:` 行）。
pub fn render_hosts(cat: &Catalog) -> String {
    if cat.hosts.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for host in &cat.hosts {
        out.push_str(&format!("Hosts: {}\n", host));
    }
    out
}
