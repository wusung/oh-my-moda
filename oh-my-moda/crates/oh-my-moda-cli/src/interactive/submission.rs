//! 互動模式的使用者訊息：送出前執行 `UserPromptSubmit` hook（SA-346 第 3 批；REQ-309）。

use super::session_start;
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::prompt_hook::{self, Checked, Notice};
use oh_my_moda_cli::turn_interrupt::{self, TurnInterruptConfig};
use oh_my_moda_cli::{bottom_bar, dialogue, render, restore_input, turn_status};
use oh_my_moda_hooks::{InterruptSource, PromptContext};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// 訊息來源，決定是否執行 hook，以及沒有送出時能否放回輸入列。
pub(super) enum Origin {
    /// 使用者在提示框輸入。
    Typed,
    /// 背景審查與背景命令的結果：執行 hook，但不放回輸入列。
    Background,
    /// 網路同意等系統訊息：不執行 hook。
    Notice,
    /// 排隊期間已完成檢查，不再執行一次；hook 的內容已在 `contexts`。
    Checked,
}

/// 一次送出所帶的資料。
pub(super) struct Submission {
    /// 同一回合中排在前面的訊息（D-198）。
    pub earlier: Vec<String>,
    /// hook 附上的內容。回合確定開始時才交給 agent，否則會留到下一則訊息。
    pub contexts: Vec<PromptContext>,
    pub origin: Origin,
}

impl Submission {
    pub fn new(origin: Origin, earlier: Vec<String>) -> Self {
        Self { earlier, contexts: Vec::new(), origin }
    }

    /// 只有使用者打的內容可以放回輸入列。
    fn put_back(&self, messages: &[String]) -> bool {
        matches!(self.origin, Origin::Typed) && !messages.is_empty() && restore_input::put_back(&messages.join("\n"))
    }

    /// 被中斷：使用者按的就把內容放回輸入列；放不回去或其他原因則印出說明。
    fn interrupted(&self, source: &InterruptSource, messages: &[String]) -> Stopped {
        if !(matches!(source, InterruptSource::Person { .. }) && self.put_back(messages)) {
            dialogue::show_interrupted(&turn_interrupt::describe(source));
        }
        Stopped
    }
}

/// 訊息沒有送出，原因已顯示；回到輸入。
pub(super) struct Stopped;

/// 依序檢查 `sub.earlier` 與 `prompt`。`earlier` 中被擋下的移除，其餘照送；`prompt` 被擋下時整次都不送出。
pub(super) async fn check(prompt: &str, sub: &mut Submission, agent: &Arc<Mutex<Agent>>, session: Option<Uuid>) -> Result<(), Stopped> {
    if let Err(source) = session_start::finish(session).await {
        let messages: Vec<String> = std::mem::take(&mut sub.earlier).into_iter().chain([prompt.to_string()]).collect();
        return Err(sub.interrupted(&source, &messages));
    }
    if matches!(sub.origin, Origin::Notice | Origin::Checked) {
        return Ok(());
    }
    let key = turn_interrupt::session_key(session);
    let hooks = agent.lock().unwrap().prompt_hooks(key.clone()); // 執行 hook 時不持有 agent 的鎖
    let Some(hooks) = hooks else { return Ok(()) };
    if crate::setup::model_unset::block_unset_turn(agent).await {
        return Err(Stopped); // 沒有模型可送，不先執行 hook
    }
    turn_status::begin();
    let cfg = TurnInterruptConfig::for_session(key, render::interactive());
    let messages: Vec<String> = std::mem::take(&mut sub.earlier).into_iter().chain([prompt.to_string()]).collect();
    let mut passed = Vec::new();
    for (at, message) in messages.iter().enumerate() {
        let checked = {
            let _bar = if cfg.watch_keyboard { bottom_bar::begin_turn() } else { None };
            prompt_hook::check(&hooks, message, &cfg, &show).await
        };
        match checked {
            Checked::Send(message) => {
                passed.push(message.text);
                sub.contexts.extend(message.contexts);
            }
            Checked::Refused(refused) => {
                println!("{}", refused.message);
                if at + 1 == messages.len() {
                    passed.extend(refused.restore.then(|| message.clone()));
                    sub.put_back(&passed);
                    return Err(Stopped);
                }
            }
            Checked::Interrupted(source) => {
                passed.extend_from_slice(&messages[at..]);
                let by_user = matches!(source, InterruptSource::Person { .. });
                if !(by_user && sub.put_back(&passed)) {
                    dialogue::show_interrupted(&turn_interrupt::describe(&source));
                }
                return Err(Stopped);
            }
        }
    }
    passed.pop(); // 最後一則是 `prompt`，由呼叫端送出
    sub.earlier = passed;
    Ok(())
}

pub(super) fn show(notice: Notice) {
    match notice {
        Notice::Warning(text) => eprintln!("{text}"),
        Notice::Failure(text) | Notice::System(text) => println!("{text}"),
    }
}
