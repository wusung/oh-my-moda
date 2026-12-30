//! `-p --input-format stream-json`：同一個會話的多個回合（REQ-031 FR-031-04、05）。
//!
//! 每個回合依序輸出 `system/init`、過程事件與一個 `result`。`usage`、`num_turns`、`duration_ms` 只計這個回合，
//! `total_cost_usd` 累計。stdin 結束後以最後一個回合的結果決定結束碼，與 Claude Code 相同。

use super::structured_output::{run_turns, StructuredOutput};
use super::{compaction_usage, print_code_review, print_compact, print_disabled, print_local, turn_report, PrintStats};
use super::{make_print_result, setup_print_event_sink, stream_json_init};
use crate::args::Args;
use crate::commands::usage;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::PromptHooks;
use oh_my_moda_agent::UserMessage;
use oh_my_moda_agent::compact::CompactError;
use oh_my_moda_agent::terminal_text::{for_stderr, strip_terminal_controls};
use oh_my_moda_agent::tool::bash::tasks;
use oh_my_moda_cli::prompt_hook::{check, Checked, Notice};
use oh_my_moda_cli::stream_input::{texts, Content, Message, Next, StreamInput};
use oh_my_moda_cli::turn_interrupt::{Between, TurnInterruptConfig, TurnInterrupted};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::InterruptSource;
use serde_json::{json, Value};
use std::io::Write;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

const FORMAT: &str = "stream-json";
/// 與 Claude Code 逐字相同。
const BLANK: &str = "Blank prompt — the message was only whitespace, so nothing was sent to the model.";

/// 整次執行共用的設定。
pub(super) struct Stream<'a> {
    pub input: Arc<StreamInput>,
    pub args: &'a Args,
    pub settings: &'a Settings,
    pub structured: &'a StructuredOutput,
    pub session: Option<Uuid>,
    pub session_id: &'a str,
    pub model: &'a str,
    /// 代理的 `initialPrompt`，放在第一則送給模型的訊息之前。
    pub initial: Option<String>,
}

/// 一個回合的結果。
struct Done {
    failed: bool,
    /// 使用者以 SIGINT 中斷，不再處理之後的訊息。
    stop: bool,
    /// 印出 `result` 之前就接管訊號：主控端收到結果後可能立刻送出 SIGINT。
    between: Between,
}

/// 開始讀取 stdin；控制請求的回覆直接印到 stdout。
pub(super) fn start_input() -> Arc<StreamInput> {
    StreamInput::start(std::io::stdin(), |event| println!("{event}"))
}

/// 處理訊息直到 stdin 結束，然後結束行程。
pub(super) async fn run(mut stream: Stream<'_>, mut agent: Agent) -> ! {
    oh_my_moda_agent::retry_event::enable(); // D-110
    let inbox = Arc::clone(&stream.input);
    let session_id = stream.session_id.to_string();
    let on = stream.args.replay_user_messages;
    let prompt_hooks = agent.prompt_hooks(session_id.clone(), None).map(Arc::new);
    let mut cfg = TurnInterruptConfig::for_session(session_id.clone(), false);
    cfg.print = true;
    agent = agent.with_mid_turn_inbox(mid_turn_hook(
        inbox, session_id, on, prompt_hooks, cfg,
    ));
    // 回合之間由這裡處理 SIGINT；回合期間由 `turn_interrupt` 接管。
    let mut between = Between::begin();
    let (mut failed, mut after_turn) = (false, false);
    loop {
        let next = tokio::select! {
            biased;
            _ = between.interrupted() => exit(failed),
            next = stream.input.next(after_turn) => next,
        };
        match next {
            Next::End => break,
            Next::Invalid(reason) => reject(&reason),
            Next::Turn(messages) => {
                if between.end() {
                    exit(failed);
                }
                let done = stream.turn(&mut agent, messages).await;
                (failed, between) = (done.failed, done.between);
                if done.stop {
                    exit(failed);
                }
            }
        }
        after_turn = true;
    }
    if !failed {
        tokio::select! {
            _ = between.interrupted() => {}
            _ = tasks::wait_main_background_tasks() => {} // SA-191
        }
    }
    exit(failed)
}

/// 建立 `with_mid_turn_inbox` 的 closure：取出中途訊息、執行 `UserPromptSubmit` hook 檢查，
/// 被擋下的訊息以 stream-json 事件印出並移除。
fn mid_turn_hook(
    inbox: Arc<StreamInput>,
    session_id: String,
    on: bool,
    prompt_hooks: Option<Arc<PromptHooks>>,
    cfg: TurnInterruptConfig,
) -> impl Fn() -> Pin<Box<dyn Future<Output = Vec<UserMessage>> + Send>> + Send + Sync + 'static {
    move || {
        let session_id = session_id.clone();
        let prompt_hooks = prompt_hooks.clone();
        let cfg = cfg.clone();
        let inbox = Arc::clone(&inbox);
        let on = on;
        let echo_session_id = session_id.clone();
        Box::pin(async move {
            let messages = inbox.take_plain();
            if on {
                for m in &messages {
                    println!("{}", m.replay_event(&echo_session_id));
                }
            }
            let all_texts: Vec<String> = texts(&messages);
            let mut result = Vec::new();
            if let Some(hooks) = &prompt_hooks {
                for text in all_texts {
                    let show_session = session_id.clone();
                    match check(hooks, &text, &cfg, &move |notice| {
                        match notice {
                            Notice::Warning(w) => {
                                eprintln!("{}", strip_terminal_controls(&w));
                            }
                            Notice::Failure(_) => {
                                // -p 模式（cfg.print = true）：不於 stderr 顯示失敗訊息
                            }
                            Notice::System(s) => {
                                let s = strip_terminal_controls(&s);
                                let event = json!({
                                    "type": "system",
                                    "subtype": "informational",
                                    "content": format!("UserPromptSubmit says: {}", s),
                                    "level": "warning",
                                    "uuid": Uuid::new_v4(),
                                    "session_id": show_session.clone(),
                                });
                                println!("{}", event);
                            }
                        }
                    }).await {
                        Checked::Send(um) => {
                            result.push(um);
                        }
                        Checked::Refused { message, restore: _ } => {
                            let event = json!({
                                "type": "system",
                                "subtype": "informational",
                                "content": message,
                                "level": "warning",
                                "uuid": Uuid::new_v4(),
                                "session_id": session_id.clone(),
                            });
                            println!("{}", event);
                        }
                        Checked::Interrupted(_) => {}
                    }
                }
            } else {
                for text in all_texts {
                    result.push(UserMessage { text, contexts: Vec::new() });
                }
            }
            result
        })
    }
}

