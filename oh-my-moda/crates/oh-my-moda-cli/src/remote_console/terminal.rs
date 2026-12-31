//! 控制台與終端機之間的輸入與輸出。

use super::{Console, ANSWER_WITHIN};
use std::io::{ErrorKind, IsTerminal, Write};
use std::sync::Arc;
use std::time::Duration;

/// 不在前景時多久再試一次讀取。
const RETRY: Duration = Duration::from_millis(500);

/// 標準輸入與輸出都是終端機時啟動控制台；否則沒有人能核准，回傳 `None`（FR-047-08）。
pub fn start() -> Option<Arc<Console>> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return None;
    }
    let console = Console::new(Box::new(print), ANSWER_WITHIN);
    let reader = Arc::clone(&console);
    let started = std::thread::Builder::new().name("remote-console".to_string()).spawn(move || read_lines(&reader));
    if let Err(e) = started {
        eprintln!("Remote sessions can't use tools: failed to read from this terminal: {e}");
        return None;
    }
    println!("Remote sessions can't use tools until you allow it here. Type \"help\" to see the commands.");
    Some(console)
}

fn print(text: &str) {
    oh_my_moda_config::terminal_output::print(|| {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{text}");
        let _ = out.flush();
    });
}

fn read_lines(console: &Console) {
    ignore_background_stop();
    let stdin = std::io::stdin();
    let mut line = Vec::new();
    loop {
        line.clear();
        match std::io::BufRead::read_until(&mut stdin.lock(), b'\n', &mut line) {
            Ok(0) => return console.close(),
            // 沒有換行表示輸入在一行中途結束，不當成回答。
            Ok(_) if line.last() == Some(&b'\n') => console.input(&String::from_utf8_lossy(&line)),
            Ok(_) => {}
            Err(e) if in_background(&e) => std::thread::sleep(RETRY),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return console.close(),
        }
    }
}

/// `ommd --remote-control &`：背景工作讀取終端機會收到 SIGTTIN 而整個停住，伺服器就不再回覆。
/// 這個執行緒擋下該訊號，讀取改為失敗（EIO），等回到前景再讀。
#[cfg(unix)]
fn ignore_background_stop() {
    // SAFETY: 只改變目前執行緒的訊號遮罩；`set` 由 sigemptyset 初始化。
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTTIN);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

#[cfg(not(unix))]
fn ignore_background_stop() {}

#[cfg(unix)]
fn in_background(error: &std::io::Error) -> bool {
    error.raw_os_error() == Some(libc::EIO)
}

#[cfg(not(unix))]
fn in_background(_: &std::io::Error) -> bool {
    false
}
