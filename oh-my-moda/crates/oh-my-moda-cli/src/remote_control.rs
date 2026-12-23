use std::net::SocketAddr;
use std::path::PathBuf;
use std::io::Write as IoWrite;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use anyhow::{bail, Context, Result};
use log::{error, info};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::loop_::AgenticLoop;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_config::settings::{Settings, DEFAULT_MODEL_ENDPOINT};
use oh_my_moda_model::moda::ModaModel;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::Mutex as TokioMutex;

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
//   then agent-mediated interaction until either side disconnects.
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

/// Handle a single connection: authenticate first, then interact with agent.
async fn handle_connection(
    socket: TcpStream,
    authorized_keys: Vec<String>,
    session_name: String,
) -> Result<()> {
    let (reader, writer) = socket.into_split();
    let writer = Arc::new(TokioMutex::new(writer));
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
        let mut locked_writer = writer.lock().await;
        locked_writer.write_all(b"UNAUTHORIZED\n").await?;
        return Ok(());
    }
    let mut locked_writer = writer.lock().await;
    locked_writer.write_all(format!("OK {}\n", session_name).as_bytes()).await?;
    // --- Authenticated: agent interaction loop ---
    // Load settings and create agent for this connection
    let report = oh_my_moda_config::settings::Settings::load_with_report(false);
    for line in report.warning_lines_once().into_iter().chain(oh_my_moda_config::path_rules::advice::startup_warnings()) {
        eprintln!("{line}");
    }
    let settings = Arc::new(report.settings);
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key).with_default_model(settings.resolved_model()));

    // Create tools map (empty for now, tools are loaded via Agent)
    let tools: HashMap<String, Arc<dyn oh_my_moda_agent::tool::Tool>> = HashMap::new();
    let mut agentic_loop = AgenticLoop::new(model.clone(), tools, settings.clone());

    // Create slash command handler - it expects a temporary agent
    let temp_agent = Agent::new(model.clone(), settings.clone());
    let slash_handler = SlashCommandHandler::new(
        model.as_ref(),
        (*settings.as_ref()).clone(),
        temp_agent.subagent_manager.clone(),
        Arc::new(Mutex::new(temp_agent)),
        None,
    );

    // Interaction loop
    loop {
        // Read input from client
        let mut input = String::new();
        match reader.read_line(&mut input).await {
            Ok(0) => {
                // Client disconnected
                info!("Client disconnected");
                break;
            }
            Ok(_) => {
                // Process input
                let input = input.trim();
                if input.is_empty() {
                    continue;
                }

                let slash_handler_clone = slash_handler.clone();

                let response = if input.starts_with('/') {
                    // Handle slash command
                    match slash_handler_clone.handle_command(input).await {
                        Ok(output) => output,
                        Err(e) => format!("Error: {}", e),
                    }
                } else {
                    // Handle regular input with agentic loop with streaming
                    match agentic_loop.run_streaming(input.to_string(), None, |chunk| {
                        let writer = writer.clone();
                        Box::pin(async move {
                            // Send chunk to client immediately
                            let mut locked_writer = writer.lock().await;
                            let _ = locked_writer.write_all(chunk.as_bytes()).await;
                            let _ = locked_writer.write_all(b"\n").await;
                            let _ = locked_writer.flush().await;
                        })
                    }).await {
                        Ok(_) => {
                            // Return empty string since we've already streamed the output
                            String::new()
                        }
                        Err(e) => format!("Error: {}", e),
                    }
                };

                // For non-streaming responses (slash commands), send the response
                if !input.starts_with('/') && !response.is_empty() {
                    // This shouldn't happen with our streaming implementation, but just in case
                    let mut locked_writer = writer.lock().await;
                    if let Err(e) = locked_writer.write_all(response.as_bytes()).await {
                        error!("Failed to write response: {}", e);
                        break;
                    }
                    if let Err(e) = locked_writer.write_all(b"\n").await {
                        error!("Failed to write newline: {}", e);
                        break;
                    }
                    if let Err(e) = locked_writer.flush().await {
                        error!("Failed to flush writer: {}", e);
                        break;
                    }
                }
            }
            Err(e) => {
                error!("Error reading from client: {}", e);
                break;
            }
        }
    }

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
    /// `one_shot` (`--print`) the client sends only `initial`, closes its write
    /// side, prints everything the server streams back until the server closes
    /// the connection, and returns without reading stdin.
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

        if one_shot {
            if let Some(input) = initial.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                writer.write_all(format!("{input}\n").as_bytes()).await?;
                writer.flush().await?;
            }
            writer.shutdown().await?;
            return relay_until_eof(&mut reader).await;
        }

        if let Some(input) = initial {
            if !exchange(&mut writer, &mut reader, input.trim()).await? {
                return Ok(());
            }
        }
        let mut stdin = BufReader::new(tokio::io::stdin());
        let mut line = String::new();
        loop {
            line.clear();
            if stdin.read_line(&mut line).await? == 0 {
                break; // stdin EOF
            }
            if !exchange(&mut writer, &mut reader, line.trim()).await? {
                break;
            }
        }
        Ok(())
    }
}

/// Send one input line and print one response line. Returns `false` when the
/// session ended (server disconnected; NFR-208-04).
async fn exchange<R, W>(writer: &mut W, reader: &mut R, input: &str) -> Result<bool>
where
    R: tokio::io::AsyncBufRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    if input.is_empty() {
        return Ok(true);
    }
    writer.write_all(format!("{input}\n").as_bytes()).await?;
    writer.flush().await?;
    let mut buf = String::new();
    if reader.read_line(&mut buf).await? == 0 {
        eprintln!("Remote control server disconnected");
        return Ok(false);
    }
    println!("{}", buf.trim_end());
    std::io::stdout().flush()?;
    Ok(true)
}

/// Print every line the server sends until it closes the connection.
async fn relay_until_eof<R: tokio::io::AsyncBufRead + Unpin>(reader: &mut R) -> Result<()> {
    let mut buf = String::new();
    loop {
        buf.clear();
        if reader.read_line(&mut buf).await? == 0 {
            return Ok(());
        }
        println!("{}", buf.trim_end());
        std::io::stdout().flush()?;
    }
}
