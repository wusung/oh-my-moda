//! `AskUserQuestion` 工具（SA-187）：模型向使用者提問，答案以純文字送回。
//!
//! 只在主會話的互動模式提供。說明與參數定義（`definition.json`）逐字取自 Claude Code 2.1.357；
//! 其中的 `answers`、`annotations`、`metadata` 只接受、不使用，模型不能替使用者作答。

mod answer;
mod input;
mod summary;
mod view;

use crate::loop_helpers::wait_if_escaped;
use async_trait::async_trait;
use input::Input;
use oh_my_moda_ui::question_card::{self, Question};
use oh_my_moda_ui::stdin_gate;
use serde_json::Value;
use std::any::Any;
use std::io::{self, IsTerminal};
use std::sync::LazyLock;

static DEFINITION: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("ask_user_question/definition.json")).expect("definition.json"));

pub(crate) const NAME: &str = "AskUserQuestion";

pub struct AskUserQuestion;

/// 顯示提問並等待作答，回傳給模型的文字。取消時結束回合，做法同 `ExitPlanMode` 的選單。
fn ask(input: &Input) -> io::Result<String> {
    let questions = input.questions.iter().map(|q| Question { options: q.options.len(), multi: q.multi });
    let render = |card: &question_card::Card| {
        let height = usize::from(console::Term::stdout().size().0);
        view::rows(input, card, crate::tool_render::terminal_width(), height)
    };
    match question_card::ask(questions.collect(), &render)? {
        Some(card) => {
            let arrow = if crate::tool_render::cached_utf8_locale() { "→" } else { "->" };
            let rows = summary::answered(input, &card, arrow);
            if !rows.is_empty() {
                crate::tool_render::render_question_summary("Answered Claude's questions:", &rows, false);
            }
            Ok(answer::text(input, &card))
        }
        None => {
            crate::tool_render::render_question_summary("Declined to answer Claude's questions:", &summary::declined(input), true);
            stdin_gate::report_esc();
            Err(io::Error::other("prompt cancelled"))
        }
    }
}

#[async_trait]
impl super::Tool for AskUserQuestion {
    fn name(&self) -> String {
        NAME.to_string()
    }

    fn description(&self) -> String {
        DEFINITION["description"].as_str().unwrap_or_default().to_string()
    }

    fn input_schema(&self) -> Value {
        DEFINITION["input_schema"].clone()
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let input = input::parse(&args).map_err(anyhow::Error::msg)?;
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            anyhow::bail!("AskUserQuestion requires an interactive terminal");
        }
        // 在 `spawn_blocking` 內等待按鍵，回合的中斷監看才能同時執行（D-176）。
        let asked = tokio::task::spawn_blocking(move || ask(&input)).await?;
        if asked.is_err() {
            wait_if_escaped().await;
        }
        Ok(Value::String(asked?))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }

    /// 提問本身就是在等使用者，不另外詢問權限。
    fn requires_permission(&self) -> bool {
        false
    }

    fn read_only_hint(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests;
