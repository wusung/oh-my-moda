//! 授權後的一條連線：選定對話，再逐則回覆（REQ-047、REQ-395）。

use super::{protocol, slash};
use anyhow::{bail, Context, Result};
use log::info;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::loop_::AgenticLoop;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_cli::remote_conversations::{greeting, Conversations, Slot};
use oh_my_moda_config::settings::Settings;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::Mutex as TokioMutex;

type SharedWriter = Arc<TokioMutex<OwnedWriteHalf>>;

/// 送出接管通知的期限；舊連線多半已經不通。
const NOTICE_TIMEOUT: Duration = Duration::from_secs(1);

/// 第一行是要求對話代號時，斷線後可以接回；否則對話隨連線結束而消失。
pub(super) async fn serve(
    mut reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    settings: Arc<Settings>,
    conversations: &Arc<Conversations>,
) -> Result<()> {
    // 串流 callback 與回覆迴圈共用；鎖只在寫入期間持有。
    let writer: SharedWriter = Arc::new(TokioMutex::new(writer));
    let Some(first) = next_line(&mut reader).await? else { return Ok(()) };
    let Some(code) = greeting::parse_request(&first) else {
        return serve_messages(Some(first), reader, &writer, settings, &Slot::empty()).await;
    };
    let lease = conversations.open(code).await;
    let answer = greeting::answer(lease.origin(), lease.code());
    writer.lock().await.write_all(answer.as_bytes()).await.context("writing to client")?;
    tokio::select! {
        result = serve_messages(None, reader, &writer, settings, lease.slot()) => return result,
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

/// 用戶端的下一行；斷線時為 `None`。
async fn next_line(reader: &mut BufReader<OwnedReadHalf>) -> Result<Option<String>> {
    let mut line = String::new();
    if reader.read_line(&mut line).await.context("reading from client")? == 0 {
        info!("Client disconnected");
        return Ok(None);
    }
    Ok(Some(line))
}

/// 每讀到一行輸入就送回一則回覆，直到用戶端斷線。`first` 是已經讀到的一行。
async fn serve_messages(
    mut first: Option<String>,
    mut reader: BufReader<OwnedReadHalf>,
    writer: &SharedWriter,
    settings: Arc<Settings>,
    slot: &Slot,
) -> Result<()> {
    let model = Arc::new(oh_my_moda_agent::model_access::moda(&settings));

    // 遠端會話沒有任何工具（REQ-047 FR-047-05）。
    let tools: HashMap<String, Arc<dyn oh_my_moda_agent::tool::Tool>> = HashMap::new();
    let mut agentic_loop = AgenticLoop::new(model.clone(), tools, settings.clone());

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
            None => match next_line(&mut reader).await? {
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
            }
            reply
        } else {
            lock(&agent).inject_history(&mut agentic_loop);
            let recorder = slot.recorder();
            recorder.begin_turn(&[input.to_string()]);
            // 回覆文字已由 callback 送出。
            let reply = stream_reply(&mut agentic_loop, input, writer).await;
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

fn lock(agent: &Mutex<Agent>) -> MutexGuard<'_, Agent> {
    agent.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn run_slash(handler: &SlashCommandHandler, input: &str) -> Result<String> {
    if let Some(message) = slash::refusal(input) {
        bail!(message);
    }
    handler.handle_command(input).await.map_err(|e| anyhow::anyhow!("{e}"))
}

async fn stream_reply(agentic_loop: &mut AgenticLoop, input: &str, writer: &SharedWriter) -> Result<()> {
    agentic_loop
        .run_streaming(input.to_string(), None, |chunk| {
            let writer = writer.clone();
            Box::pin(async move {
                // `\0` 開頭的是工具結果的內部格式，不是回覆文字。
                if !chunk.starts_with('\0') {
                    // 用戶端已斷線時，回覆結束的寫入或下一次讀取會結束連線。
                    let _ = protocol::write_text(&mut *writer.lock().await, &chunk).await;
                }
            })
        })
        .await?;
    Ok(())
}
