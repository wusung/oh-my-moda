//! Plan usage breakdown（REQ-081 FR-081-05）：按 skill／subagent／plugin／MCP server
//! 歸因近期用量，列出 share ≥10% 者並給建議；`d`／`w` 切換 24h／7d 視窗。
//!
//! 資料來源為本機 session 歷史（`*.messages.jsonl`，依檔案修改時間判斷是否落在視窗內），
//! 數字為本機近似，不含其他裝置／claude.ai。

use oh_my_moda_agent::history::{estimate_tokens, HistoryEntry};
use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// 歸因視窗：`d`＝最近 24 小時、`w`＝最近 7 天。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Window {
    #[default]
    Day,
    Week,
}

impl Window {
    pub(crate) fn duration(self) -> Duration {
        match self {
            Window::Day => Duration::from_secs(24 * 3600),
            Window::Week => Duration::from_secs(7 * 24 * 3600),
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Window::Day => "近 24 小時",
            Window::Week => "近 7 天",
        }
    }
}

/// 解析 `--window`：`d`／`24h`／`day` → Day；`w`／`7d`／`week` → Week。
pub(crate) fn parse_window(s: &str) -> Result<Window, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "d" | "24h" | "day" => Ok(Window::Day),
        "w" | "7d" | "week" => Ok(Window::Week),
        other => Err(format!("無效的視窗 `{other}`（可用：d／24h、w／7d）")),
    }
}

/// plan usage breakdown 的單一資源項（share ≥10% 才列出）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ResourceUsage {
    pub(crate) name: String,
    pub(crate) tokens: u64,
    pub(crate) share: f64,
}

/// 視窗內的歸因結果：各資源 tokens 與全部 tokens。
#[derive(Debug, Clone, Default)]
pub(crate) struct Attribution {
    pub(crate) resources: HashMap<String, u64>,
    pub(crate) total_tokens: u64,
    /// 任何紀錄缺少 API usage 而退回本地估算時為 true。
    pub(crate) estimated: bool,
}

/// 工具名稱對應的歸因資源；非 skill／subagent／plugin／MCP 的工具回傳 `None`。
pub(crate) fn resource_for_tool(name: &str, args: &serde_json::Value) -> Option<String> {
    if let Some(rest) = name.strip_prefix("mcp__") {
        let server = rest.split("__").next().unwrap_or(rest);
        return Some(match server.strip_prefix("plugin_") {
            Some(plugin) => format!("plugin {plugin}"),
            None => format!("MCP server {server}"),
        });
    }
    match name {
        "Task" | "Agent" => Some("subagents".to_string()),
        "Skill" => {
            let skill = ["skill", "name", "command"]
                .iter()
                .find_map(|k| args.get(*k).and_then(|v| v.as_str()))
                .unwrap_or("(unnamed)");
            Some(format!("skill {skill}"))
        }
        _ => None,
    }
}

/// 從單一 session 歷史累加歸因（tool 呼叫參數＋對應 tool result 計入該資源）。
pub(crate) fn attribute_entries(entries: &[HistoryEntry], acc: &mut Attribution) {
    let mut call_owner: HashMap<String, String> = HashMap::new();
    for entry in entries {
        match entry {
            HistoryEntry::User { text } | HistoryEntry::Injected { text } => acc.total_tokens += estimate_tokens(text),
            HistoryEntry::Assistant { usage, text, tool_calls, .. } => {
                match usage {
                    Some(u) => {
                        acc.total_tokens += u.input_tokens + u.output_tokens;
                        // 有 API usage 時，資源歸因仍依參數長度估算，但不重複累進 total。
                        for call in tool_calls {
                            if let Some(res) = resource_for_tool(&call.name, &call.arguments) {
                                *acc.resources.entry(res.clone()).or_default() += estimate_tokens(&call.arguments.to_string());
                                call_owner.insert(call.id.clone(), res);
                            }
                        }
                    }
                    None => {
                        acc.estimated = true;
                        acc.total_tokens += estimate_tokens(text);
                        for call in tool_calls {
                            let t = estimate_tokens(&call.arguments.to_string());
                            acc.total_tokens += t;
                            if let Some(res) = resource_for_tool(&call.name, &call.arguments) {
                                *acc.resources.entry(res.clone()).or_default() += t;
                                call_owner.insert(call.id.clone(), res);
                            }
                        }
                    }
                }
            }
            HistoryEntry::ToolResult {
                tool_call_id,
                content,
                ..
            } => {
                let t = estimate_tokens(content);
                acc.total_tokens += t;
                if let Some(res) = call_owner.get(tool_call_id) {
                    *acc.resources.entry(res.clone()).or_default() += t;
                }
            }
        }
    }
}

