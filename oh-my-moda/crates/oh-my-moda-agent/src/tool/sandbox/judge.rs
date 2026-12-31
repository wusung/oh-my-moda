//! auto 模式下，沙箱命令要連到未列入的主機時，交給分類器判斷（SA-336 D，REQ-073 FR-073-03）。
//!
//! 每個命令一個 [`Judge`]：同一組主機與連接埠只問一次，同時到達的連線共用結果；不同目標有數量上限。

use crate::classifier::{self, ClassifierDecision};
use futures::future::BoxFuture;
use oh_my_moda_config::settings::Settings;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::OnceCell;

/// 一個命令最多詢問的不同目標數；超過的不詢問，直接拒絕。
const MAX_TARGETS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Allow,
    Denied,
    /// 分類器失敗、逾時，或超過目標數上限。
    Unavailable,
}

/// 詢問分類器所需的會話資料，由 agent loop 在執行 Bash 之前準備。
pub struct Context {
    pub settings: Arc<Settings>,
    pub model: String,
    pub session_id: String,
    pub recent_user_messages: Vec<String>,
}

impl Context {
    async fn ask(&self, args: &Value) -> Answer {
        let decision = classifier::classifier_gate(
            &self.settings,
            &self.model,
            "SandboxNetworkAccess",
            args,
            &self.session_id,
            false,
            &self.recent_user_messages,
            &self.settings.auto_mode,
        )
        .await;
        match decision {
            ClassifierDecision::Allow => Answer::Allow,
            ClassifierDecision::Deny(_) => Answer::Denied,
            ClassifierDecision::Failed(_) => Answer::Unavailable,
        }
    }
}

type Ask = Box<dyn Fn(Value) -> BoxFuture<'static, Answer> + Send + Sync>;

/// 一個命令的判斷器。
pub struct Judge {
    command: String,
    send: Ask,
    targets: Mutex<HashMap<(String, u16), Arc<OnceCell<Answer>>>>,
}

impl std::fmt::Debug for Judge {
    /// 不印命令：可能含憑證。
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Judge").finish_non_exhaustive()
    }
}

impl Judge {
    pub fn new(context: Arc<Context>, command: &str) -> Self {
        Self::with(command, move |args| {
            let context = Arc::clone(&context);
            Box::pin(async move { context.ask(&args).await })
        })
    }

    /// `send` 送出一次詢問。
    pub(super) fn with(command: &str, send: impl Fn(Value) -> BoxFuture<'static, Answer> + Send + Sync + 'static) -> Self {
        Self { command: command.to_string(), send: Box::new(send), targets: Mutex::default() }
    }

    /// `host` 為正規化後的名稱。
    pub async fn ask(&self, host: &str, port: u16) -> Answer {
        let Some(target) = self.target(host, port) else { return Answer::Unavailable };
        *target.get_or_init(|| (self.send)(json!({"host": host, "port": port, "command": self.command}))).await
    }

    /// 這個目標共用的結果；是新目標而且已達上限時為 `None`。
    fn target(&self, host: &str, port: u16) -> Option<Arc<OnceCell<Answer>>> {
        let mut targets = self.targets.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (host.to_string(), port);
        if !targets.contains_key(&key) && targets.len() >= MAX_TARGETS {
            return None;
        }
        Some(Arc::clone(targets.entry(key).or_default()))
    }
}

#[cfg(test)]
mod tests;
