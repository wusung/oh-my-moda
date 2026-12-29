use oh_my_moda_config::path_rules::advice::startup_warnings;
use oh_my_moda_config::settings::layer_merge::project_allow; // D-114
use std::net::SocketAddr;
use std::path::PathBuf;
use std::io::Write as IoWrite;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use anyhow::{bail, Context, Result};
use log::{error, info};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::history::HistoryRecorder;
use oh_my_moda_agent::loop_::AgenticLoop;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_config::settings::{Settings, DEFAULT_MODEL_ENDPOINT};
use oh_my_moda_model::moda::ModaModel;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tokio::sync::Mutex as TokioMutex;

mod protocol;
mod slash;
use protocol::Frame;

/// Load authorized remote-control keys.
///
// Sources (in priority order):
//   1. `OMMD_REMOTE_KEYS` environment variable (legacy `OMD_REMOTE_KEYS` honored with a warning), comma-separated
//   2. `~/.config/ommd/remote-authorized-keys`, one key per line (`#` comments allowed)
//
// Returns an empty vec when no keys are configured; callers must treat that
// as "fail closed" (refuse to serve), never as "allow everyone".
pub fn load_authorized_keys() -> Vec<String> {
    if let Some(v) = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_KEYS") {
        let keys: Vec<String> = v
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !keys.is_empty() {
            return keys;
        }
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        let path = home.join(".config").join("ommd").join("remote-authorized-keys");
        if let Ok(content) = std::fs::read_to_string(&path) {
            return content
                .lines()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|s| s.to_string())
                .collect();
        }
    }
    Vec::new()
}

/// Remote control server. Speaks a minimal line-based protocol:
//   client -> `AUTH <key>\n`
//   server -> `OK <session_name>\n` or `UNAUTHORIZED\n` (then closes)
//   then each input line gets one reply (format: `protocol`) until either side disconnects.
pub struct RemoteControlServer {
    listener: TcpListener,
    authorized_keys: Vec<String>,
    session_name: String,
}

impl RemoteControlServer {
    pub async fn new(
        bind_addr: SocketAddr,
        authorized_keys: Vec<String>,
        session_name: String,
    ) -> Result<Self> {
        anyhow::ensure!(
            !authorized_keys.is_empty(),
            "refusing to start: no authorized keys configured"
        );
        let listener = TcpListener::bind(bind_addr)
            .await
            .with_context(|| format!("Failed to bind to {}", bind_addr))?;
        info!("Remote control server listening on {}", bind_addr);
        Ok(Self {
            listener,
            authorized_keys,
            session_name,
        })
    }

    pub async fn run(&self) -> Result<()> {
        loop {
            let (socket, addr) = self.listener.accept().await?;
            info!("New connection from {}", addr);

            let authorized_keys = self.authorized_keys.clone();
            let session_name = self.session_name.clone();

            tokio::spawn(async move {
                if let Err(e) = handle_connection(socket, authorized_keys, session_name).await {
                    error!("Error handling connection: {}", e);
                }
            });
        }
    }
}

type SharedWriter = Arc<TokioMutex<OwnedWriteHalf>>;

/// Handle a single connection: authenticate first, then interact with agent.
async fn handle_connection(
    socket: TcpStream,
    authorized_keys: Vec<String>,
    session_name: String,
) -> Result<()> {
    let (reader, mut writer) = socket.into_split();
    let mut reader = BufReader::new(reader);

    // --- Authentication handshake ---
    let mut line = String::new();
    let n = reader.read_line(&mut line).await?;
    if n == 0 {
        return Ok(()); // peer closed before auth
    }
    let key = line
        .trim()
        .strip_prefix("AUTH ")
        .map(|s| s.trim().to_string());
    let authorized = match key {
        Some(ref k) => authorized_keys.iter().any(|allowed| allowed == k),
        None => false,
    };
    if !authorized {
        writer.write_all(b"UNAUTHORIZED\n").await?;
        return Ok(());
    }
    writer.write_all(format!("OK {}\n", session_name).as_bytes()).await?;
    // --- Authenticated: agent interaction loop ---
    // Load settings and create agent for this connection
    let report = oh_my_moda_config::settings::Settings::load_with_report(false);
    let mut warnings = [report.warning_lines_once(), project_allow::ignored_lines_once(), startup_warnings()].concat();
    warnings.extend(crate::setup::sandbox_notice::once(report.settings.sandbox.enabled)); // D-229：啟動後才啟用沙箱
    for line in warnings {
        eprintln!("{line}");
    }
    serve_session(reader, writer, Arc::new(report.settings)).await
}

