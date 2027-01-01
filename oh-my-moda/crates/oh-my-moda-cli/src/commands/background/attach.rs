use crate::*;
use crate::commands::background::{trust, BackgroundSessionStore};
use oh_my_moda_agent::terminal_text::TerminalFilter;
use std::io::{IsTerminal, Read, Write};
use std::time::Duration;

/// `ommd attach <id|name>` — open a background session in this terminal
/// (REQ-104 FR-104-02 / AC-104-02): show its output so far, follow it while the
/// background process is still working, then resume the conversation
/// interactively (`ommd --resume <conversation>`).
pub(crate) fn run(id: String) {
    let store = BackgroundSessionStore::with_default_dir();
    let session = store.find_or_err(&id).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    // 信任判定早於顯示輸出（FR-293-16）；只更新紀錄，執行中的背景行程不受影響。
    // attach 對「即將使用的資料夾」重新判定，即目前資料夾：紀錄的 cwd 若與目前資料夾不同
    //（原資料夾已改名），必須對目前資料夾詢問，不能優先以紀錄路徑（否則原資料夾改回
    // 原名後，attach 就不再詢問目前資料夾，違反 FR-293-16 / AC-293-23）。
    // resume 的工作目錄仍使用紀錄的 cwd（session_folder），讓 session 在原 worktree 內繼續。
    let trust_folder = std::env::current_dir().and_then(|d| d.canonicalize()).unwrap_or_default();
    let session_folder = trust::session_folder(&session);
    let (level, confirmed) = trust::resolve(&session, &trust_folder).unwrap_or_else(|refused| refused.exit());
    if confirmed && let Err(e) = trust::save(&store, &session.id, level, &trust_folder) {
        eprintln!("Warning: could not update the background session record: {e}");
    }
    // The worker records its conversation early; re-read after following.
    let latest = store.find(&session.id).unwrap_or_else(|| session.clone());
    let Some(conversation) = latest.conversation_id.clone() else {
        eprintln!(
            "Error: background session \"{id}\" has no conversation to resume (started without session persistence?)"
        );
        std::process::exit(1);
    };
    let exe = std::env::current_exe().unwrap_or_else(|_| "ommd".into());
    let mut cmd = oh_my_moda_config::env::subprocess::ommd_self_command(exe);
    trust::link_child(&mut cmd, trust::ATTACH_ENV, &latest.id, &store);
    cmd.arg("--resume").arg(&conversation).current_dir(&session_folder);
    if trust::recorded_args(&latest.argv).is_some_and(|args| args.safe_mode) {
        cmd.arg(trust::SAFE_MODE_FLAG); // REQ-051 FR-051-09
    }
    if oh_my_moda_config::trust::run_requested() {
        cmd.arg(trust::FLAG);
    }
    // follow_log 在背景線程運行，避免阻塞主線程啟動 --resume 子行程（D-397）。
    let log_path = session.log_path.clone();
    let short_id = session.short_id.clone();
    // The worker records its conversation early; re-read after following.
    let latest = store.find(&session.id).unwrap_or_else(|| session.clone());
    let Some(conversation) = latest.conversation_id.clone() else {
        eprintln!(
            "Error: background session \"{id}\" has no conversation to resume (started without session persistence?)"
        );
        std::process::exit(1);
    };
    if let Some(path) = log_path {
        let session_for_log = latest.clone();
        let _follow = std::thread::spawn(move || {
            follow_log(&path, || session_for_log.is_alive(), &short_id);
        });
    }
    match cmd.status() {
        Ok(status) => {
            std::process::exit(status.code().unwrap_or(1));
        }
        Err(e) => {
            eprintln!("Error: cannot resume background session \"{id}\": {e}");
            std::process::exit(1);
        }
    }
}

/// Print the log so far, then keep printing appended output while `alive()`.
/// 至多等待 10 秒，避免附會行程因背景行程長期存活而卡死（D-397）。
fn follow_log(path: &str, alive: impl Fn() -> bool, short_id: &str) {
    let Ok(mut file) = std::fs::File::open(path) else { return };
    let mut stdout = std::io::stdout();
    // log 存的是原文；顯示到終端時過濾，序列可能切在兩次讀取之間（D-181）。
    let mut filter = stdout.is_terminal().then(TerminalFilter::default);
    let mut announced = false;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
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
        if std::time::Instant::now() >= deadline {
            return;
        }
        if !announced {
            eprintln!("[session {short_id} is still running; following its output (Ctrl-C detaches)]");
            announced = true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}
