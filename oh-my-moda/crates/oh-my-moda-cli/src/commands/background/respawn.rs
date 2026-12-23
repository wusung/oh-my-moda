use crate::*;
use crate::commands::background::BackgroundSessionStore;
use super::store::BackgroundSessionRecord;
use std::time::Duration;

/// Flags that already pick a conversation; respawn then keeps argv as is.
const SESSION_FLAGS: &[&str] = &["--resume", "-r", "--continue", "-c", "--session-id"];

/// `ommd respawn [id]` — restart a background session's process with the
/// current ommd, continuing the same conversation; no id respawns the newest
/// session, `--all` respawns every session (REQ-104 FR-104-06 / AC-104-06).
pub(crate) fn run(id: Option<String>, all: bool, store: &BackgroundSessionStore) {
    let targets = if all {
        store.list()
    } else {
        let found = match id.as_deref() {
            Some(id) => store.find_or_err(id).map(|s| vec![s]),
            None => Ok(store.list().into_iter().take(1).collect()),
        };
        found.unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        })
    };
    if targets.is_empty() {
        eprintln!("No background sessions to respawn");
        std::process::exit(1);
    }
    for session in &targets {
        match respawn_one(store, session) {
            Ok(pid) => println!(
                "Respawned session {} (pid {pid}) with ommd {}",
                session.short_id,
                ommd_version()
            ),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
}

/// Stop the session's old process, relaunch its recorded command in the
/// background (reusing the record), and return the new supervisor pid.
fn respawn_one(store: &BackgroundSessionStore, session: &BackgroundSessionRecord) -> Result<i32, String> {
    if session.argv.is_empty() {
        return Err(format!(
            "Error: background session \"{}\" has no recorded command to respawn",
            session.short_id
        ));
    }
    super::process::terminate(session);
    let mut argv = session.argv.clone();
    let picks_session = argv.iter().any(|a| SESSION_FLAGS.contains(&a.as_str()));
    if let (Some(conv), false) = (session.conversation_id.as_ref(), picks_session) {
        argv.splice(0..0, ["--resume".to_string(), conv.clone()]);
    }
    let session_dir = session.cwd.as_deref().filter(|d| std::path::Path::new(d).is_dir());
    if session_dir.is_none() {
        super::trust::forget(&mut argv); // 單次信任只涵蓋原本的資料夾
    }
    let exe = std::env::current_exe().map_err(|e| format!("Error: cannot locate ommd: {e}"))?;
    let mut cmd = std::process::Command::new(exe);
    cmd.args(&argv)
        .env(super::daemon::RESPAWN_ENV, &session.id)
        .env_remove(super::daemon::WORKER_ENV)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if let Some(dir) = session_dir {
        cmd.current_dir(dir);
    }
    let status = cmd.status().map_err(|e| format!("Error: cannot respawn session: {e}"))?;
    if !status.success() {
        return Err(format!("Error: respawning session \"{}\" failed ({status})", session.short_id));
    }
    let old_pid = session.pid;
    let mut new_pid = None;
    super::process::wait_until(Duration::from_secs(5), || {
        new_pid = store.find(&session.id).and_then(|r| r.pid).filter(|p| Some(*p) != old_pid);
        new_pid.is_some()
    });
    new_pid.ok_or_else(|| format!("Error: respawned session \"{}\" did not start", session.short_id))
}
