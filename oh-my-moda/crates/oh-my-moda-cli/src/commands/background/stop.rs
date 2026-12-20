use crate::commands::background::BackgroundSessionStore;
use oh_my_moda_cli::turn_interrupt::{default_stop_dir, request_stop};

/// `ommd background stop <id>` — stop a background session (conversation kept;
/// attach again later) (REQ-062 FR-062-04, NFR-062-03).
/// SA-118（REQ-109 AC-109-02）：同 id 有執行中的 turn 時另送中斷要求，該 turn
/// 以 `Interrupt`（source=session）中止；不在背景清單但正在執行的 session 也可停止。
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    let dir = default_stop_dir();
    let mut interrupted = request_stop(&dir, &id, None);
    if let Some(record) = store.find(&id) {
        if record.id != id {
            interrupted.extend(request_stop(&dir, &record.id, None));
        }
    }
    match store.set_status(&id, "stopped") {
        Ok(()) => println!("Stopped session {}", id),
        Err(_) if !interrupted.is_empty() => {
            println!("Interrupt requested for session {}", interrupted.join(", "));
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
