//! `--bg` / `--background` (REQ-036, REQ-062 FR-062-07, REQ-104): register a
//! background session, daemonize, and supervise a worker `ommd` process whose
//! output is recorded in the session log (`ommd logs`). The caller's stdout is
//! only used for the CC-format startup line; the background process does not
//! hold the caller's stdin/stdout/stderr (FR-036-05).

use crate::*;
use super::store::{BackgroundSessionRecord, BackgroundSessionStore};
use super::trust::{link, LinkKind};

/// Entry point from `main` when `--background` is given. Returns only in the
/// worker child (which runs the actual session in its supervisor's foreground).
pub(crate) fn start(args: &Args) {
    if link(LinkKind::Worker).is_some() {
        return;
    }
    #[cfg(not(unix))]
    {
        let _ = args;
        eprintln!("Error: background sessions (--background) are currently supported only on Linux/macOS");
        std::process::exit(1);
    }
    crate::setup::sandbox_notice::print_before_background(); // REQ-073
    #[cfg(unix)]
    unix::start(args);
}

/// Record for this launch: the respawned one or a new one.
fn prepare_record(store: &BackgroundSessionStore, args: &Args) -> Result<BackgroundSessionRecord, String> {
    let restricted = oh_my_moda_config::restricted::active();
    if let Some(mut record) = super::worktree::own_record() {
        super::trust::keep_restricted(&mut record.argv, restricted);
        return Ok(record);
    }
    let cwd = std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned());
    let mut argv: Vec<String> = std::env::args().skip(1).collect();
    super::trust::forget(&mut argv); // 信任記在紀錄的 trust 欄位（D-114）
    super::trust::keep_safe_mode(&mut argv, args.safe_mode);
    super::trust::keep_restricted(&mut argv, restricted);
    let mut record = store.create_record(args.name.clone(), cwd, args.agent.as_deref().unwrap_or("default"), argv)?;
    record.trust = super::trust::for_new_record();
    record.worktree = oh_my_moda_agent::tool::worktree_access::state::current(); // 此時只可能來自 `--worktree`
    store.save(&record)?; // worker 啟動時讀這份紀錄
    Ok(record)
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::os::unix::fs::OpenOptionsExt;
    use std::process::Stdio;
    use std::sync::{Arc, Mutex};

    pub(super) fn start(args: &Args) {
        let store = BackgroundSessionStore::with_default_dir();
        let record = prepare_record(&store, args).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
        // REQ-036 FR-036-04：CC 格式的啟動輸出，印到呼叫端 stdout（不進記錄檔）。
        print!("backgrounded · {}", record.short_id);
        if let Some(name) = &args.name {
            print!(" · {name}");
        }
        if args.prompt.join(" ").trim().is_empty() && args.command.is_none() {
            print!(" (idle — send a prompt to start)");
        }
        println!();
        println!("  ommd agents             list sessions");
        println!("  ommd attach {}    open in this terminal", record.short_id);
        println!("  ommd logs {}      show recent output", record.short_id);
        println!("  ommd stop {}      stop this session", record.short_id);
        let _ = std::io::stdout().flush();
        let log_path = record.log_path.clone().unwrap_or_default();
        let log = open_log(&log_path);
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let mut daemon = daemonize::Daemonize::new().working_directory(&cwd).umask(0o027);
        if let Some(file) = log.as_ref().and_then(|f| f.try_clone().ok()) {
            daemon = daemon.stderr(daemonize::Stdio::from(file));
        }
        // stdout/stderr 不繼承自呼叫端（FR-036-05）：背景行程的輸出只寫入記錄檔。
        // stdout 預設送 /dev/null，stderr 已上方接到記錄檔；stdin 內建為 /dev/null。
        if let Err(e) = daemon.start() {
            eprintln!("Failed to daemonize: {}", e);
            std::process::exit(1);
        }
        // The surviving process has a new pid, and the parents removed their entry on exit (D-187).
        #[cfg(target_os = "linux")]
        oh_my_moda_cli::active_registry::enroll();
        supervise(&store, record, log);
    }

    fn open_log(path: &str) -> Option<File> {
        let opened = OpenOptions::new().create(true).append(true).mode(0o600).open(path);
        opened.map_err(|e| eprintln!("Warning: cannot open {path}: {e}")).ok()
    }

    /// Runs in the daemonized grandchild: spawn the worker, record pid/pgid,
    /// tee its output into the session log, then record the exit status.
    fn supervise(store: &BackgroundSessionStore, mut record: BackgroundSessionRecord, log: Option<File>) -> ! {
        let pid = std::process::id() as i32;
        record.pid = Some(pid);
        record.pid_start = super::super::identity::start_ticks(pid);
        // SAFETY: getpgrp has no preconditions.
        record.pgid = Some(unsafe { libc::getpgrp() });
        record.status = "running".to_string();
        record.exit_code = None;
        let _ = store.save(&record);
        let log = Arc::new(Mutex::new(log));
        let exe = std::env::current_exe().unwrap_or_else(|_| "ommd".into());
        let mut cmd = oh_my_moda_config::env::subprocess::ommd_self_command(exe);
        super::super::trust::link_child(&mut cmd, super::super::trust::WORKER_ENV, &record.id, store);
        let mut argv: Vec<String> = std::env::args().skip(1).collect();
        super::super::trust::keep_restricted(&mut argv, oh_my_moda_config::restricted::active());
        let spawned = cmd
            .args(argv)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let code = match spawned {
            Ok(mut child) => {
                let out = pump(child.stdout.take(), Arc::clone(&log));
                let err = pump(child.stderr.take(), Arc::clone(&log));
                let status = child.wait();
                let _ = out.join();
                let _ = err.join();
                status.ok().and_then(|s| s.code()).unwrap_or(1)
            }
            Err(e) => {
                eprintln!("Error: cannot start background worker: {e}");
                1
            }
        };
        // Re-read: `stop` may have changed the record meanwhile.
        let mut latest = store.find(&record.id).unwrap_or(record);
        if latest.status == "running" {
            latest.status = "exited".to_string();
        }
        latest.exit_code = Some(code);
        let _ = store.save(&latest);
        std::process::exit(code);
    }

    /// Copy a worker pipe into the session log. The daemon's stdout is /dev/null
    /// (FR-036-05), so output only reaches the log; `ommd logs` / `ommd attach`
    /// read it from there.
    fn pump<R: Read + Send + 'static>(
        src: Option<R>,
        log: Arc<Mutex<Option<File>>>,
    ) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            let Some(mut src) = src else { return };
            let mut buf = [0u8; 8192];
            while let Ok(n) = src.read(&mut buf) {
                if n == 0 {
                    break;
                }
                if let Ok(mut guard) = log.lock() {
                    if let Some(file) = guard.as_mut() {
                        let _ = file.write_all(&buf[..n]);
                    }
                }
            }
        })
    }
}
