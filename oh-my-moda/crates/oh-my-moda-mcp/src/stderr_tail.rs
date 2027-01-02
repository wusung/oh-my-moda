use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::ChildStderr;
use tokio::sync::watch;

const MAX_LINES: usize = 20;

/// How long to wait for the rest of an exited server's stderr. A process it
/// left behind may keep the pipe open.
const DRAIN: Duration = Duration::from_millis(500);

/// stderr 單行只保留的位元組上限：超過的位元丟棄，但繼續讀到換行，
/// 不停止排水（D-403 條文 2）。
const MAX_LINE_BYTES: usize = 4 * 1024;

/// Drains a server's stderr so it never reaches ommd's own output, keeping
/// only the last few lines for error messages.
#[derive(Clone, Default)]
pub(crate) struct StderrTail {
    lines: Arc<Mutex<VecDeque<String>>>,
    /// Closes when the reading task has reached the end of the stream.
    open: Option<watch::Receiver<()>>,
}

impl StderrTail {
    pub(crate) fn capture(stderr: ChildStderr) -> Self {
        let (reading, open) = watch::channel(());
        let tail = Self { open: Some(open), ..Self::default() };
        let sink = tail.lines.clone();
        tokio::spawn(async move {
            let _reading = reading;
            // 逐位元組讀取：每行最多保留 MAX_LINE_BYTES 位元，超過的丟棄直到
            // 換行，且不停止排水（伺服器可正常結束）。
            let mut stream = stderr;
            let mut buf = [0u8; 1024];
            let mut line = Vec::with_capacity(256);
            let mut over = false;
            loop {
                let n = match stream.read(&mut buf).await {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(_) => break,
                };
                for &b in &buf[..n] {
                    if b == b'\n' {
                        // line 已在累積時截斷到 MAX_LINE_BYTES，這裡保留前 4 KiB，
                        // 其餘位元已丟棄；遇到換行就存入尾巴並重新開始下一行。
                        if !line.is_empty() {
                            Self::push_line(&sink, &line);
                        }
                        line.clear();
                        over = false;
                    } else if !over {
                        if line.len() < MAX_LINE_BYTES {
                            line.push(b);
                        } else {
                            over = true;
                        }
                    }
                }
            }
            // 最後一行若未以換行結尾，仍保留其前 MAX_LINE_BYTES 位元。
            if !line.is_empty() {
                Self::push_line(&sink, &line);
            }
        });
        tail
    }

    fn push_line(sink: &Arc<Mutex<VecDeque<String>>>, line: &[u8]) {
        let mut buf = sink.lock().unwrap_or_else(|e| e.into_inner());
        if buf.len() == MAX_LINES {
            buf.pop_front();
        }
        buf.push_back(String::from_utf8_lossy(line).into_owned());
    }

    /// Wait (at most [`DRAIN`]) until everything the server wrote is read. Call
    /// it only after the server exited (D-326).
    pub(crate) async fn drained(&self) {
        if let Some(mut open) = self.open.clone() {
            // The task never sends: this returns once it dropped the sender.
            let _ = tokio::time::timeout(DRAIN, open.changed()).await;
        }
    }

    /// `"; stderr: <last lines>"`, or empty when the server wrote nothing.
    pub(crate) fn suffix(&self) -> String {
        let buf = self.lines.lock().unwrap_or_else(|e| e.into_inner());
        if buf.is_empty() {
            return String::new();
        }
        let joined: Vec<&str> = buf.iter().map(String::as_str).collect();
        format!("; stderr: {}", joined.join(" | "))
    }
}