/// 輸入有誤：原因印在 stderr，以 1 結束。
fn reject(reason: &str) -> ! {
    eprintln!("{}", for_stderr(reason));
    exit(true)
}

fn exit(failed: bool) -> ! {
    let _ = std::io::stdout().flush();
    std::process::exit(i32::from(failed))
}

impl Stream<'_> {
    /// `--replay-user-messages`：把送給模型的訊息印回 stdout。
    fn echo(&self) -> impl Fn(&[Message]) + Send + Sync + 'static {
        let (on, session_id) = (self.args.replay_user_messages, self.session_id.to_string());
        move |messages| messages.iter().filter(|_| on).for_each(|m| println!("{}", m.replay_event(&session_id)))
    }

    async fn turn(&mut self, agent: &mut Agent, messages: Vec<Message>) -> Done {
        let (started, stats) = (std::time::Instant::now(), Arc::new(Mutex::new(PrintStats::default())));
        self.structured.reset();
        println!("{}", stream_json_init(self.session_id, self.model, agent));
        let (structured, model, session_id) = (self.structured, self.model, self.session_id);
        let make_result = |is_error: bool, subtype: &str, text: &str| -> Value {
            structured.decorate(make_print_result(started, &stats, model, session_id, is_error, subtype, text))
        };
        if let Some(answer) = self.local(agent, &messages[0], &stats, &make_result).await {
            let between = Between::begin();
            let (failed, text) = match answer {
                Ok(text) => (false, text),
                Err(reason) => (true, reason),
            };
            let subtype = if failed { "error_during_execution" } else { "success" };
            println!("{}", make_result(failed, subtype, text.trim_end()));
            return Done { failed, stop: false, between };
        }
        self.echo()(&messages);
        let mut prompts = texts(&messages);
        if let Some(initial) = self.initial.take() {
            prompts[0] = format!("{initial}\n\n{}", prompts[0]);
        }
        let mark = compaction_usage::mark(agent);
        let sink = |agent: &mut Agent| setup_print_event_sink(agent, &stats, model, session_id, FORMAT, self.args.include_partial_messages);
        sink(agent);
        let result = tokio::select! {
            biased;
            result = run_turns(agent, prompts, self.session, structured, sink) => Ok(result),
            reason = self.input.invalid() => Err(reason),
        };
        let result = result.unwrap_or_else(|reason| {
            // 回合已中止：補齊會話紀錄，之後才能接回
            agent.history_recorder.iter().for_each(|r| r.finish_interrupted());
            reject(&reason)
        });
        let between = Between::begin();
        compaction_usage::add_since(agent, mark, &stats);
        let stop = result.as_ref().is_err_and(by_user);
        let failed = turn_report::print(result, FORMAT, self.settings, structured, &make_result);
        Done { failed, stop, between }
    }

    /// 不送主模型的訊息：在本機回答的指令、只有空白或無法送出的內容。其他訊息回傳 `None`。
    async fn local(
        &self,
        agent: &Agent,
        message: &Message,
        stats: &Mutex<PrintStats>,
        make_result: &dyn Fn(bool, &str, &str) -> Value,
    ) -> Option<Result<String, String>> {
        match &message.content {
            Content::Blank => return Some(Ok(BLANK.to_string())),
            Content::Unsupported(kind) => {
                return Some(Err(format!("This message was not sent: ommd accepts only text content blocks, but it contains '{kind}'.")));
            }
            Content::Text(_) => {}
        }
        let command = message.command()?;
        if self.args.disable_slash_commands {
            return print_disabled::answer(command).map(Ok);
        }
        if let Some(window) = usage::parse_slash(command) {
            return Some(Ok(usage::report(self.session, self.model, Some(window)).await));
        }
        if command.trim_end() == "/usage-credits" {
            return Some(Ok(usage::usage_credits_output(true)));
        }
        if let Some(answer) = print_local::answer(command, agent) {
            return Some(answer);
        }
        if let Some(outcome) = print_compact::run(command, agent, FORMAT, self.session_id, stats).await {
            if matches!(outcome, Err(CompactError::Interrupted)) {
                println!("{}", make_result(true, "error_during_execution", &CompactError::Interrupted.to_string()));
                exit(true);
            }
            return Some(Ok(outcome.unwrap_or_else(|e| e.to_string())));
        }
        let output = print_code_review::Output { format: FORMAT, session_id: self.session_id, make_result };
        let mut between = Between::begin();
        tokio::select! {
            review = print_code_review::run(command, agent, &output) => review,
            _ = between.interrupted() => exit(true),
        }
    }
}

fn by_user(error: &anyhow::Error) -> bool {
    let source = error.downcast_ref::<TurnInterrupted>().map(|e| &e.0);
    matches!(source, Some(InterruptSource::Person { .. } | InterruptSource::PermissionDenied { .. }))
}
