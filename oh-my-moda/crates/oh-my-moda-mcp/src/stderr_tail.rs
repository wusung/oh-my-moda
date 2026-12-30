use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStderr;
use tokio::sync::watch;

const MAX_LINES: usize = 20;

/// How long to wait for the rest of an exited server's stderr. A process it
/// left behind may keep the pipe open.
const DRAIN: Duration = Duration::from_millis(500);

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
