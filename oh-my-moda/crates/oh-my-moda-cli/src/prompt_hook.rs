//! `UserPromptSubmit` hook 檢查（-p 與互動模式，SA-346；REQ-309）。

use oh_my_moda_agent::PromptHooks;
use oh_my_moda_agent::UserMessage;
use crate::turn_interrupt::{run as run_turn, TurnInterruptConfig, TurnOutcome};
use oh_my_moda_hooks::{Hooks, InterruptSource};
use oh_my_moda_config::settings::Settings;

/// Hook 執行後的分派結果。
pub enum Checked {
    /// 可送出：原始提示與 hook 附上的內容。
    Send(UserMessage),
    /// 被擋下：`message` 為完整拒絕訊息，`restore` 為真時可放回輸入列。
    Refused { message: String, restore: bool },
    /// 檢查期間被中斷。
    Interrupted(InterruptSource),
}

/// 執行期間的通知：失敗、警告、`systemMessage`。
pub enum Notice {
    Failure(String),
    Warning(String),
    System(String),
}

/// 執行 `UserPromptSubmit` hook，期間可中斷；`show` 收到失敗、警告與 `systemMessage`。
pub async fn check(
    hooks: &PromptHooks,
    prompt: &str,
    cfg: &TurnInterruptConfig,
    show: &(dyn Fn(Notice) + Send + Sync),
) -> Checked {
    // 不觸發 `Interrupt` hook（照 compact_run.rs）：Interrupt 用空的 Hooks。
    let interrupt_hooks = Hooks::new(Settings::default());
    match run_turn(hooks.check(prompt), &interrupt_hooks, cfg).await {
        TurnOutcome::Interrupted(source) => Checked::Interrupted(source),
        TurnOutcome::Completed(outcome) => {
            for warning in outcome.warnings {
                show(Notice::Warning(warning));
            }
            for failure in outcome.failures {
                show(Notice::Failure(failure));
            }
            for system in outcome.system_messages {
                show(Notice::System(system));
            }
            if let Some(refusal) = outcome.refusal {
                Checked::Refused {
                    message: refusal,
                    restore: outcome.restore,
                }
            } else {
                Checked::Send(UserMessage {
                    text: prompt.to_string(),
                    contexts: outcome.contexts,
                })
            }
        }
    }
}
