use crate::events::McpEventSink;
use crate::reader::{self, Pending, Reply};
use crate::stderr_tail::StderrTail;
use anyhow::{anyhow, bail, Result};
use oh_my_moda_config::mcp::McpServerEntry;
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::{oneshot, Mutex};
use tokio::task::JoinHandle;

/// One spawned stdio MCP server speaking newline-delimited JSON-RPC 2.0.
///
/// A background reader task owns the server's stdout: responses are matched
/// to their request by `id`; server-to-client requests get a minimal reply
/// (`ping` → `{}`, anything else → method-not-found) so the server never
/// blocks on us; notifications go to the event sink when event subscriptions
/// are enabled (SA-267) and are dropped otherwise.
pub(crate) struct StdioConnection {
    server: String,
    child: Mutex<Child>,
    stdin: Arc<Mutex<ChildStdin>>,
    pending: Arc<std::sync::Mutex<Pending>>,
    next_id: AtomicU64,
    closed: AtomicBool,
    stderr: StderrTail,
    reader: JoinHandle<()>,
}

impl Drop for StdioConnection {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl StdioConnection {
    /// Spawn the server process. The child is killed when the connection is
    /// dropped (`kill_on_drop`), and its stderr is captured, never inherited.
    pub(crate) fn spawn(server: &str, entry: &McpServerEntry, sink: Option<McpEventSink>) -> Result<Self> {
        let command = entry
            .command
            .as_deref()
            .ok_or_else(|| anyhow!("MCP server '{}' has no 'command' to spawn", server))?;
        let mut child = Command::new(command)
            .args(&entry.args)
            .envs(&entry.env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| {
                anyhow!("failed to start MCP server '{}' (command '{}'): {}", server, command, e)
            })?;
        let stdin = child.stdin.take().ok_or_else(|| anyhow!("MCP server '{}': no stdin", server))?;
        let stdout = child.stdout.take().ok_or_else(|| anyhow!("MCP server '{}': no stdout", server))?;
        let stderr = match child.stderr.take() {
            Some(err) => StderrTail::capture(err),
            None => StderrTail::default(),
        };
        let stdin = Arc::new(Mutex::new(stdin));
        let pending = Arc::new(std::sync::Mutex::new(Pending::default()));
        let reader = tokio::spawn(reader::run(server.to_string(), stdout, stdin.clone(), pending.clone(), sink));
        Ok(Self {
            server: server.to_string(),
            child: Mutex::new(child),
            stdin,
            pending,
            next_id: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            stderr,
            reader,
        })
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// Send a JSON-RPC request and wait (bounded by `timeout`) for its result.
    /// `timeout_var` names the environment variable that overrides the limit.
    pub(crate) async fn request(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        timeout_var: &str,
    ) -> Result<Value> {
        if self.is_closed() {
            bail!("MCP server '{}' is not running (its process exited earlier); cannot send '{}'", self.server, method);
        }
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let outcome = tokio::time::timeout(timeout, self.exchange(id, &msg)).await;
        self.pending.lock().unwrap().waiters.remove(&id);
        match outcome {
            Ok(Ok(Ok(result))) => Ok(result),
            Ok(Ok(Err(rpc_error))) => Err(self.rpc_error(method, &rpc_error)),
            Ok(Err(io_error)) => Err(self.exited(method, io_error).await),
            Err(_) => bail!(
                "MCP server '{}' timed out after {} ms waiting for '{}' (override with {} in milliseconds)",
                self.server,
                timeout.as_millis(),
                method,
                timeout_var
            ),
        }
    }

    /// Send a JSON-RPC notification (no response expected).
    pub(crate) async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        let mut msg = json!({"jsonrpc": "2.0", "method": method});
        if let Some(p) = params {
            msg["params"] = p;
        }
        let written = write_line(&self.stdin, &msg).await;
        match written {
            Ok(()) => Ok(()),
            Err(e) => Err(self.exited(method, e).await),
        }
    }

    /// Register a waiter for `id`, write the request and wait for the reader
    /// task to deliver the matching response. Outer error: transport failure
    /// (EOF／broken pipe). Inner error: the JSON-RPC `error` object.
    async fn exchange(&self, id: u64, msg: &Value) -> std::io::Result<Reply> {
        let (tx, rx) = oneshot::channel();
        {
            let mut pending = self.pending.lock().unwrap();
            if pending.eof {
                return Err(stdout_closed());
            }
            pending.waiters.insert(id, tx);
        }
        write_line(&self.stdin, msg).await?;
        rx.await.map_err(|_| stdout_closed())
    }

    fn rpc_error(&self, method: &str, err: &Value) -> anyhow::Error {
        let message = err.get("message").and_then(Value::as_str).unwrap_or("unknown error");
        let code = err.get("code").map(Value::to_string).unwrap_or_else(|| "?".into());
        anyhow!("MCP server '{}' returned an error for '{}': {} (code {})", self.server, method, message, code)
    }

    /// Mark the connection dead and describe why, with exit status and the
    /// tail of the server's stderr when available.
    async fn exited(&self, method: &str, cause: std::io::Error) -> anyhow::Error {
        self.closed.store(true, Ordering::SeqCst);
        let mut child = self.child.lock().await;
        let status = match tokio::time::timeout(Duration::from_millis(500), child.wait()).await {
            Ok(Ok(s)) => format!(" ({})", s),
            _ => String::new(),
        };
        anyhow!(
            "MCP server '{}' process exited{} while handling '{}': {}{}",
            self.server,
            status,
            method,
            cause,
            self.stderr.suffix()
        )
    }
}

fn stdout_closed() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "stdout closed")
}

pub(crate) async fn write_line(stdin: &Mutex<ChildStdin>, msg: &Value) -> std::io::Result<()> {
    let mut line = msg.to_string();
    line.push('\n');
    let mut stdin = stdin.lock().await;
    stdin.write_all(line.as_bytes()).await?;
    stdin.flush().await
}
