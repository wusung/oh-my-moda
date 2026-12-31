use crate::*;
use crate::commands::background::{trust, BackgroundSessionRecord, BackgroundSessionStore};
use oh_my_moda_agent::terminal_text::TerminalFilter;
use std::io::{IsTerminal, Read, Write};
use std::path::Path;
use std::time::Duration;

/// `ommd attach <id|name>` — open a background session in this terminal
/// (REQ-104 FR-104-02 / AC-104-02): show its output so far, then connect to the
/// background process's IPC socket (REQ-036 FR-036-14, FR-036-20) to resume the
/// conversation interactively. Does not spawn a separate `--resume` process.
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    let session = store.find_or_err(&id).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    // 信任判定早於顯示輸出（FR-293-16）；只更新紀錄，執行中的背景行程不受影響。
    let trust_folder = std::env::current_dir().and_then(|d| d.canonicalize()).unwrap_or_default();
    let session_folder = trust::session_folder(&session);
    let (level, confirmed) = trust::resolve(&session, &trust_folder).unwrap_or_else(|refused| refused.exit());
    if confirmed && let Err(e) = trust::save(store, &session.id, level, &trust_folder) {
        eprintln!("Warning: could not update the background session record: {e}");
    }
    if let Some(path) = session.log_path.as_deref() {
        follow_log(path, || session.is_alive(), &session.short_id);
    }
    // 連到背景行程的 IPC 端點（同一個行程，不另開 --resume 行程，FR-036-14）。
    // 僅在行程仍在運行時才嘗試 IPC；已結束則退化到 --resume（REQ-104）。
    let latest = store.find(&session.id).unwrap_or(session);
    let is_running = latest.status == "running" && latest.is_alive();
    let Some(ipc_path) = latest.ipc_path.as_deref().filter(|_| is_running) else {
        // 工作階段已結束（或從未有 IPC 端點）：依 REQ-104 既有做法以同一個對話重新啟動（FR-036-14）。
        let Some(conversation_id) = latest.conversation_id.as_deref() else {
            eprintln!(
                "Error: background session \"{id}\" has no IPC endpoint and no conversation to resume (started without --bg?)."
            );
            std::process::exit(1);
        };
        resume_conversation(&id, conversation_id, &latest);
    };

    // IPC 連線需要終端機（FR-036-14：沒有終端機而行程仍在時，結束碼 1）。
    if !std::io::stdin().is_terminal() {
        eprintln!("Error: attach needs a terminal. To see the output, use: ommd logs {id}");
        std::process::exit(1);
    }
    let client = crate::commands::background::ipc::IpcClient::new(Path::new(ipc_path));
    let rt = tokio::runtime::Runtime::new().expect("failed to build tokio runtime");
    let code = rt.block_on(client.run()).expect("attach IPC client");
    std::process::exit(code);
}

/// 工作階段已結束，依 REQ-104 以同一個對話重新啟動：執行 `ommd --resume <conversation_id>`，
/// 繼承終端機 stdio，讓使用者在本終端機續接對話。不返回（執行子進程後退出）。
fn resume_conversation(id: &str, conversation_id: &str, session: &BackgroundSessionRecord) -> ! {
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("ommd"));
    let mut cmd = oh_my_moda_config::env::subprocess::ommd_self_command(exe);
    cmd.arg("--resume")
        .arg(conversation_id)
        .env("OMMD_TRUST_WORKSPACE", "1") // 子行程需自行信任資料夾（take_env_request 已移除繼承來的值）
        .current_dir(trust::session_folder(session))
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit());
    match cmd.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("Error: cannot resume session {id}: {e}");
            std::process::exit(1);
        }
    }
}

/// Print the log so far, then keep printing appended output while `alive()`.
fn follow_log(path: &str, alive: impl Fn() -> bool, short_id: &str) {
    let Ok(mut file) = std::fs::File::open(path) else { return };
    let mut stdout = std::io::stdout();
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
