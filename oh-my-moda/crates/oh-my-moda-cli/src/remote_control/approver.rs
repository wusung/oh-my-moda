//! 把工具呼叫交給伺服器終端機的使用者，並讓遠端知道正在等待與沒有執行的原因（REQ-047 FR-047-06、FR-047-08）。

use super::protocol;
use super::session::SharedWriter;
use async_trait::async_trait;
use oh_my_moda_agent::local_approval::{LocalApprover, Verdict};
use oh_my_moda_cli::remote_console::{Outcome, Session};
use std::sync::{Arc, Mutex, PoisonError};

pub(super) struct HostApprover {
    /// `None`：伺服器沒有終端機，沒有人能核准。
    host: Option<Arc<Session>>,
    writer: SharedWriter,
    /// 目前處理的遠端訊息，顯示在核准畫面。
    message: Mutex<String>,
}

impl HostApprover {
    pub(super) fn new(host: Option<Arc<Session>>, writer: SharedWriter) -> Self {
        Self { host, writer, message: Mutex::default() }
    }

    pub(super) fn begin(&self, message: &str) {
        *self.message.lock().unwrap_or_else(PoisonError::into_inner) = message.to_string();
    }

    /// 工具關閉時，如何才能使用。
    pub(super) fn how_to_enable(&self) -> &'static str {
        if self.host.is_some() {
            "Tools are off for this connection. Someone at the host's terminal has to turn them on with \"allow\"."
        } else {
            "Tools need approval from someone at the host, but the server has no terminal to ask in. Start it in a terminal to use tools."
        }
    }

    async fn tell(&self, text: &str) {
        // 已斷線時由讀取端結束連線。
        let _ = protocol::write_text(&mut *self.writer.lock().await, text).await;
    }
}

#[async_trait]
impl LocalApprover for HostApprover {
    async fn ask(&self, tool: &str, shown: &str) -> Verdict {
        let Some(host) = &self.host else {
            return Verdict::Refused(self.how_to_enable().to_string());
        };
        self.tell(&format!("[{tool}] Waiting for approval at the host.")).await;
        let message = self.message.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let why = match host.ask(tool, &message, shown).await {
            Outcome::Approved => return Verdict::Approved,
            Outcome::Refused => "The user at the host refused it.",
            Outcome::TimedOut => "Nobody at the host answered in time.",
            Outcome::ToolsOff => "Tools are off for this connection.",
        };
        self.tell(&format!("[{tool}] Not run. {why}")).await;
        Verdict::Refused(why.to_string())
    }
}
