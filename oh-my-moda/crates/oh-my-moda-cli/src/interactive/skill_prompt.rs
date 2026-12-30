//! 互動模式輸入 `/<技能>`：取得要送給模型的內文，需要時先執行內嵌命令（SA-331；REQ-302）。

use oh_my_moda_agent::slash_commands::{SkillPrompt, SlashCommandHandler};
use oh_my_moda_agent::terminal_text::for_stderr;
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::turn_interrupt::{self, TurnOutcome};
use oh_my_moda_cli::{bottom_bar, dialogue, render, turn_status};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// 技能沒有送出，原因已顯示；回到輸入。
pub(super) struct Stopped;

/// `input` 不是技能時為 `Ok(None)`。執行命令期間可用 Esc 中止，子程序一併停止（NFR-302-01）。
pub(super) async fn expand(
    input: &str,
    handler: &SlashCommandHandler,
    agent: &Arc<Mutex<Agent>>,
    session: Option<Uuid>,
) -> Result<Option<String>, Stopped> {
    let skill = match handler.top_level_skill_prompt(input).await {
        None => return Ok(None),
        Some(SkillPrompt::Text(text)) => return Ok(Some(text)),
        Some(SkillPrompt::Shell(skill)) => skill,
    };
    if crate::setup::model_unset::block_unset_turn(agent).await {
        return Err(Stopped); // 沒有模型可送，不先執行命令
    }
    turn_status::begin();
    let key = turn_interrupt::session_key(session);
    let (hooks, cfg) = turn_interrupt::agent_interrupt_config(&agent.lock().unwrap(), key, render::interactive());
    let outcome = {
        let _bar = if cfg.watch_keyboard { bottom_bar::begin_turn() } else { None };
        turn_interrupt::run(handler.run_skill_shell(&skill), &hooks, &cfg).await
    };
    match outcome {
        TurnOutcome::Completed(Ok(text)) => return Ok(Some(text)),
        TurnOutcome::Completed(Err(message)) => eprintln!("{}", for_stderr(&message)),
        TurnOutcome::Interrupted(source) => {
            println!("{}", dialogue::interrupted(&turn_interrupt::describe(&source), dialogue::depth()));
        }
    }
    Err(Stopped)
}
