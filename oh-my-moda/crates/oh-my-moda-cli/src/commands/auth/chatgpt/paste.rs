//! 等待瀏覽器回呼期間，在另一個執行緒讀取貼上的回呼網址。

use oh_my_moda_ui::secret_prompt::{Answer, Ask, SecretPrompt, TIMEOUT};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use tokio::sync::oneshot::{Receiver, Sender, channel};

pub(super) struct Reader {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// 回傳讀取端、第一個貼上的內容、Ctrl+C。不能貼上時兩個接收端都會立刻關閉。
pub(super) fn start(terminal: bool) -> (Reader, Receiver<String>, Receiver<()>) {
    let (typed, typed_rx) = channel();
    let (interrupted, interrupted_rx) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let thread = terminal.then(|| std::thread::spawn(move || read(&flag, typed, interrupted)));
    (Reader { stop, thread }, typed_rx, interrupted_rx)
}

impl Reader {
    /// 停止讀取，等終端還原後才返回。
    pub(super) fn stop(self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread {
            let _ = thread.join();
        }
    }
}

fn read(stop: &AtomicBool, typed: Sender<String>, interrupted: Sender<()>) {
    // 無法關閉回顯時不讀取，網址含授權碼。
    let Ok(mut prompt) = SecretPrompt::open(TIMEOUT) else { return };
    let mut out = std::io::stderr();
    loop {
        let answer = prompt.ask_until(&mut out, "回呼網址：", stop);
        prompt.end_line(&mut out, "");
        match answer {
            Some(Answer::Line(line)) if line.trim().is_empty() => continue,
            Some(Answer::Line(line)) => {
                let _ = typed.send(line);
            }
            Some(Answer::Unreadable) => {
                let _ = typed.send(String::new());
            }
            Some(Answer::Interrupted) => {
                let _ = interrupted.send(());
            }
            Some(Answer::Closed | Answer::TimedOut) | None => {}
        }
        return;
    }
}
