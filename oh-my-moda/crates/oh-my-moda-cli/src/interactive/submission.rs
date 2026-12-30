//! 互動模式使用者訊息送出前的 `UserPromptSubmit` hook 檢查（SA-346 第 3 批；REQ-309）。

use oh_my_moda_agent::Agent;
use oh_my_moda_agent::loop_::PromptContext;
use oh_my_moda_agent::PromptHooks;
use oh_my_moda_agent::UserMessage;
use oh_my_moda_cli::bottom_bar;
use oh_my_moda_cli::dialogue;
use oh_my_moda_cli::prompt_hook::{print_notice, Checked};
use oh_my_moda_cli::render;
use oh_my_moda_cli::restore_input;
use oh_my_moda_cli::turn_interrupt::{self, TurnInterruptConfig, TurnOutcome};
use oh_my_moda_cli::turn_status;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// 訊息來源，決定是否執行 `UserPromptSubmit` hook。
pub(crate) enum Origin {
    /// 使用者在提示框輸入。
    Typed,
    /// 背景審查送來。
    Background,
    /// 網路同意等系統訊息。
    Notice,
}

/// 一則要送出的使用者訊息與它的 hook 結果。
pub(crate) struct Submission {
    pub earlier: Vec<String>,
    pub contexts: Vec<PromptContext>,
    pub origin: Origin,
}

/// 技能沒有送出，原因已顯示；回到輸入。
pub(crate) struct Stopped;

/// 在送給模型前執行 `UserPromptSubmit` hook。`Err(Stopped)`：沒有送出，原因已顯示。
pub(crate) async fn check(
    prompt: &str,
    original: &str,
    sub: &mut Submission,
    agent: &Arc<Mutex<Agent>>,
    session: Option<Uuid>,
) -> Result<(), Stopped> {
    // 只有 Typed、Background 執行 hook。
    if !matches!(sub.origin, Origin::Typed | Origin::Background) {
        return Ok(());
    }
    let session_id = turn_interrupt::session_key(session);
    let hooks = {
        let agent = agent.lock().unwrap();
        match agent.prompt_hooks(session_id.clone(), None) {
            Some(hooks) => hooks,
            None => return Ok(()),
        }
    };
    // 取得 PromptHooks 後放開 agent 鎖，再執行 hook（避免鎖住整個回合）。
    drop(agent);
    turn_status::begin();
    let key = turn_interrupt::session_key(session);
    let (interrupt_hooks, cfg) = {
        let agent = agent.lock().unwrap();
        turn_interrupt::agent_interrupt_config(&agent, key, render::interactive())
    };
    let show = |notice: oh_my_moda_cli::prompt_hook::Notice| {
        let _ = print_notice(notice, &session_id);
    };
    match oh_my_moda_cli::prompt_hook::check(&hooks, prompt, &cfg, &show).await {
        Checked::Send(um) => {
            sub.contexts.extend(um.contexts);
            Ok(())
        }
        Checked::Refused(refused) => {
            println!("{}", refused.message);
            if matches!(sub.origin, Origin::Typed) && refused.restore {
                restore_input::put_back(original);
            }
            Err(Stopped)
        }
        Checked::Interrupted(source) => {
            let text = turn_interrupt::describe(&source);
            if !restore_input::put_back(original) {
                println!("{}", dialogue::interrupted(&text, dialogue::depth()));
            }
            Err(Stopped)
        }
    }
}
