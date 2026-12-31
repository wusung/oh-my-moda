//! REQ-196：agentic loop 回合上限與收斂。
//!
//! - 上限解析（FR-196-01/02/04）：`--max-turns`（僅 `-p`）> `OMMD_MAX_ITERATIONS`
//!   （過渡舊名 `OMD_MAX_ITERATIONS`）> 模式預設（`-p` 無上限；互動 1000）。
//! - 達上限（FR-196-03/05）：上限 ≥ 2 時最後一回合固定為 wrap-up 請求（Lead OQ-2(b)：
//!   wrap-up 計入上限）；上限 1 時唯一回合為一般回合，結束後以本地摘要收尾（不再送請求）。
//! - no-progress 中止（FR-196-08、Lead OQ-2(c)）：先 wrap-up 再結束。
//! - 錯誤訊息契約（FR-196-06）：上限值、來源、`--max-turns`、`OMMD_MAX_ITERATIONS` 與優先序。
use super::{AgenticLoop, LoopGuard, TurnFallback};
use crate::run_budget::{self, BudgetExceeded};
use oh_my_moda_model::traits::Generation;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// 互動模式防呆上限（FR-196-02，PM OQ-1）。
pub const DEFAULT_MAX_ITERATIONS_INTERACTIVE: u32 = 1000;

static PRINT_MODE: AtomicBool = AtomicBool::new(false);
/// `--max-turns` 旗標值；0 表示未設。
static FLAG_MAX_TURNS: AtomicU32 = AtomicU32::new(0);

/// `-p` 模式進入點呼叫一次（建立任何 loop 之前）：未設上限時改用 `-p` 預設（無上限），
/// 並記錄 `--max-turns` 旗標值（最高優先）。
pub fn configure_print_mode(max_turns: Option<u32>) {
    PRINT_MODE.store(true, Ordering::SeqCst);
    FLAG_MAX_TURNS.store(max_turns.unwrap_or(0), Ordering::SeqCst);
}

/// 上限的來源（錯誤訊息揭露用）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LimitSource {
    Flag,
    Env,
    PrintDefault,
    InteractiveDefault,
    /// 代理定義檔的 `maxTurns`（SA-381 裁決 7）。
    AgentDefinition,
}

impl LimitSource {
    fn label(self) -> &'static str {
        match self {
            LimitSource::Flag => "--max-turns",
            LimitSource::Env => "OMMD_MAX_ITERATIONS",
            LimitSource::PrintDefault => "print-mode default",
            LimitSource::InteractiveDefault => "interactive default",
            LimitSource::AgentDefinition => "maxTurns in the agent definition",
        }
    }
}

/// 優先序說明（`--help` 與錯誤訊息共用語意）。
pub const LIMIT_PRECEDENCE: &str = "Limit precedence: --max-turns N (print mode only) > OMMD_MAX_ITERATIONS (legacy OMD_MAX_ITERATIONS, deprecated) > default (print mode: unlimited; interactive: 1000).";

/// 依優先序解析回合上限；`None` 表示無上限。
#[cfg(test)]
thread_local! {
    /// 測試用：覆寫本執行緒的上限（`Some(None)`＝無上限），避免改 process env 干擾並行測試。
    pub(super) static TEST_LIMIT: std::cell::Cell<Option<Option<u32>>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn resolve_turn_limit() -> (Option<u32>, LimitSource) {
    #[cfg(test)]
    if let Some(limit) = TEST_LIMIT.with(|c| c.get()) {
        return (limit, LimitSource::Env);
    }
    resolve_with(FLAG_MAX_TURNS.load(Ordering::SeqCst), PRINT_MODE.load(Ordering::SeqCst))
}

/// `flag`＝`--max-turns`（0＝未設）；`print`＝是否 `-p` 模式。
fn resolve_with(flag: u32, print: bool) -> (Option<u32>, LimitSource) {
    if flag >= 1 {
        return (Some(flag), LimitSource::Flag);
    }
    let (default, source) = if print {
        (None, LimitSource::PrintDefault)
    } else {
        (Some(DEFAULT_MAX_ITERATIONS_INTERACTIVE), LimitSource::InteractiveDefault)
    };
    if let Some(v) = oh_my_moda_config::env::lookup_env("OMMD_MAX_ITERATIONS") {
        match v.trim().parse::<u32>() {
            Ok(n) if n >= 1 => return (Some(n), LimitSource::Env),
            _ => eprintln!(
                "warning: OMMD_MAX_ITERATIONS='{v}' is not a valid positive integer; using the {}",
                source.label()
            ),
        }
    }
    (default, source)
}

/// no-progress 中止（D-005）的錯誤型別；loop 據此先 wrap-up 再結束。
#[derive(Debug)]
pub(super) struct NoProgressAbort(pub(super) String);

/// `PermissionRequest` hook 回 `interrupt`：結束回合，不可再送請求。內容是給模型的拒絕訊息。
#[derive(Debug)]
pub(super) struct HookInterrupt(pub(super) String);

impl std::fmt::Display for HookInterrupt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PermissionRequest hook ended the turn: {}", self.0)
    }
}