/// 掃描 session 目錄中修改時間落在視窗內的歷史檔並歸因。
pub(crate) fn collect_window(dir: &Path, window: Window, now: SystemTime) -> Attribution {
    let mut acc = Attribution::default();
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return acc;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let is_history = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".messages.jsonl"));
        if !is_history {
            continue;
        }
        let recent = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| now.duration_since(m).ok().or(Some(Duration::ZERO)))
            .is_some_and(|age| age <= window.duration());
        if recent {
            if let Ok(active) = oh_my_moda_agent::history::read_active_history(&path) {
                attribute_entries(&active.entries, &mut acc);
                // REQ-310：摘要請求的用量計入總計。
                for u in &active.compaction.usages {
                    acc.total_tokens += u.input_tokens + u.output_tokens;
                }
            }
        }
    }
    acc
}

/// 計算 breakdown（share＝資源 tokens／視窗內全部 tokens；≥10% 才列出，依 tokens 降冪）。
pub(crate) fn plan_breakdown(resources: &[(&str, u64)], total: u64) -> Vec<ResourceUsage> {
    if total == 0 {
        return Vec::new();
    }
    let mut out: Vec<ResourceUsage> = resources
        .iter()
        .map(|(name, tokens)| ResourceUsage {
            name: name.to_string(),
            tokens: *tokens,
            share: *tokens as f64 / total as f64 * 100.0,
        })
        .filter(|r| r.share >= 10.0)
        .collect();
    out.sort_by(|a, b| b.tokens.cmp(&a.tokens).then_with(|| a.name.cmp(&b.name)));
    out
}

/// 單列建議（對應 Claude Code 的 Recommendations 列）。
pub(crate) fn recommendation(r: &ResourceUsage) -> String {
    let action = if let Some(server) = r.name.strip_prefix("MCP server ") {
        format!("Disable MCP server `{server}` when unused (/mcp)")
    } else if let Some(plugin) = r.name.strip_prefix("plugin ") {
        format!("Disable plugin `{plugin}` when unused (/plugin)")
    } else if let Some(skill) = r.name.strip_prefix("skill ") {
        format!("Trim skill `{skill}` instructions")
    } else {
        "Narrow subagent prompts and limit fan-out".to_string()
    };
    format!("{:.0}% {} · {} tokens", r.share, action, r.tokens)
}

/// 建構 breakdown 區塊文字。
pub(crate) fn render(att: &Attribution, window: Window) -> String {
    let mut out = String::new();
    writeln!(
        out,
        "Plan usage breakdown（{}；本機近似，不含其他裝置/claude.ai；--window d|w 切換 24h/7d）：",
        window.label()
    )
    .unwrap();
    let pairs: Vec<(&str, u64)> = att
        .resources
        .iter()
        .map(|(k, v)| (k.as_str(), *v))
        .collect();
    let rows = plan_breakdown(&pairs, att.total_tokens);
    if rows.is_empty() {
        writeln!(
            out,
            "  資料不足（視窗內無 share ≥10% 的 skill／subagent／plugin／MCP server）"
        )
        .unwrap();
        return out;
    }
    for r in &rows {
        writeln!(
            out,
            "  {}: {} tokens ({:.0}% share)",
            r.name, r.tokens, r.share
        )
        .unwrap();
    }
    writeln!(out, "Recommendations：").unwrap();
    for r in &rows {
        writeln!(out, "  {}", recommendation(r)).unwrap();
    }
    out
}
