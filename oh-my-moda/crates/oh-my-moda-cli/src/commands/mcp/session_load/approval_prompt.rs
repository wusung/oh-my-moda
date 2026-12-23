//! 專案 `.mcp.json` 伺服器的核准畫面（REQ-299 FR-299-10）。
//!
//! 核准後伺服器就會執行並取得它引用的金鑰，所以核准前要看得到設定的原文（含預設值）與引用的
//! 變數。只顯示原文，不展開。每個欄位縮排四格、續行八格，內容無法冒充另一個欄位、伺服器或選項。

use super::{parse_answer, Answer};
use crate::commands::mcp::config::McpServerConfig;
use oh_my_moda_agent::prompt_text::prompt_field;
use oh_my_moda_config::mcp_expand::VarUse;
use oh_my_moda_config::mcp_transport::McpTransport;
use std::io::Write;

/// 有兩個以上待核准的伺服器時，先顯示全部：`[a]` 會一次核准所有伺服器。
pub(super) fn show_all<'a>(pending: impl Iterator<Item = (&'a String, &'a McpServerConfig)>) {
    let pages: Vec<String> = pending.map(|(name, cfg)| describe(name, cfg)).collect();
    if pages.len() > 1 {
        eprintln!("待核准的 .mcp.json 伺服器共 {} 個，選 [a] 會一次核准全部：", pages.len());
        eprintln!("{}\n\n以下逐一詢問。", pages.join("\n"));
    }
}

/// 以 stderr 詢問、stdin 讀一行；EOF 或讀取失敗回 None。詢問顯示前輸入的內容不會成為答案（D-149）。
pub(super) fn ask(name: &str, cfg: &McpServerConfig) -> Option<Answer> {
    let show = || {
        let mut err = std::io::stderr();
        writeln!(err, "{}", describe(name, cfg))?;
        writeln!(err, "  [y] 使用此伺服器  [a] 使用本專案所有 .mcp.json 伺服器  [N] 不使用")?;
        write!(err, "選擇 [y/a/N]: ")?;
        err.flush()
    };
    let mut line = String::new();
    match oh_my_moda_ui::stdin_gate::ask_line(show, &mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(parse_answer(&line)),
    }
}

/// 一個伺服器的全部內容，一個欄位一列。類型以外的欄位標明不會使用（D-207）；標示寫在欄位名稱，
/// 設定的內容無法冒充。
fn describe(name: &str, cfg: &McpServerConfig) -> String {
    let transport = cfg.raw().transport();
    let unused = |used: bool| if used { "" } else { "（不會使用）" };
    let (stdio, remote) = (unused(transport == McpTransport::Stdio), unused(transport.is_remote()));
    let title = match &transport {
        McpTransport::Unsupported(_) => format!("'{name}'（不支援的類型 '{transport}'，不會啟動也不會連線）"),
        _ => format!("'{name}'（{transport}）"),
    };
    let mut rows = vec![prompt_field("此專案的 .mcp.json 有新的 MCP 伺服器：", &title)];
    let mut field = |label: &str, text: &str| rows.push(prompt_field(&format!("    {label}："), text));
    if let Some(command) = &cfg.command {
        field(&format!("command{stdio}"), command);
    }
    for (i, arg) in cfg.args.iter().enumerate() {
        field(&format!("args[{i}]{stdio}"), arg);
    }
    for (key, value) in &cfg.env {
        field(&format!("env{stdio}"), &format!("{key}={value}"));
    }
    if let Some(url) = &cfg.url {
        field(&format!("url{remote}"), url);
    }
    for (key, value) in &cfg.headers {
        field(&format!("headers{remote}"), &format!("{key}: {value}"));
    }
    let uses: Vec<String> = cfg.raw().references().iter().map(|var| variable(var, &transport)).collect();
    if !uses.is_empty() {
        field("引用的環境變數", &uses.join("、"));
    }
    rows.join("\n")
}

fn variable(var: &VarUse, transport: &McpTransport) -> String {
    let in_stdio = var.in_stdio && *transport == McpTransport::Stdio;
    let in_remote = var.in_remote && transport.is_remote();
    let note = match (var.credential, in_remote, in_stdio) {
        (_, false, false) => "（不會使用）",
        (false, ..) => "",
        (true, _, true) => "（金鑰）",
        (true, true, false) => "（金鑰，不會送出）",
    };
    format!("{}{note}", var.name)
}