impl std::error::Error for HookInterrupt {}

impl std::fmt::Display for NoProgressAbort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NoProgressAbort {}

const MAX_TURNS_PROMPT: &str = "\n\n你已達到最大迭代次數限制，本回合不會執行任何工具。請總結：\n1. 已完成的項目\n2. 未完成的項目\n3. 建議的下一步行動\n請提供簡潔的回應。";
const NO_PROGRESS_PROMPT: &str = "\n\n偵測到沒有進展（連續相同的工具呼叫），loop 已停止；未達最大迭代次數也一律收尾，本回合不會執行任何工具。請總結：\n1. 已完成的項目\n2. 未完成的項目\n3. 建議的下一步行動\n請提供簡潔的回應。";

impl LoopGuard {
    /// 進入第 `turn` 回合（1 起算）前是否已達上限：上限 ≥ 2 時第 `m` 回合即收尾回合；
    /// 上限 1 時第 1 回合為一般回合，第 2 回合即超限。
    pub(super) fn limit_reached(&self, turn: u32) -> bool {
        matches!(self.max_iterations, Some(m) if turn > m || (turn == m && m >= 2))
    }

    /// 已用 `used` 回合後是否還能再送一次 wrap-up 請求（不超過上限）。
    fn can_request_wrap_up(&self, used: u32) -> bool {
        self.max_iterations.map_or(true, |m| used < m)
    }

    /// 模型未提供收尾文字時的本地摘要（Lead：無文字 → loop 自動生成）。
    fn local_wrap_up(&self) -> String {
        format!(
            "已完成：{} 個工具呼叫（見上方 Progress so far）。\n未完成：模型在 loop 停止前未產出最終回答。\n建議下一步：提高上限（-p 用 --max-turns N，或設 OMMD_MAX_ITERATIONS）後重試，或依上方進度接續。",
            self.progress.len()
        )
    }

    /// D-005 no-progress 中止錯誤（第 `count` 次相同呼叫未執行）。
    pub(super) fn no_progress_abort(&self, tool_name: &str, count: u32) -> anyhow::Error {
        NoProgressAbort(format!(
            "Agentic loop aborted: no progress detected — tool '{tool_name}' was called {count} times consecutively with identical arguments; the repeated call was not executed.\nProgress so far ({} tool calls):\n{}\nNot completed: the model did not produce a final answer; inspect the progress above before retrying.",
            self.progress.len(),
            self.progress_summary()
        ))
        .into()
    }

    /// FR-196-06 超限錯誤（`exceeded maximum iterations` 字樣供 `error_max_turns` 判定）。
    pub(super) fn max_turns_error(&self, wrap_up: &str) -> anyhow::Error {
        let limit = self.max_iterations.map_or_else(|| "unlimited".to_string(), |m| m.to_string());
        anyhow::anyhow!(
            "Agentic loop exceeded maximum iterations ({limit}).\nLimit {limit} set by {}. {LIMIT_PRECEDENCE}\nProgress so far ({} tool calls):\n{}\nNot completed: iteration limit of {limit} reached before the model produced a final answer; remaining work is unfinished.\nWrap-up:\n{wrap_up}",
            self.limit_source.label(),
            self.progress.len(),
            self.progress_summary(),
        )
    }
}

