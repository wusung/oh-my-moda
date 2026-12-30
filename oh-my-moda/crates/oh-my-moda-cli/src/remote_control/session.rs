//! 授權後的一條連線：選定對話，再逐則回覆（REQ-047、REQ-395）。

use super::approver::HostApprover;
use super::host_tools::HostTools;
use super::input::Input;
use super::{protocol, slash};
use anyhow::{bail, Context, Result};
use log::info;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::loop_::AgenticLoop;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::tool::output_limit::{self, store::ToolResults, OutputContext};
use oh_my_moda_cli::remote_console::Session;
use oh_my_moda_cli::remote_conversations::{greeting, Conversations, Slot};
use crate::interactive::submission::{Origin, Submission};
use oh_my_moda_config::settings::Settings;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::Mutex as TokioMutex;
use uuid::Uuid;

pub(super) type SharedWriter = Arc<TokioMutex<OwnedWriteHalf>>;
type Lines = Input<BufReader<OwnedReadHalf>>;

/// 這條連線在伺服器端的工具與核准者。
pub(super) struct Host {
    /// `None`：伺服器沒有終端機，沒有人能核准，工具一律不提供（FR-047-08）。
    pub session: Option<Arc<Session>>,
    pub tools: Arc<HostTools>,
}

/// 送出接管通知的期限；舊連線多半已經不通。
const NOTICE_TIMEOUT: Duration = Duration::from_secs(1);

/// 第一行是要求對話代號時，斷線後可以接回；否則對話隨連線結束而消失。
pub(super) async fn serve(
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    settings: Arc<Settings>,
    conversations: &Arc<Conversations>,
    host: &Host,
) -> Result<()> {
    let mut lines = Input::new(reader);
    // 串流 callback 與回覆迴圈共用；鎖只在寫入期間持有。
    let writer: SharedWriter = Arc::new(TokioMutex::new(writer));
    let Some(first) = lines.next().await? else { return Ok(()) };
    let Some(code) = greeting::parse_request(&first) else {
        return serve_messages(Some(first), &mut lines, &writer, settings, &Slot::empty(), host).await;
    };
    let lease = conversations.open(code).await;
    let answer = greeting::answer(lease.origin(), lease.code());
    writer.lock().await.write_all(answer.as_bytes()).await.context("writing to client")?;
    tokio::select! {
        result = serve_messages(None, &mut lines, &writer, settings, lease.slot(), host) => return result,
        () = lease.taken_over() => {}
    }
    // 進行中的回合已隨 future 丟棄；補齊紀錄之後才放手，新連線才看得到完整的對話。
    lease.slot().recorder().finish_interrupted();
    drop(lease);
    info!("Conversation taken over by a new connection");
    let notice = async { protocol::write_taken_over(&mut *writer.lock().await).await };
    let _ = tokio::time::timeout(NOTICE_TIMEOUT, notice).await;
    Ok(())
}

/// 每讀到一行輸入就送回一則回覆，直到用戶端斷線。`first` 是已經讀到的一行。
async fn serve_messages(
    mut first: Option<String>,
    lines: &mut Lines,
    writer: &SharedWriter,
    settings: Arc<Settings>,
    slot: &Slot,
    host: &Host,
) -> Result<()> {
    let model = Arc::new(oh_my_moda_agent::model_access::moda(&settings));
    let approver = Arc::new(HostApprover::new(host.session.clone(), Arc::clone(writer)));
    let session_id = uuid::Uuid::new_v4().to_string();
    let new_loop = || {
        // 工具在每則訊息之前決定，預設沒有（REQ-047 FR-047-05、FR-047-10）。
        let mut agentic_loop = AgenticLoop::new(model.clone(), HashMap::new(), settings.clone());
        agentic_loop.set_session_id(session_id.clone());
        agentic_loop.render_tool_events = false; // 伺服器的終端機只顯示控制台
        agentic_loop.local_approver = Some(approver.clone());
        agentic_loop
    };
    let mut agentic_loop = new_loop();
    let mut toolbox = None;
    let output = OutputContext { settings: settings.clone(), results: Arc::new(ToolResults::private()) };

    // Create slash command handler - it expects a temporary agent
    let mut temp_agent = Agent::new(model.clone(), settings.clone());
    // 對話只存在記憶體（REQ-395 FR-395-01）。
    temp_agent.history_recorder = Some(slot.recorder());
    let subagent_manager = temp_agent.subagent_manager.clone();
    let agent = Arc::new(Mutex::new(temp_agent));
    let slash_handler = SlashCommandHandler::new(
        model.as_ref(),
        (*settings.as_ref()).clone(),
        subagent_manager,
        agent.clone(),
        None,
    );

    loop {
        let input = match first.take() {
            Some(line) => line,
            None => match lines.next().await? {
                Some(line) => line,
                None => return Ok(()),
            },
        };
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        let result = if input.starts_with('/') {
            let reply = run_slash(&slash_handler, input).await;
            if reply.is_ok() && slash::starts_new_conversation(input) {
                slot.clear();
                lock(&agent).history_recorder = Some(slot.recorder());
                if let Some(session) = &host.session {
                    session.new_conversation();
                }
            }
            reply
        } else {
            let allowed = host.session.as_deref().filter(|session| session.allowed());
            match allowed {
                Some(_) => toolbox.get_or_insert_with(|| host.tools.toolbox(model.clone(), &settings)).give_to(&mut agentic_loop),
                None => agentic_loop.tools.clear(),
            }
            // SA-346：在 approver.begin 之前執行 UserPromptSubmit hook。
            if check_and_maybe_block(input, &agent, &writer, &session_id).await? {
                continue;
            }
            lock(&agent).inject_history(&mut agentic_loop);
            lock(&agent).inject_history(&mut agentic_loop);
            let recorder = slot.recorder();
            recorder.begin_turn(&[input.to_string()]);
            // 回覆文字已由 callback 送出。
            let turn = stream_reply(&mut agentic_loop, input, writer, &approver);
            let reply = match watch_turn(output_limit::scope(output.clone(), turn), lines, allowed).await {
                TurnEnd::Replied(reply) => reply,
                // 以下兩種情況，回合的 future 已丟棄：執行中的命令已停止，等待中的請求已取消。補齊紀錄。
                TurnEnd::Disconnected => {
                    recorder.finish_interrupted();
                    return Ok(());
                }
                TurnEnd::TurnedOff => {
                    recorder.finish_interrupted();
                    agentic_loop = new_loop(); // 不沿用中止的回合留下的狀態
                    Err(anyhow::anyhow!("the user at the host turned tools off, so this reply was stopped."))
                }
            };
            recorder.discard_turn(); // 回合已結束，之後被接管時不需要補齊
            reply.map(|()| String::new())
        };
        let ok = result.is_ok();
        let text = result.unwrap_or_else(|e| format!("Error: {e}"));
        let mut writer = writer.lock().await;
        protocol::write_text(&mut *writer, &text).await.context("writing to client")?;
        protocol::write_end(&mut *writer, ok).await.context("writing to client")?;
    }
}

