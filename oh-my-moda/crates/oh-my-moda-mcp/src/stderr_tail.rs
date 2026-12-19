use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStderr;

const MAX_LINES: usize = 20;

/// Drains a server's stderr so it never reaches ommd's own output, keeping
/// only the last few lines for error messages.
#[derive(Clone, Default)]
pub(crate) struct StderrTail {
    lines: Arc<Mutex<VecDeque<String>>>,
}

impl StderrTail {
    pub(crate) fn capture(stderr: ChildStderr) -> Self {
        let tail = Self::default();
        let sink = tail.lines.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let mut buf = sink.lock().unwrap_or_else(|e| e.into_inner());
                if buf.len() == MAX_LINES {
                    buf.pop_front();
                }
                buf.push_back(line);
            }
        });
        tail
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