impl AgenticLoop {
    /// 第 `turn` 回合達上限：回合內可送請求則請模型收尾，否則用本地摘要；回傳超限錯誤。
    pub(super) async fn stop_at_turn_limit(
        &mut self,
        messages: &mut Vec<Generation>,
        turn_fallback: &mut TurnFallback,
        guard: &LoopGuard,
        turn: u32,
    ) -> anyhow::Error {
        let wrap_up = if guard.can_request_wrap_up(turn - 1) {
            self.request_wrap_up(messages, turn_fallback, guard, MAX_TURNS_PROMPT).await
        } else {
            guard.local_wrap_up()
        };
        guard.max_turns_error(&wrap_up)
    }

    /// 工具回合中途出錯：no-progress 中止先補齊未執行的 tool_result 再 wrap-up；
    /// 其他錯誤原樣回傳。`turn` 為本回合序號（已用回合數）。
    pub(super) async fn stop_after_tool_error(
        &mut self,
        err: anyhow::Error,
        current_tool_call_id: &str,
        messages: &mut Vec<Generation>,
        turn_fallback: &mut TurnFallback,
        guard: &LoopGuard,
        turn: u32,
    ) -> anyhow::Error {
        if let Some(HookInterrupt(message)) = err.downcast_ref::<HookInterrupt>() {
            self.record_tool_result(current_tool_call_id, message, true);
            for id in &self.pending_tool_call_ids {
                self.record_tool_result(id, "not executed: the turn was ended by a PermissionRequest hook", true);
            }
            return err;
        }
        if err.is::<BudgetExceeded>() {
            for id in std::iter::once(current_tool_call_id).chain(self.pending_tool_call_ids.iter().map(String::as_str)) {
                self.record_tool_result(id, run_budget::STOPPED, true);
            }
        }
        let Some(abort) = err.downcast_ref::<NoProgressAbort>() else {
            return err;
        };
        let reason = abort.0.clone();
        // 每個 tool_use 都要有 tool_result，否則下一次請求會被 API 拒絕。
        let skipped = "not executed: agentic loop stopped (no progress detected)";
        let mut ids = vec![current_tool_call_id.to_string()];
        ids.append(&mut self.pending_tool_call_ids);
        for id in ids {
            self.push_tool_result(messages, &id, skipped.to_string(), true);
        }
        let wrap_up = if guard.can_request_wrap_up(turn) {
            self.request_wrap_up(messages, turn_fallback, guard, NO_PROGRESS_PROMPT).await
        } else {
            guard.local_wrap_up()
        };
        anyhow::anyhow!("{reason}\nWrap-up:\n{wrap_up}")
    }

    /// 注入收斂指令（synthetic user 訊息，Lead OQ-2(a)）並送一次請求；NFR-196-03：只送一次，
    /// 收尾回合的工具呼叫忽略並警告（OQ-2(c)），請求失敗或無文字時改用本地摘要。
    async fn request_wrap_up(
        &mut self,
        messages: &mut Vec<Generation>,
        turn_fallback: &mut TurnFallback,
        guard: &LoopGuard,
        prompt: &str,
    ) -> String {
        self.next_request(messages); // 先送出暫存的技能內容，再接收斂指令
        messages.push(Generation { thinking: Vec::new(), usage: None, text: prompt.to_string(), tool_calls: Vec::new() });
        let formatted_prompt = self.format_messages_for_openai(messages);
        let tool_definitions = self.tool_definitions();
        let spinner = crate::tool_render::Spinner::start(self.render_tool_events, crate::tool_render::THINKING_LABEL);
        let _muted = crate::live_reply::mute(); // 收尾文字由錯誤訊息顯示
        let gen_result = self
            .generate_with_fallback(&formatted_prompt, &tool_definitions, turn_fallback)
            .await;
        if let Some(spinner) = spinner {
            spinner.stop().await;
        }
        match gen_result {
            Ok(generation) => {
                if !generation.tool_calls.is_empty() {
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "warning: ignored {} tool call(s) in the wrap-up turn",
                        generation.tool_calls.len()
                    ));
                }
                let text_only = Generation { thinking: generation.thinking, usage: generation.usage, text: generation.text, tool_calls: Vec::new() };
                self.emit_assistant_event(&text_only);
                self.record_assistant(&text_only);
                if text_only.text.trim().is_empty() {
                    guard.local_wrap_up()
                } else {
                    text_only.text
                }
            }
            Err(e) => format!("(wrap-up unavailable: {e})\n{}", guard.local_wrap_up()),
        }
    }
}

#[cfg(test)]
mod tests;
