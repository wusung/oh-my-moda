use crate::commands::background::BackgroundSessionStore;
use oh_my_moda_cli::turn_interrupt::{default_stop_dir, request_stop};

/// `ommd stop <id>` — terminate the session's processes; the conversation is
/// kept so `attach` can open it again (REQ-104 FR-104-04 / AC-104-04).
/// SA-118（REQ-109 AC-109-02）：同 id 有執行中的 turn 時另送中斷要求，該 turn
/// 以 `Interrupt`（source=session）中止；不在背景清單但正在執行的 session 也可停止。
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    let dir = default_stop_dir();
    let mut interrupted = request_stop(&dir, &id, None);
    let mut session = match store.find_or_err(&id) {
        Ok(session) => session,
        Err(_) if !interrupted.is_empty() => {
            println!("Interrupt requested for session {}", interrupted.join(", "));
            return;
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    if session.id != id {
        interrupted.extend(request_stop(&dir, &session.id, None));
    }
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
