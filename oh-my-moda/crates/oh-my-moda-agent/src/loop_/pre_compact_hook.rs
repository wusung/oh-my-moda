//! 壓縮之前執行 `PreCompact` hook（REQ-309 FR-309-20、REQ-310 FR-310-12）。

use super::AgenticLoop;
use crate::terminal_text::strip_terminal_controls;
use crate::tool_render;
use oh_my_moda_hooks::PreCompactInput;

impl AgenticLoop {
    /// `Ok` 是要加入摘要指示的文字；`Err` 是擋下壓縮時要顯示的訊息。`custom` 為 `/compact` 的指示。
    pub(crate) async fn pre_compact(&mut self, trigger: &str, custom: Option<&str>) -> Result<Option<String>, String> {
        if !self.hooks.has_pre_compact(trigger) {
            return Ok(None);
        }
        let session = self.hook_session();
        let input = PreCompactInput { session: session.input(), trigger, custom_instructions: custom };
        let outcome = self.hooks.run_pre_compact(input).await;
        for warning in &outcome.warnings {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{}", strip_terminal_controls(warning)));
        }
        for failure in &outcome.failures {
            self.note_compact_hook(failure);
        }
        match outcome.blocked {
            Some(message) => Err(strip_terminal_controls(&message).to_string()),
            None => Ok((!outcome.instructions.is_empty()).then(|| outcome.instructions.join("\n\n"))),
        }
    }

    /// 顯示給使用者；同一回合內相同的文字只顯示一次。子代理只寫 debug log。
    pub(super) fn note_compact_hook(&mut self, text: &str) {
        if !self.auto_turn.first_note(text) {
            return;
        }
        let text = strip_terminal_controls(text);
        if self.is_subagent {
            oh_my_moda_config::debug::log("hooks", "PreCompact hook blocked or failed in a subagent");
        } else if self.tool_events_visible() {
            tool_render::render_hook_note(&text);
        } else {
            oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: {text}"));
        }
    }
}