/// SA-346：在 approver.begin 之前執行 UserPromptSubmit hook。
/// 被擋下時寫回用戶端並回傳 true（呼叫端應 continue）；否則把 hook 附上的內容暫存到 agent 並回傳 false。
async fn check_and_maybe_block(
    input: &str,
    agent: &Arc<Mutex<Agent>>,
    writer: &SharedWriter,
    session_id: &str,
) -> Result<bool> {
    let session = Uuid::parse_str(session_id).ok();
    let mut sub = Submission {
        earlier: Vec::new(),
        contexts: Vec::new(),
        origin: Origin::Typed,
    };
    if crate::interactive::submission::check(input, input, &mut sub, agent, session).await.is_err() {
        // 被擋下或中斷：把完整訊息當作回覆送回用戶端（成功），不呼叫 begin_turn。
        let mut w = writer.lock().await;
        protocol::write_text(&mut *w, &format!("UserPromptSubmit operation blocked by hook: input refused.")).await.context("writing to client")?;
        protocol::write_end(&mut *w, true).await.context("writing to client")?;
        return Ok(true);
    }
    lock(agent).hold_prompt_contexts(std::mem::take(&mut sub.contexts));
    Ok(false)
}


/// 一個回合如何結束。
enum TurnEnd {
    Replied(Result<()>),
    Disconnected,
    /// 本機使用者關閉了工具。
    TurnedOff,
}

/// 執行一個回合。工具開放時，用戶端斷線或本機使用者關閉工具都會丟棄 `turn`；
/// 工具未開放時照舊完成回覆，只關閉寫入端的用戶端仍收得到。
async fn watch_turn(turn: impl Future<Output = Result<()>>, lines: &mut Lines, allowed: Option<&Session>) -> TurnEnd {
    let Some(session) = allowed else { return TurnEnd::Replied(turn.await) };
    tokio::select! {
        biased;
        () = session.turned_off() => TurnEnd::TurnedOff,
        () = lines.closed() => TurnEnd::Disconnected,
        reply = turn => TurnEnd::Replied(reply),
    }
}

fn lock(agent: &Mutex<Agent>) -> MutexGuard<'_, Agent> {
    agent.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn run_slash(handler: &SlashCommandHandler, input: &str) -> Result<String> {
    if let Some(message) = slash::refusal(input) {
        bail!(message);
    }
    handler.handle_command(input).await.map_err(|e| anyhow::anyhow!("{e}"))
}

async fn stream_reply(agentic_loop: &mut AgenticLoop, input: &str, writer: &SharedWriter, approver: &HostApprover) -> Result<()> {
    // 沒有工具而模型仍要求工具時，說明一次如何開放（FR-047-08）。
    let explain = AtomicBool::new(agentic_loop.tools.is_empty());
    agentic_loop
        .run_streaming(input.to_string(), None, |chunk| {
            let writer = writer.clone();
            // `\0` 開頭的是工具結果的內部格式，不是回覆文字。
            let text = if !chunk.starts_with('\0') {
                Some(chunk)
            } else if explain.swap(false, Ordering::Relaxed) {
                Some(approver.how_to_enable().to_string())
            } else {
                None
            };
            Box::pin(async move {
                if let Some(text) = text {
                    // 用戶端已斷線時，回覆結束的寫入或下一次讀取會結束連線。
                    let _ = protocol::write_text(&mut *writer.lock().await, &text).await;
                }
            })
        })
        .await?;
    Ok(())
}
