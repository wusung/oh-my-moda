use crate::commands::background::BackgroundSessionStore;
use crate::commands::background::store::BackgroundSessionRecord;
use oh_my_moda_cli::turn_interrupt::{default_stop_dir, request_stop};
use std::collections::BTreeSet;

/// `ommd stop <id>` — terminate the session's processes; the conversation is
/// kept so `attach` can open it again (REQ-104 FR-104-04 / AC-104-04).
///
/// 執行中的背景工作只終止行程，不送中斷要求，因此不執行 `Interrupt` hook（REQ-109 FR-109-10）。
/// 其他正在執行的 turn（互動模式、`-p`）則送出中斷要求，由該 turn 自行中止（AC-109-02）。
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    let found = store.find(&id).or_else(|| running_conversation(store, &id));
    if !found.as_ref().is_some_and(BackgroundSessionRecord::is_alive) {
        let interrupted = interrupt_turns(&id, found.as_ref());
        if !interrupted.is_empty() {
            println!("Interrupt requested for session {}", interrupted.join(", "));
            return;
        }
    }
    let mut session = match found.map_or_else(|| store.find_or_err(&id), Ok) {
        Ok(session) => session,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let was_running = super::process::terminate(&session);
    // Re-read: the supervisor may have recorded its exit while we waited.
    session = store.find(&session.id).unwrap_or(session);
    session.status = "stopped".to_string();
    if let Err(e) = store.save(&session) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    if was_running {
        println!("Stopped session {}", session.short_id);
    } else {
        println!("Stopped session {} (process was not running)", session.short_id);
    }
}

/// 以對話的 session id（完整，或至少 8 個字元的前綴）找執行中的背景工作。
fn running_conversation(store: &BackgroundSessionStore, id: &str) -> Option<BackgroundSessionRecord> {
    let matches = |conversation: &str| conversation == id || (id.len() >= 8 && conversation.starts_with(id));
    store.list().into_iter().find(|s| s.conversation_id.as_deref().is_some_and(matches) && s.is_alive())
}

/// 對符合的 turn 送出中斷要求；背景工作已結束時，它的對話可能正以互動模式開啟。
fn interrupt_turns(id: &str, session: Option<&BackgroundSessionRecord>) -> Vec<String> {
    let dir = default_stop_dir();
    let mut ids = BTreeSet::from([id]);
    if let Some(session) = session {
        ids.insert(&session.id);
        ids.extend(session.conversation_id.as_deref());
    }
    let sent: BTreeSet<String> = ids.into_iter().flat_map(|id| request_stop(&dir, id, None)).collect();
    sent.into_iter().collect()
}
