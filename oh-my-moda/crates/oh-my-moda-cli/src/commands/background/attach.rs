use crate::*;
use crate::commands::background::BackgroundSessionStore;
use oh_my_moda_agent::terminal_text::TerminalFilter;
use std::io::{IsTerminal, Read, Write};
use std::time::Duration;

/// `ommd attach <id|name>` — open a background session in this terminal
/// (REQ-104 FR-104-02 / AC-104-02): show its output so far, follow it while the
/// background process is still working, then resume the conversation
/// interactively (`ommd --resume <conversation>`).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    let session = store.find_or_err(&id).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    if let Some(path) = session.log_path.as_deref() {
        follow_log(path, || session.is_alive(), &session.short_id);
    }
    // The worker records its conversation early; re-read after following.
    let latest = store.find(&session.id).unwrap_or(session);
    let Some(conversation) = latest.conversation_id.clone() else {
        eprintln!(
            "Error: background session \"{id}\" has no conversation to resume (started without session persistence?)"
        );
        std::process::exit(1);
    };
    let exe = std::env::current_exe().unwrap_or_else(|_| "ommd".into());
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--resume").arg(&conversation).env_remove(super::daemon::WORKER_ENV);
    if let Some(dir) = latest.cwd.as_deref().filter(|d| std::path::Path::new(d).is_dir()) {
        cmd.current_dir(dir);
        if super::trust::recorded(&latest.argv) {
            cmd.arg(super::trust::FLAG);
        }
    }
    match cmd.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("Error: cannot resume background session \"{id}\": {e}");
            std::process::exit(1);
        }
    }
}

/// Print the log so far, then keep printing appended output while `alive()`.
fn follow_log(path: &str, alive: impl Fn() -> bool, short_id: &str) {
    let Ok(mut file) = std::fs::File::open(path) else { return };
    let mut stdout = std::io::stdout();
    // log 存的是原文；顯示到終端時過濾，序列可能切在兩次讀取之間（D-181）。
    let mut filter = stdout.is_terminal().then(TerminalFilter::default);
    let mut announced = false;
    loop {
        let running = alive();
        let mut chunk = Vec::new();
        let _ = file.read_to_end(&mut chunk);
        if let Some(filter) = &mut filter {
            chunk = filter.push_bytes(&chunk).into_bytes();
        }
        let _ = stdout.write_all(&chunk);
        let _ = stdout.flush();
        if !running {
            return;
        }
        if !announced {
            eprintln!("[session {short_id} is still running; following its output (Ctrl-C detaches)]");
            announced = true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}