/// 每讀到一行輸入就送回一則回覆，直到用戶端斷線。
async fn serve_session(mut reader: BufReader<OwnedReadHalf>, writer: OwnedWriteHalf, settings: Arc<Settings>) -> Result<()> {
    // 串流 callback 與本迴圈共用；鎖只在寫入期間持有。
    let writer: SharedWriter = Arc::new(TokioMutex::new(writer));
    let model = Arc::new(oh_my_moda_agent::model_access::moda(&settings));

    // 遠端會話沒有任何工具（REQ-047 FR-047-05）。
    let tools: HashMap<String, Arc<dyn oh_my_moda_agent::tool::Tool>> = HashMap::new();
    let mut agentic_loop = AgenticLoop::new(model.clone(), tools, settings.clone());

    // Create slash command handler - it expects a temporary agent
    let mut temp_agent = Agent::new(model.clone(), settings.clone());
    // 這條連線的對話，只存在記憶體，連線結束即丟棄（REQ-395 FR-395-01）。
    temp_agent.history_recorder = Some(HistoryRecorder::in_memory());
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
        let mut input = String::new();
        if reader.read_line(&mut input).await.context("reading from client")? == 0 {
            info!("Client disconnected");
            return Ok(());
        }
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        let result = if input.starts_with('/') {
            let reply = run_slash(&slash_handler, input).await;
            if reply.is_ok() && slash::starts_new_conversation(input) {
                lock(&agent).history_recorder = Some(HistoryRecorder::in_memory());
            }
            reply
        } else {
            lock(&agent).inject_history(&mut agentic_loop);
            // 回覆文字已由 callback 送出。
            stream_reply(&mut agentic_loop, input, &writer).await.map(|()| String::new())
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

/// TCP connect timeout for `--remote-control-client` (NFR-208-01).
const CLIENT_CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Remote control client (REQ-208).
pub struct RemoteControlClient {
    server_addr: String,
}

impl RemoteControlClient {
    pub fn new(server_addr: String) -> Self {
        Self { server_addr }
    }

    /// Connect to the server, authenticate, and interact with the session.
    ///
    /// The client key is read from the `OMMD_REMOTE_KEY` environment variable
    /// (legacy `OMD_REMOTE_KEY` honored with a warning). If it is not set an
    /// empty key is sent, so the attempt still proceeds and the server rejects
    /// it (AC-208-03).
    ///
    /// `initial` (the positional prompt) is sent as the first input. With
    /// `one_shot` (`--print`) the client sends only `initial`, prints the
    /// complete reply and returns without reading stdin; an error reply or a
    /// connection lost before the end of the reply is an error.
    pub async fn connect(&self, initial: Option<String>, one_shot: bool) -> Result<()> {
        let key_env = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_KEY");
        let key_missing = key_env.as_deref().map_or(true, str::is_empty);
        let key = key_env.unwrap_or_default();

        let stream = tokio::time::timeout(CLIENT_CONNECT_TIMEOUT, TcpStream::connect(&self.server_addr))
            .await
            .map_err(|_| anyhow::anyhow!("Failed to connect to {}: timed out after {}s", self.server_addr, CLIENT_CONNECT_TIMEOUT.as_secs()))?
            .with_context(|| format!("Failed to connect to {}", self.server_addr))?;
        let (read_half, mut writer) = stream.into_split();
        let mut reader = BufReader::new(read_half);
        writer.write_all(format!("AUTH {}\n", key).as_bytes()).await?;

        let mut response = String::new();
        reader.read_line(&mut response).await?;
        let response = response.trim().to_string();
        if response.is_empty() {
            bail!("authentication failed: {} closed the connection during the handshake", self.server_addr);
        }
        if response != "OK" && !response.starts_with("OK ") {
            let hint = if key_missing { " (OMMD_REMOTE_KEY is not set)" } else { "" };
            bail!("authentication failed: server rejected the key ({}){}", response, hint);
        }
        println!("Connected to remote control session: {}", response.trim_start_matches("OK").trim());
        let _ = std::io::stdout().flush();

        // 協議以行為單位：多行 prompt 逐行送出，每行各有一則回覆。
        for input in initial.iter().flat_map(|p| p.lines()) {
            match exchange(&mut writer, &mut reader, input.trim()).await? {
                Reply::Error if one_shot => bail!("the server replied with an error"),
                Reply::Disconnected if one_shot => bail!("{} disconnected before the reply was complete", self.server_addr),
                Reply::Disconnected => return Ok(()),
                Reply::Done | Reply::Error => {}
            }
        }
        if one_shot {
            return Ok(());
        }
        let mut stdin = BufReader::new(tokio::io::stdin());
        let mut line = String::new();
        loop {
            line.clear();
            if stdin.read_line(&mut line).await? == 0 {
                break; // stdin EOF
            }
            if exchange(&mut writer, &mut reader, line.trim()).await? == Reply::Disconnected {
                break;
            }
        }
        Ok(())
    }
}

/// How one exchange with the server ended.
#[derive(Debug, PartialEq, Eq)]
enum Reply {
    Done,
    Error,
    Disconnected,
}

/// Send one input line and print the whole reply. A lost connection is
/// reported on stderr (NFR-208-04).
async fn exchange<R, W>(writer: &mut W, reader: &mut R, input: &str) -> Result<Reply>
where
    R: tokio::io::AsyncBufRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    if input.is_empty() {
        return Ok(Reply::Done);
    }
    let sent = writer.write_all(format!("{input}\n").as_bytes()).await;
    let mut connected = sent.is_ok() && writer.flush().await.is_ok();
    while connected {
        // 連線被重設（例如伺服器行程結束）與正常關閉同樣視為斷線。
        match protocol::read_frame(reader).await.unwrap_or(Frame::Disconnected) {
            Frame::Text(line) => {
                println!("{line}");
                std::io::stdout().flush()?;
            }
            Frame::End { ok } => return Ok(if ok { Reply::Done } else { Reply::Error }),
            Frame::Disconnected => connected = false,
        }
    }
    eprintln!("Remote control server disconnected");
    Ok(Reply::Disconnected)
}
