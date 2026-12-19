use crate::*;
use oh_my_moda_agent::cli_session_store::{SessionRecord, SessionStore};
use oh_my_moda_agent::history::format_unix_utc;
use oh_my_moda_agent::session::{BackgroundSession, SessionManager};
use std::fmt::Write;

/// D-008: `session list` 僅列記憶體中的 background sessions，導致
/// `--print`/非互動 session 的 id 無從取得，`--resume <id>` 無法續接。
/// 本命令同時列舉檔案型 SessionStore 的存檔 session（含 `--print`、
/// --session-id、--continue、--resume、--name 建立的會話），每筆皆
/// 顯示 id 與起訖時間，使 id 可供 `--resume <id>` 非互動續接。
pub(crate) fn run(session_manager: &SessionManager) {
    let background = session_manager.list_sessions();
    let stored = SessionStore::with_default_dir().list_sessions();
    print!("{}", render_list(background, stored));
}

/// 組裝 `session list` 的純文字輸出（便於單元測試，不碰 IO）。
pub(crate) fn render_list(background: Vec<BackgroundSession>, stored: Vec<SessionRecord>) -> String {
    let mut out = String::new();
    if background.is_empty() {
        writeln!(out, "No background sessions.").unwrap();
    } else {
        writeln!(out, "Background sessions:").unwrap();
        for session in background {
            let _ = writeln!(
                out,
                "- ID: {}, Name: {:?}, Status: {}, Agent Type: {}",
                session.id,
                session.name,
                session.status,
                session.agent_type
            );
        }
    }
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
