//! `-p` 的頂層 `/<技能>`：展開成要送給模型的內容（REQ-296 FR-296-04）。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::{run_skill_shell, skill_prompt, SkillPrompt};
use oh_my_moda_cli::turn_interrupt::{self, TurnInterruptConfig, TurnInterrupted, TurnOutcome};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::Hooks;

/// 展開技能與自訂命令；其他文字原樣回傳。`Err`：內嵌命令沒有獲准、失敗或被中斷，不得送出。
pub(super) async fn expand(agent: &Agent, prompt: String, session_id: &str) -> anyhow::Result<String> {
    // 前面有空白的是一般訊息（FR-296-01）。
    if !prompt.starts_with('/') {
        return Ok(prompt);
    }
    let skill = match skill_prompt(agent, &prompt).await {
        None => return Ok(prompt),
        Some(SkillPrompt::Text(text)) => return Ok(text),
        Some(SkillPrompt::Shell(skill)) => skill,
    };
    let mut cfg = TurnInterruptConfig::for_session(session_id.to_string(), false);
    cfg.print = true;
    // 回合還沒開始，中斷不觸發 `Interrupt` hook，與 `prompt_hook::check` 相同。
    match turn_interrupt::run(run_skill_shell(agent, &skill), &Hooks::new(Settings::default()), &cfg).await {
        TurnOutcome::Completed(result) => result.map_err(anyhow::Error::msg),
        TurnOutcome::Interrupted(source) => Err(TurnInterrupted(source).into()),
    }
}
