//! 使用者訊息送出之前執行 `UserPromptSubmit` hook（SA-346 第 2 批；REQ-309）。
//! `-p`、互動模式與遠端控制共用。

use crate::turn_interrupt::{self, TurnInterruptConfig, TurnOutcome};
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_agent::{PromptHooks, UserMessage};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::{Hooks, InterruptSource};
use serde_json::{json, Value};
use std::sync::Mutex;

/// 一則訊息的檢查結果。
pub enum Checked {
    /// 可以送出：原文與 hook 附上的內容。
    Send(UserMessage),
    Refused(Refused),
    /// 檢查期間被中斷；訊息沒有送出。
    Interrupted(InterruptSource),
}

/// 沒有送出的訊息。
pub struct Refused {
    /// 給使用者看的完整說明。
    pub message: String,
    /// 原文可以放回輸入列。
    pub restore: bool,
}

/// 檢查期間要告知使用者的事。
pub enum Notice {
    /// 不影響送出的 hook 失敗；只在互動模式顯示。
    Failure(String),
    Warning(String),
    /// hook 的 `systemMessage`，已加上來源。
    System(String),
}

impl Notice {
    pub fn text(&self) -> &str {
        match self {
            Self::Failure(text) | Self::Warning(text) | Self::System(text) => text,
        }
    }
}

/// 在回合之外檢查一則訊息，期間可中斷。
/// 回合還沒開始，所以中斷不觸發 `Interrupt` hook（同 `/compact`）。
pub async fn check(hooks: &PromptHooks, prompt: &str, cfg: &TurnInterruptConfig, show: &(dyn Fn(Notice) + Send + Sync)) -> Checked {
    match turn_interrupt::run(check_in_turn(hooks, prompt, show), &Hooks::new(Settings::default()), cfg).await {
        TurnOutcome::Completed(Ok(message)) => Checked::Send(message),
        TurnOutcome::Completed(Err(refused)) => Checked::Refused(refused),
        TurnOutcome::Interrupted(source) => Checked::Interrupted(source),
    }
}

/// 會話被 hook 的 `sessionTitle` 重新命名時，暫存 (會話代號、新名稱)，由 `shown_name` 取出。
static RENAMED: Mutex<Option<(String, String)>> = Mutex::new(None);

/// 取出與 `session_id` 相符的重新命名結果；代號不同則清掉並回 `None`。
pub fn take_renamed(session_id: &str) -> Option<String> {
    let mut renamed = RENAMED.lock().unwrap_or_else(|e| e.into_inner());
    match renamed.take() {
        Some((id, name)) if id == session_id => Some(name),
        Some(_) => None,
        None => None,
    }
}

/// 在進行中的回合內檢查一則訊息。中斷由該回合處理，這裡不可再登記一次。
pub async fn check_in_turn(hooks: &PromptHooks, prompt: &str, show: &(dyn Fn(Notice) + Send + Sync)) -> Result<UserMessage, Refused> {
    let outcome = hooks.check(prompt).await;
    outcome.warnings.iter().for_each(|text| show(Notice::Warning(strip_terminal_controls(text))));
    outcome.failures.iter().for_each(|text| show(Notice::Failure(strip_terminal_controls(text))));
    for text in &outcome.system_messages {
        show(Notice::System(format!("UserPromptSubmit says: {}", strip_terminal_controls(text))));
    }
    // 被擋下時不改名（outcome.title 已是 None）；只有放行且有 sessionTitle 時才改名。
    if outcome.refusal.is_none() {
        if let Some(title) = outcome.title {
            let cleaned = strip_terminal_controls(&title.replace('\n', " "));
            match hooks.rename_session(&cleaned) {
                Ok(Some(name)) => {
                    RENAMED.lock().unwrap_or_else(|e| e.into_inner()).replace((hooks.session_id().to_string(), name));
                }
                Ok(None) => {}
                Err(reason) => show(Notice::Warning(format!("UserPromptSubmit hook sessionTitle ignored: {reason}"))),
            }
        }
    }
    match outcome.refusal {
        Some(message) => Err(Refused { message: strip_terminal_controls(&message), restore: outcome.restore }),
        None => Ok(UserMessage { text: prompt.to_string(), contexts: outcome.contexts }),
    }
}

/// `-p` 的顯示方式：警告印到 stderr；`systemMessage` 回傳為 stream-json 事件，由呼叫端送出；失敗不顯示。
pub fn print_notice(notice: Notice, session_id: &str) -> Option<Value> {
    match notice {
        Notice::Warning(text) => {
            eprintln!("{text}");
            None
        }
        Notice::Failure(_) => None,
        Notice::System(text) => Some(event(&text, "notice", session_id)),
    }
}

/// 訊息沒有送出時的 stream-json 事件。
pub fn refused_event(refused: &Refused, session_id: &str) -> Value {
    event(&refused.message, "warning", session_id)
}

fn event(content: &str, level: &str, session_id: &str) -> Value {
    json!({
        "type": "system",
        "subtype": "informational",
        "content": content,
        "level": level,
        "uuid": uuid::Uuid::new_v4().to_string(),
        "session_id": session_id,
    })
}
