//! 互動模式的背景審查（REQ-276 FR-276-11；D-088）。
//!
//! `/code-review`／`/review`（含 `ultra`）在獨立 tokio task 執行，斜線命令立即返回；
//! 完成（或失敗）後排入 [`BackgroundReviews`]，由互動迴圈在提示列取出，
//! 以 `<task-notification>` 送入主對話並觸發主模型回應。本模組不輸出到終端。

use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use oh_my_moda_model::Model;

use super::command::{self, Context};
use super::git::ReviewEnv;
use super::session;

/// 一次背景審查的完成通知。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub task_id: String,
    /// 命令名，含 `/`（`/code-review` 或 `/review`）。
    pub command: String,
    /// `Ok`＝findings 輸出；`Err`＝錯誤說明。
    pub result: Result<String, String>,
    pub elapsed: Duration,
    /// 審查模型呼叫的累計 token 數（input＋output；端點未回報時為 0）。
    pub tokens: u64,
    /// D-124：審查開始後對話已切換（`/clear`、`/resume`）；只顯示，不送模型。
    pub detached: bool,
}

impl Notification {
    fn summary(&self) -> String {
        let verb = if self.result.is_ok() { "finished" } else { "failed" };
        format!("Agent \"{}\" {verb}", self.command)
    }

    /// 畫面上的完成提示，例：`Agent "/code-review" finished · 40s`。
    pub fn headline(&self) -> String {
        format!("{} · {}", self.summary(), format_elapsed(self.elapsed))
    }

    /// 審查輸出或錯誤說明。
    pub fn body(&self) -> &str {
        match &self.result {
            Ok(text) | Err(text) => text,
        }
    }

    /// 注入主對話的 user 訊息，結構比照 Claude Code 的 `<task-notification>`。
    pub fn to_prompt(&self) -> String {
        format!(
            "<task-notification>\n<task-id>{id}</task-id>\n<status>{status}</status>\n\
             <summary>{summary}</summary>\n<result>\n{result}\n</result>\n\
             <usage><duration_ms>{ms}</duration_ms><tokens>{tokens}</tokens></usage>\n</task-notification>",
            id = self.task_id,
            status = if self.result.is_ok() { "completed" } else { "failed" },
            summary = self.summary(),
            result = self.body(),
            ms = self.elapsed.as_millis(),
            tokens = self.tokens,
        )
    }
}

fn format_elapsed(elapsed: Duration) -> String {
    match elapsed.as_secs() {
        s if s < 60 => format!("{s}s"),
        s => format!("{}m {}s", s / 60, s % 60),
    }
}

#[derive(Default)]
struct State {
    started: usize,
    running: usize,
    /// 執行中審查的開始時間（無執行中者為 None）；用於底部狀態列顯示已耗時間。
    started_at: Option<Instant>,
    /// 對話切換次數；審查開始與完成時不同，表示已換過對話。
    conversation: usize,
    /// 執行中審查的命令名（`code-review`／`review`，無時為 None）。
    running_command: Option<String>,
    ready: Vec<Notification>,
}

/// 本會話的背景審查佇列；clone 共用同一份狀態。
#[derive(Clone, Default)]
pub struct BackgroundReviews {
    inner: Arc<(Mutex<State>, Condvar)>,
}

impl BackgroundReviews {
    /// 驗證參數後在背景開始審查，立即回傳提示文字。`parts[0]` 為命令名。
    ///
    /// 參數錯誤（未知旗標、`ultra` 不支援的旗標）直接回 `Err`，不進背景。
    pub fn start(&self, parts: &[&str], model: Arc<dyn Model>, env: ReviewEnv) -> anyhow::Result<String> {
        let (name, tokens) = parts.split_first().ok_or_else(|| anyhow::anyhow!("empty command"))?;
        command::validate(tokens)?;
        let command = name.to_string();
        let tokens: Vec<String> = tokens.iter().map(|s| s.to_string()).collect();
        let begun = Instant::now();
        let short = command.trim_start_matches('/').to_string();
        let (task_id, conversation) = {
            let mut state = self.lock();
            let was_idle = state.running == 0;
            state.started += 1;
            state.running += 1;
            if was_idle {
                state.started_at = Some(begun);
                state.running_command = Some(short.clone());
            }
            (format!("{short}-{}", state.started), state.conversation)
        };
        let message = format!("Running in the background as @{}", short);
        let review = tokio::spawn(async move {
            let claude_md = command::load_claude_md(&env);
            let ctx = Context { model, env, state: session::global(), claude_md };
            let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
            command::run(&ctx, &tokens).await
        });
        let queue = self.clone();
        tokio::spawn(async move {
            // 審查 task panic 時也要回報，否則等待者永遠等不到通知。
            let review = review.await;
            let (result, tokens) = match review {
                Ok(outcome) => match outcome.map_err(|e| e.to_string()) {
                    Ok((out, n)) => (Ok(out), n),
                    Err(e) => (Err(e), 0),
                },
                Err(e) => (Err(format!("review task aborted: {e}")), 0),
            };
            let note = Notification { task_id, command, result, elapsed: begun.elapsed(), detached: false, tokens };
            queue.finish(note, conversation);
        });
        Ok(message)
    }

    fn finish(&self, mut notification: Notification, conversation: usize) {
        let mut state = self.lock();
        state.running -= 1;
        if state.running == 0 {
            state.started_at = None;
            state.running_command = None;
        }
        notification.detached = state.conversation != conversation;
        state.ready.push(notification);
        self.inner.1.notify_all();
    }

    /// D-124：對話已切換；先前開始的審查（執行中與未取出的）完成後只顯示、不送模型。
    pub fn detach(&self) {
        let mut state = self.lock();
        state.conversation += 1;
        state.ready.iter_mut().for_each(|n| n.detached = true);
    }

    /// 是否有審查仍在執行。
    pub fn is_running(&self) -> bool {
        self.lock().running > 0
    }

    /// 執行中的審查數量。
    pub fn running_count(&self) -> usize {
        self.lock().running
    }

    /// 執行中審查的已耗時間；無執行中者回 None。
    pub fn running_elapsed(&self) -> Option<Duration> {
        self.lock().started_at.map(|s| s.elapsed())
    }

    /// 執行中審查的命令名（`code-review` 或 `review`）；無時回 None。
    pub fn running_command(&self) -> Option<String> {
        self.lock().running_command.clone()
    }

    /// 是否有尚未取出的完成通知。
    pub fn has_ready(&self) -> bool {
        !self.lock().ready.is_empty()
    }

    /// 取出全部完成通知（依完成順序）。
    pub fn take_ready(&self) -> Vec<Notification> {
        std::mem::take(&mut self.lock().ready)
    }

    /// 阻塞到有完成通知為止；沒有通知也沒有執行中的審查時回 `false`。
    /// 只能在非 tokio worker 的執行緒（互動迴圈主執行緒）呼叫。
    pub fn wait_ready(&self) -> bool {
        let idle = |s: &mut State| s.ready.is_empty() && s.running > 0;
        let state = self.inner.1.wait_while(self.lock(), idle).unwrap_or_else(|e| e.into_inner());
        !state.ready.is_empty()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.inner.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
mod tests;
