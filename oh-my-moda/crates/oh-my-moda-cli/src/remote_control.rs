use oh_my_moda_config::path_rules::advice::startup_warnings;
use oh_my_moda_config::settings::layer_merge::project_allow; // D-114
use std::net::SocketAddr;
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use anyhow::{Context, Result};
use log::{error, info};
use oh_my_moda_cli::remote_console::{terminal, Console};
use oh_my_moda_cli::remote_conversations::Conversations;
use std::sync::Arc;
use std::time::Duration;

mod approver;
mod client;
mod host_tools;
mod input;
mod keepalive;
mod prompt_gate;
mod protocol;
mod session;
mod slash;
pub use client::RemoteControlClient;
pub use host_tools::HostTools;

/// 多久清除一次過期的對話。
const SWEEP_EVERY: Duration = Duration::from_secs(60);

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
//   client may ask for a conversation code first (format: `remote_conversations::greeting`)
//   then each input line gets one reply (format: `protocol`) until either side disconnects.
pub struct RemoteControlServer {
    listener: TcpListener,
    authorized_keys: Vec<String>,
    session_name: String,
    conversations: Arc<Conversations>,
    host_tools: Arc<HostTools>,
}

impl RemoteControlServer {
    pub async fn new(
        bind_addr: SocketAddr,
        authorized_keys: Vec<String>,
        session_name: String,
        host_tools: HostTools,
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
            conversations: Arc::default(),
            host_tools: Arc::new(host_tools),
        })
    }

    pub async fn run(&self) -> Result<()> {
        let console = terminal::start();
        let mut sweep = tokio::time::interval(SWEEP_EVERY);
        loop {
            let (socket, addr) = tokio::select! {
                accepted = self.listener.accept() => accepted?,
                _ = sweep.tick() => {
                    self.conversations.sweep();
                    continue;
                }
            };
            keepalive::enable(&socket);
            info!("New connection from {}", addr);

            let authorized_keys = self.authorized_keys.clone();
            let session_name = self.session_name.clone();
            let conversations = Arc::clone(&self.conversations);
            let (console, host_tools) = (console.clone(), Arc::clone(&self.host_tools));

            tokio::spawn(async move {
                if let Err(e) = handle_connection(socket, addr, authorized_keys, session_name, &conversations, console, host_tools).await {
                    error!("Error handling connection: {}", e);
                }
            });
        }
    }
}

/// Handle a single connection: authenticate first, then interact with agent.
async fn handle_connection(
    socket: TcpStream,
    peer: SocketAddr,
    authorized_keys: Vec<String>,
    session_name: String,
    conversations: &Arc<Conversations>,
    console: Option<Arc<Console>>,
    host_tools: Arc<HostTools>,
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
    let report = host_tools.load();
    let mut warnings = [report.warning_lines_once(), project_allow::ignored_lines_once(), startup_warnings()].concat();
    warnings.extend(crate::setup::sandbox_notice::once(report.settings.sandbox.enabled)); // D-229：啟動後才啟用沙箱
    for line in warnings {
        eprintln!("{line}");
    }
    let host = session::Host { session: console.map(|console| Arc::new(console.connect(&peer.to_string()))), tools: host_tools };
    session::serve(reader, writer, Arc::new(report.settings), conversations, &host).await
}
