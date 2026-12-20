use crate::child_registry;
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

/// One spawned stdio MCP server speaking newline-delimited JSON-RPC 2.0.
///
/// Requests are serialized: a request holds the stdout lock until its
/// response (matched by `id`) arrives. Notifications from the server are
/// skipped; server-to-client requests get a minimal reply (`ping` → `{}`,
/// anything else → method-not-found) so the server never blocks on us.
/// stdin has its own lock, held only per written line, so
/// [`StdioConnection::shutdown`] can close it while a request is in flight.
pub(crate) struct StdioConnection {
    server: String,
    pid: Option<u32>,
    child: Mutex<Child>,
    /// `None` once [`StdioConnection::shutdown`] closed it.
    stdin: Mutex<Option<ChildStdin>>,
    lines: Mutex<Lines<BufReader<ChildStdout>>>,
    next_id: AtomicU64,
    closed: AtomicBool,
    stderr: StderrTail,
}

impl Drop for StdioConnection {
    /// The child is about to be killed by `kill_on_drop` and reaped by tokio;
    /// stop tracking it so its pid／fd are never touched again.
    fn drop(&mut self) {
        child_registry::unregister(self.pid);
    }
}

impl StdioConnection {
    /// Spawn the server process. The child is killed when the connection is
    /// dropped (`kill_on_drop`) and is recorded in the process-wide
    /// `child_registry`, so it is also shut down when ommd leaves through
    /// `std::process::exit` or a terminating signal. Its stderr is captured,
    /// never inherited.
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
        let pid = child.id();
        if let Some(pid) = pid {
            child_registry::register(pid, stdin_fd(&stdin));
        }
        Ok(Self {
            server: server.to_string(),
            pid,
            child: Mutex::new(child),
            stdin: Mutex::new(Some(stdin)),
            lines: Mutex::new(BufReader::new(stdout).lines()),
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
        let written = write_line(&self.stdin, &msg).await;
        match written {
            Ok(()) => Ok(()),
            Err(e) => Err(self.exited(method, e).await),
        }
    }

    /// Shut the server down the MCP stdio way: close its stdin, give it
    /// `GRACE` to exit, then kill it, and reap it in every case. Works while
    /// a request is still in flight (its read fails once stdout closes).
    pub(crate) async fn shutdown(&self) {
        self.closed.store(true, Ordering::SeqCst);
        child_registry::forget_stdin(self.pid);
        drop(self.stdin.lock().await.take());
        let mut child = self.child.lock().await;
        if tokio::time::timeout(child_registry::GRACE, child.wait()).await.is_err() {
            let _ = child.start_kill();
            let _ = child.wait().await;
        }
        child_registry::unregister(self.pid);
    }

    /// Write the request and read lines until the matching response.
    /// Outer error: transport failure (EOF／broken pipe). Inner error: the
    /// JSON-RPC `error` object returned by the server.
    async fn exchange(&self, id: u64, msg: &Value) -> std::io::Result<Result<Value, Value>> {
        let mut lines = self.lines.lock().await;
        write_line(&self.stdin, msg).await?;
        loop {
            let Some(line) = lines.next_line().await? else {
                return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "stdout closed"));
            };
            let Ok(frame) = serde_json::from_str::<Value>(line.trim()) else {
                continue; // non-JSON noise on stdout is ignored
            };
            if frame.get("method").is_some() {
                if let Some(req_id) = frame.get("id") {
                    let reply = server_request_reply(req_id, &frame["method"]);
                    write_line(&self.stdin, &reply).await?;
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
            Ok(Ok(s)) => {
                child_registry::unregister(self.pid);
                format!(" ({})", s)
            }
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

#[cfg(unix)]
fn stdin_fd(stdin: &ChildStdin) -> i32 {
    use std::os::unix::io::AsRawFd;
    stdin.as_raw_fd()
}

#[cfg(not(unix))]
fn stdin_fd(_stdin: &ChildStdin) -> i32 {
    -1
}

async fn write_line(stdin: &Mutex<Option<ChildStdin>>, msg: &Value) -> std::io::Result<()> {
    let mut line = msg.to_string();
    line.push('\n');
    let mut stdin = stdin.lock().await;
    let Some(stdin) = stdin.as_mut() else {
        return Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "stdin closed by shutdown"));
    };
    stdin.write_all(line.as_bytes()).await?;
    stdin.flush().await
}
