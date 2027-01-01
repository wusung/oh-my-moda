//! `plugin validate` 的 MCP 伺服器檢查（REQ-333 FR-333-16）。
//! 複用 A1（`oh_my_moda_agent::plugin::mcp::load`）的規則，不另寫一套。

use super::Report;
use oh_my_moda_agent::plugin::mcp;
use oh_my_moda_config::mcp_transport::McpTransport;
use oh_my_moda_config::printable::printable;
use std::path::Path;

/// 目錄：載入外掛的 MCP 設定，會被略過的項目回報為錯誤（`.mcpb` 等為警告）。
pub(super) fn check_dir(dir: &Path, report: &mut Report) -> bool {
    let shown = printable(&dir.to_string_lossy());
    match mcp::load(dir) {
        Ok(loaded) => {
            let mut found = !loaded.servers.is_empty();
            for p in &loaded.problems {
                let item = p.server.as_deref().unwrap_or("伺服器");
                let line = format!("{shown}：{item}：{}", p.reason);
                if p.unsupported {
                    report.warnings.push(format!("warning: PLG_VALIDATE_MCP {line}"));
                } else {
                    report.errors.push(format!("Error: PLG_VALIDATE_MCP {line}"));
                    found = false;
                }
            }
            found
        }
        Err(problem) => {
            report.errors.push(format!(
                "Error: PLG_VALIDATE_MCP {shown}：{}：{}",
                problem.file, problem.reason
            ));
            false
        }
    }
}

/// 直接指定的清單檔：解析其中的伺服器表並套用相同的有效性規則。
pub(super) fn check_file(file: &Path, report: &mut Report) -> bool {
    let shown = printable(&file.to_string_lossy());
    let Ok(text) = std::fs::read_to_string(file) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        report.errors.push(format!("Error: PLG_VALIDATE_MCP {shown}：不是有效的 JSON"));
        return false;
    };
    let Some(table) = value.get("mcpServers").unwrap_or(&value).as_object() else {
        report.errors.push(format!("Error: PLG_VALIDATE_MCP {shown}：伺服器表必須是物件"));
        return false;
    };
    let mut found = !table.is_empty();
    for (key, server) in table {
        let Ok(entry) = serde_json::from_value::<oh_my_moda_config::mcp::McpServerEntry>(server.clone()) else {
            report.errors.push(format!(
                "Error: PLG_VALIDATE_MCP {shown}：'{key}'：格式錯誤（必須是物件，欄位型別須正確）"
            ));
            found = false;
            continue;
        };
        let filled = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());
        if !filled(&entry.command) && !filled(&entry.url) {
            report.errors.push(format!("Error: PLG_VALIDATE_MCP {shown}：'{key}'：缺少 command 或 url"));
            found = false;
            continue;
        }
        let kind = entry.kind.as_deref().or(entry.legacy_kind.as_deref()).unwrap_or_default();
        match McpTransport::resolve(kind, entry.command.is_some()) {
            McpTransport::Unsupported(_) => {
                report.errors.push(format!("Error: PLG_VALIDATE_MCP {shown}：'{key}'：type 不支援"));
                found = false;
            }
            McpTransport::Stdio if !filled(&entry.command) => {
                report.errors.push(format!("Error: PLG_VALIDATE_MCP {shown}：'{key}'：本機類型缺少 command"));
                found = false;
            }
            t if t.is_remote() && !filled(&entry.url) => {
                report.errors.push(format!("Error: PLG_VALIDATE_MCP {shown}：'{key}'：遠端類型缺少 url"));
                found = false;
            }
            _ => {}
        }
        // 相對路徑的 command 建議使用 ${CLAUDE_PLUGIN_ROOT}。
        if let Some(cmd) = &entry.command {
            if cmd.contains('/') && !cmd.starts_with('/') && !cmd.starts_with("${") {
                report.warnings.push(format!(
                    "warning: PLG_VALIDATE_MCP {shown}：'{key}'：相對路徑命令 '{cmd}' 建議使用 ${{CLAUDE_PLUGIN_ROOT}}/…"
                ));
            }
        }
    }
    found
}
