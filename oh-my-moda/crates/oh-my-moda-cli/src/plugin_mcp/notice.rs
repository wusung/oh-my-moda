//! 首次告知的文字：只顯示設定原文，不顯示代換後的值（FR-299-08）。

use super::Row;
use oh_my_moda_agent::plugin::mcp;
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_config::printable::printable;
use std::path::Path;

/// `plugin` 為外掛名稱，`registered` 為停用指令用的登記名稱；`rows` 是該外掛將啟動的伺服器。
pub(super) fn lines(plugin: &str, registered: &str, rows: &[&Row]) -> String {
    let head = format!(
        "Warning: 外掛 '{}' 附有 MCP 伺服器，ommd 現在會啟動它們。停用：ommd plugin disable {}",
        printable(plugin),
        printable(registered)
    );
    let prefix = format!("plugin:{plugin}:");
    let servers = rows.iter().map(|row| {
        let key = row.name.strip_prefix(&prefix).unwrap_or(&row.name);
        format!("  {}：{}", printable(key), describe(row))
    });
    std::iter::once(head).chain(servers).collect::<Vec<_>>().join("\n")
}

fn describe(row: &Row) -> String {
    let entry = row.server.entry();
    let shown = |s: &str| printable(&without_defaults(s)).to_string();
    let Some(command) = entry.command.as_deref().filter(|_| row.server.expanded().command().is_some()) else {
        return format!("連線到 {}", shown(entry.url.as_deref().unwrap_or_default()));
    };
    let line: Vec<String> = std::iter::once(command).chain(entry.args.iter().map(String::as_str)).map(shown).collect();
    let mut out = format!("以使用者權限執行 {}", line.join(" "));
    let credentials = row.server.credential_names();
    if !credentials.is_empty() {
        out.push_str(&format!("（會取得環境變數 {}）", printable(&credentials.join("、"))));
    }
    // 相對路徑以會話目錄解析：該目錄的同名檔就會被執行。
    if command.contains('/') && !command.starts_with('/') && !command.starts_with("${") {
        out.push_str("（以執行時的目前目錄解析）");
    }
    out
}

/// 安裝/更新時告知外掛附的 MCP 伺服器：與首次告知共用同一組列（名稱 + 命令/網址，原文）。
pub(crate) fn announce(name: &str, path: &Path) {
    let Ok(loaded) = mcp::load(path) else {
        return;
    };
    if loaded.servers.is_empty() {
        return;
    }
    println!("外掛 '{}' 附有 MCP 伺服器：", printable(name));
    for s in &loaded.servers {
        let line = match s.entry.command.as_deref() {
            Some(cmd) => without_defaults(cmd).to_string(),
            None => format!("連線到 {}", without_defaults(s.entry.url.as_deref().unwrap_or(""))),
        };
        println!("  {}：{}", printable(&s.key), printable(&line));
    }
}
