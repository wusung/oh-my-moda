use crate::stderr_tail::StderrTail;
use anyhow::{anyhow, bail, Result};
use oh_my_moda_config::mcp::McpServerEntry;
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

struct Io {
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
}

/// One spawned stdio MCP server speaking newline-delimited JSON-RPC 2.0.
///
/// Requests are serialized: a request holds the I/O lock until its response
/// (matched by `id`) arrives. Notifications from the server are skipped;
/// server-to-client requests get a minimal reply (`ping` → `{}`, anything
/// else → method-not-found) so the server never blocks on us.
pub(crate) struct StdioConnection {
    server: String,
    child: Mutex<Child>,
    io: Mutex<Io>,
    next_id: AtomicU64,
    closed: AtomicBool,
    stderr: StderrTail,
}

impl StdioConnection {
    /// Spawn the server process. The child is killed when the connection is
    /// dropped (`kill_on_drop`), and its stderr is captured, never inherited.
    pub(crate) fn spawn(server: &str, entry: &McpServerEntry) -> Result<Self> {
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
        Ok(Self {
            server: server.to_string(),
            child: Mutex::new(child),
            io: Mutex::new(Io { stdin, lines: BufReader::new(stdout).lines() }),
            next_id: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            stderr,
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
        match tokio::time::timeout(timeout, self.exchange(id, &msg)).await {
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
        let mut io = self.io.lock().await;
        match write_line(&mut io.stdin, &msg).await {
            Ok(()) => Ok(()),
            Err(e) => {
                drop(io);
                Err(self.exited(method, e).await)
            }
        }
    }

    /// Write the request and read lines until the matching response.
    /// Outer error: transport failure (EOF／broken pipe). Inner error: the
    /// JSON-RPC `error` object returned by the server.
    async fn exchange(&self, id: u64, msg: &Value) -> std::io::Result<Result<Value, Value>> {
        let mut io = self.io.lock().await;
        write_line(&mut io.stdin, msg).await?;
        loop {
            let Some(line) = io.lines.next_line().await? else {
                return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "stdout closed"));
            };
            let Ok(frame) = serde_json::from_str::<Value>(line.trim()) else {
                continue; // non-JSON noise on stdout is ignored
            };
            if frame.get("method").is_some() {
                if let Some(req_id) = frame.get("id") {
                    let reply = server_request_reply(req_id, &frame["method"]);
                    write_line(&mut io.stdin, &reply).await?;
                }
                continue;
            }
            if frame.get("id").and_then(Value::as_u64) != Some(id) {
                continue; // stale response to an earlier, timed-out request
            }
            if let Some(err) = frame.get("error") {
                return Ok(Err(err.clone()));
            }
            return Ok(Ok(frame.get("result").cloned().unwrap_or(Value::Null)));
        }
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

fn server_request_reply(id: &Value, method: &Value) -> Value {
    if method.as_str() == Some("ping") {
        json!({"jsonrpc": "2.0", "id": id, "result": {}})
    } else {
        json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "Method not found"}})
    }
}

async fn write_line(stdin: &mut ChildStdin, msg: &Value) -> std::io::Result<()> {
    let mut line = msg.to_string();
    line.push('\n');
    stdin.write_all(line.as_bytes()).await?;
    stdin.flush().await
}
