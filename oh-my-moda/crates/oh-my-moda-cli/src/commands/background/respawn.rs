use crate::*;
use crate::args::launch_paths;
use crate::commands::background::{trust, worktree, BackgroundSessionStore};
use crate::setup::proxy_check;
use crate::workspace_trust::Refused;
use super::store::BackgroundSessionRecord;
use oh_my_moda_config::trust::TrustLevel;
use std::path::Path;
use std::time::Duration;

/// Flags that already pick a conversation; respawn then keeps argv as is.
const SESSION_FLAGS: &[&str] = &["--resume", "-r", "--continue", "-c", "--session-id"];

/// `ommd respawn [id]` — restart a background session's process with the
/// current ommd, continuing the same conversation; no id respawns the newest
/// session (REQ-104 FR-104-06 / AC-104-06).
pub(crate) fn run(id: Option<String>, all: bool, store: &BackgroundSessionStore) {
    if all {
        return run_all(store);
    }
    let session = match id.as_deref() {
        Some(id) => store.find_or_err(id),
        None => store.list().into_iter().next().ok_or_else(|| "No background sessions to respawn".to_string()),
    };
    match session.map_err(Failure::Error).and_then(|s| respawn_one(store, &s)) {
        Ok(()) => {}
        Err(Failure::Refused(refused)) => refused.exit(),
        Err(Failure::Error(e)) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

/// `--all`：只重啟執行中的工作階段（FR-062-06）。未取得信任或失敗者略過，其餘照常處理（FR-293-17）。
fn run_all(store: &BackgroundSessionStore) {
    let running: Vec<_> = store.list().into_iter().filter(|s| s.live_status() == "running").collect();
    if running.is_empty() {
        println!("No running background sessions to respawn");
        return;
    }
    let mut failed = false;
    for session in &running {
        let Err(failure) = respawn_one(store, session) else { continue };
        failed = true;
        match failure {
            Failure::Refused(refused) => {
                if matches!(refused, Refused::NoTerminal(_)) {
                    refused.print();
                }
                eprintln!("Skipped session {}: its folder is not trusted; it keeps running", session.short_id);
            }
            Failure::Error(e) => eprintln!("{e}"),
        }
    }
    if failed {
        std::process::exit(1);
    }
}

enum Failure {
    Refused(Refused),
    Error(String),
}

/// Check the session's folder, then restart its process and report the new pid.
/// 信任判定早於終止舊行程：未取得信任時舊行程繼續執行（FR-293-17）。
/// worktree、命令指定的檔案或代理網址已不能使用時，同樣在這之前報錯（D-248、D-268、D-145）。
fn respawn_one(store: &BackgroundSessionStore, session: &BackgroundSessionRecord) -> Result<(), Failure> {
    if session.argv.is_empty() {
        return Err(Failure::Error(format!(
            "Error: background session \"{}\" has no recorded command to respawn",
            session.short_id
        )));
    }
    // FR-036-08：舊紀錄的 argv 含 -p/--print 時，respawn 報錯、結束碼 1、
    // 不停舊行程、不改紀錄。檢查須在 terminate（停止舊行程）之前。
    if has_print_flag(&session.argv) {
        return Err(Failure::Error(format!(
            "Error: background session \"{}\" was started with -p/--print and cannot be respawned; start a new background session instead",
            session.short_id
        )));
    }
    let unusable = |e| Failure::Error(format!("Error: {e}"));
    worktree::check_folder(session).map_err(unusable)?;
    let folder = trust::session_folder(session);
    let args = trust::recorded_args(&session.argv);
    let level = if args.as_ref().is_some_and(|a| a.print && !a.run) {
        trust::resolve_print(session, &folder)
    } else {
        trust::resolve(session, &folder).map_err(Failure::Refused)?.0
    };
    worktree::verify(session).map_err(unusable)?;
    if let Some(args) = &args {
        let base = worktree::recorded_launch_dir(session).unwrap_or_else(|| folder.clone());
        launch_paths::check_recorded(args, &base).map_err(unusable)?;
        proxy_check::check_recorded(args, &base).map_err(unusable)?;
    }
    trust::save(store, &session.id, level, &folder).map_err(Failure::Error)?;
    if level != TrustLevel::Exact {
        trust::print_ignored(&folder, args.as_ref());
    }
    let pid = restart(store, session, &folder).map_err(Failure::Error)?;
    println!("Respawned session {} (pid {pid}) with ommd {}", session.short_id, ommd_version());
    Ok(())
}

/// Stop the session's old process, relaunch its recorded command in the
/// background (reusing the record), and return the new supervisor pid.
fn restart(store: &BackgroundSessionStore, session: &BackgroundSessionRecord, folder: &Path) -> Result<i32, String> {
    super::process::terminate(session);
    let mut argv = session.argv.clone();
    trust::forget(&mut argv); // 舊版把旗標記在命令裡；信任以紀錄為準
    let picks_session = argv.iter().any(|a| SESSION_FLAGS.contains(&a.as_str()));
    if let (Some(conv), false) = (session.conversation_id.as_ref(), picks_session) {
        argv.splice(0..0, ["--resume".to_string(), conv.clone()]);
    }
    let exe = std::env::current_exe().map_err(|e| format!("Error: cannot locate ommd: {e}"))?;
    let mut cmd = oh_my_moda_config::env::subprocess::ommd_self_command(exe);
    trust::link_child(&mut cmd, trust::RESPAWN_ENV, &session.id, store);
    cmd.args(&argv)
        .current_dir(folder)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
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

/// argv 含 `-p`/`--print`（包括 `--print=<value>`）時回 true。
fn has_print_flag(argv: &[String]) -> bool {
    argv.iter().any(|a| a == "-p" || a == "--print" || a.starts_with("--print="))
}
