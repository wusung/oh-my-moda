use crate::commands;
use crate::{load_settings, Args};
use oh_my_moda_agent::cli_session_store::{SessionRecord, SessionStore};
use oh_my_moda_agent::history::format_unix_utc;
use std::fmt::Write;

/// FR-219-02：先列背景工作階段（與 `ommd agents` 相同），再列已儲存的對話。
/// D-008：已儲存的對話含 `--print`、--session-id、--continue、--resume、--name 建立的會話，
/// 每筆顯示 id 與起訖時間，使 id 可供 `--resume <id>` 非互動續接。
pub(super) fn run(args: &Args) {
    // REQ-176：過期資料的清理由載入設定觸發。
    let _ = load_settings(
        args.permission_prompts,
        args.safe_mode,
        args.fallback_model.as_deref(),
        args.autocompact.as_deref(),
        false,
    );
    commands::agents::run();
    print!("{}", render_stored(SessionStore::with_default_dir().list_sessions()));
}

/// 組裝已儲存對話的純文字輸出（便於單元測試，不碰 IO）。
fn render_stored(stored: Vec<SessionRecord>) -> String {
    let mut out = String::new();
    if stored.is_empty() {
        writeln!(out, "No stored sessions.").unwrap();
    } else {
        writeln!(out, "Stored sessions:").unwrap();
        for record in stored {
            let name = record.name.as_deref().unwrap_or("-");
            let _ = writeln!(
                out,
                "- ID: {}, Name: {}, Created: {}, Last used: {}",
                record.id,
                name,
                format_unix_utc(record.created_unix),
                format_unix_utc(record.last_used_unix)
            );
        }
    }
    out
}

#[cfg(test)]
mod tests;
