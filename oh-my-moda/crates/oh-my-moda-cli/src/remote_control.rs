use std::net::SocketAddr;
use std::path::PathBuf;
use std::io::Write as IoWrite;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use anyhow::{bail, Context, Result};
use log::{error, info};

/// Load authorized remote-control keys.
///
/// Sources (in priority order):
///   1. `OMD_REMOTE_KEYS` environment variable, comma-separated
///   2. `~/.config/ommd/remote-authorized-keys`, one key per line (`#` comments allowed)
///
/// Returns an empty vec when no keys are configured; callers must treat that
/// as "fail closed" (refuse to serve), never as "allow everyone".
pub fn load_authorized_keys() -> Vec<String> {
    if let Ok(v) = std::env::var("OMD_REMOTE_KEYS") {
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
///   client -> `AUTH <key>\n`
///   server -> `OK <session_name>\n` or `UNAUTHORIZED\n` (then closes)
///   then bidirectional echo of raw bytes until either side disconnects.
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

/// Handle a single connection: authenticate first, then echo.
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
    writer
        .write_all(format!("OK {}\n", session_name).as_bytes())
        .await?;

    // --- Authenticated: echo loop ---
    let mut buf = [0u8; 4096];
    loop {
        let n = reader.read(&mut buf).await?;
        if n == 0 {
            info!("Connection closed");
            break;
        }
        writer.write_all(&buf[..n]).await?;
    }

    Ok(())
}

/// Remote control client.
pub struct RemoteControlClient {
    server_addr: String,
}

impl RemoteControlClient {
    pub fn new(server_addr: String) -> Self {
        Self { server_addr }
    }

    /// Connect to the server, authenticate, and echo stdin/stdout.
    ///
    /// The client key is read from the `OMD_REMOTE_KEY` environment variable.
    pub async fn connect(&self) -> Result<()> {
        let key = std::env::var("OMD_REMOTE_KEY")
            .context("OMD_REMOTE_KEY is not set; cannot authenticate to remote control server")?;

        let stream = TcpStream::connect(&self.server_addr)
            .await
            .with_context(|| format!("Failed to connect to {}", self.server_addr))?;
        let (read_half, mut writer) = stream.into_split();
        let mut reader = BufReader::new(read_half);
        writer
            .write_all(format!("AUTH {}\n", key).as_bytes())
            .await?;

        let mut response = String::new();
        reader.read_line(&mut response).await?;
        let response = response.trim().to_string();
        if !response.starts_with("OK") {
            bail!("server rejected authorization: {}", response);
        }
        // Keep stdout in sync for piped usage.
        let _ = std::io::stdout().flush();
        println!("Connected to remote control session: {}", response.trim_start_matches("OK "));

        let mut stdin = BufReader::new(tokio::io::stdin());
        let mut line = String::new();
        let mut stdout = tokio::io::stdout();
        loop {
            line.clear();
            let n = stdin.read_line(&mut line).await?;
            if n == 0 {
                break; // stdin EOF
            }
            writer.write_all(line.as_bytes()).await?;
            let mut buf = [0u8; 4096];
            let n = reader.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            stdout.write_all(&buf[..n]).await?;
            stdout.flush().await?;
        }

        Ok(())
    }
}
