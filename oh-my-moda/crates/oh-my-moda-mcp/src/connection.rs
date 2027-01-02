use crate::child_registry;
use crate::events::McpEventSink;
use crate::modern::{check_result_type, with_meta};
use crate::reader::{self, Pending, Reply, StreamFrame};
use crate::stdio_cancel::Cancel;
use crate::silence;
use crate::stderr_tail::StderrTail;
use anyhow::{anyhow, bail, Result};
use oh_my_moda_config::env::subprocess::sensitive_tokio_command;
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_expand::{without_defaults, Redactor};
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin};
use tokio::sync::{mpsc, oneshot, Mutex, OwnedMutexGuard};
use tokio::task::JoinHandle;

/// The server's stdin, shared with the reader task; `None` once
/// [`StdioConnection::shutdown`] closed it.
pub(crate) type SharedStdin = Arc<Mutex<Option<ChildStdin>>>;

/// One spawned stdio MCP server speaking newline-delimited JSON-RPC 2.0.
///
/// A background reader task owns the server's stdout: responses are matched
/// to their request by `id`; server-to-client requests get a minimal reply
/// (`ping` → `{}`, anything else → method-not-found) so the server never
/// blocks on us; notifications go to the event sink when event subscriptions
/// are enabled (SA-267) and are dropped otherwise.
pub(crate) struct StdioConnection {
    server: String,
    pid: Option<u32>,
    child: Mutex<Child>,
    stdin: SharedStdin,
    pending: Arc<std::sync::Mutex<Pending>>,
    next_id: AtomicU64,
    closed: AtomicBool,
    /// Set by the reader on `notifications/tools/list_changed`.
    tools_changed: Arc<AtomicBool>,
    stderr: StderrTail,
    /// Replaces expanded `${VAR}` values in text the server sent (REQ-299).
    redactor: Redactor,
    /// 已協商為新版 MCP 2026-07-28：所有請求都帶 `_meta` 三欄（D-307 第 2 批，AC-2）。
    modern: bool,
    reader: JoinHandle<()>,
    /// `tools/call` 的閒置上限；`None` 表示停用。
    idle: Option<Duration>,
}

impl Drop for StdioConnection {
    /// The child is about to be killed by `kill_on_drop` and reaped by tokio;
    /// stop the reader and stop tracking the child so its pid／fd are never
    /// touched again.
    fn drop(&mut self) {
        self.reader.abort();
        child_registry::unregister(self.pid);
    }
}

impl StdioConnection {
    /// Spawn the server process. The child is killed when the connection is
    /// dropped (`kill_on_drop`) and is recorded in the process-wide
    /// `child_registry`, so it is also shut down when ommd leaves through
    /// `std::process::exit` or a terminating signal. Its stderr is captured,
    /// never inherited.
    pub(crate) fn spawn(server: &str, config: &McpServer, sink: Option<McpEventSink>) -> Result<Self> {
        let expanded = config.expanded();
        let command = expanded
            .command()
            .ok_or_else(|| anyhow!("MCP server '{}' has no 'command' to spawn", server))?;
        let mut cmd = sensitive_tokio_command(command);
        // D-116 / D-280: sensitive_tokio_command 已在建立時移除 SENSITIVE_ENV_VARS。
        // 設定明確給的 env 在此之後套用，不會被移除。
        let mut child = cmd
            .args(expanded.args())
            .envs(expanded.env())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| {
                // The command as written: the expanded one may hold a secret.
                let written = without_defaults(config.entry().command.as_deref().unwrap_or_default());
                anyhow!("failed to start MCP server '{}' (command '{}'): {}", server, written, e)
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
        let stdin = Arc::new(Mutex::new(Some(stdin)));
        let pending = Arc::new(std::sync::Mutex::new(Pending::default()));
        let tools_changed = Arc::new(AtomicBool::new(false));
        let notifications = reader::Notifications { server: server.to_string(), sink, tools_changed: tools_changed.clone() };
        let reader = tokio::spawn(reader::run(stdout, stdin.clone(), pending.clone(), notifications));
        Ok(Self {
            server: server.to_string(),
            pid,
            child: Mutex::new(child),
            stdin,
            pending,
            next_id: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            tools_changed,
            stderr,
            redactor: expanded.redactor().clone(),
            modern: false,
            reader,
            idle: None,
        })
    }

    /// Server name（供 transport.rs 的 `request_reply` 用）。
    pub(crate) fn server(&self) -> &str {
        &self.server
    }

    /// Redact every string in `value`.
    pub(crate) fn redact_text(&self, text: &str) -> String {
        self.redactor.redact(text)
    }

    pub(crate) fn redact_value(&self, value: &mut Value) {
        match value {
            Value::String(s) => *s = self.redactor.redact(s),
            Value::Array(items) => items.iter_mut().for_each(|v| self.redact_value(v)),
            Value::Object(map) => map.values_mut().for_each(|v| self.redact_value(v)),
            _ => {}
        }
    }

    pub(crate) fn set_idle(&mut self, idle: Option<Duration>) {
        self.idle = idle;
    }

    /// 標記這條連線為新版 MCP 2026-07-28，之後所有請求都帶 `_meta` 三欄（AC-2）。
    pub(crate) fn set_modern(&mut self) {
        self.modern = true;
    }

    pub(crate) fn is_modern(&self) -> bool {
        self.modern
    }

    /// 送出 `subscriptions/listen`（不登記等待者、不等回應），因此不受 `MCP_TOOL_TIMEOUT` 限制。
    /// 每條連線只有一個訂閱，不需要用 `subscriptionId` 分辨。
    pub(crate) async fn listen_for_tool_changes(&self) {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let params = with_meta(json!({"notifications": {"toolsListChanged": true}}));
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": "subscriptions/listen", "params": params});
        let _ = write_line(&self.stdin, &msg).await;
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    pub(crate) fn take_tools_changed(&self) -> bool {
        self.tools_changed.swap(false, Ordering::SeqCst)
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
        match self.request_raw(method, params, timeout, timeout_var).await? {
            Ok(result) => {
                // 新版連線：結果若要求額外輸入（input_required）→ 回 AC-8 錯誤，不當成成功（AC-8）。
                if self.modern {
                    check_result_type(&self.server, method, &result, |t| self.redactor.redact(t))?;
                }
                Ok(result)
            }
            Err(rpc_error) => Err(self.rpc_error(method, &rpc_error)),
        }
    }

    /// 像 [`Self::request`]，但回傳原始 JSON-RPC 回應（`Result<Value, Value>`），
    /// 讓呼叫端能檢視 RPC 錯誤碼（例如 `server/discover` 的 `-32601`／`-32022`）。
    pub(crate) async fn request_raw(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        timeout_var: &str,
    ) -> Result<Reply> {
        if self.is_closed() {
            bail!("MCP server '{}' is not running (its process exited earlier); cannot send '{}'", self.server, method);
        }
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        // 新版連線：所有請求都帶 `_meta` 三欄（AC-2）。
        let params = if self.modern {
            with_meta(params)
        } else {
            params
        };
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let idle = self.idle.filter(|_| method == "tools/call");
        let exchange = silence::within(idle, &self.pending, self.exchange(id, &msg));
        let outcome = tokio::time::timeout(timeout, exchange).await;
        self.pending.lock().unwrap().waiters.remove(&id);
        match outcome {
            Ok(Ok(Ok(reply))) => Ok(reply),
            Ok(Ok(Err(io_error))) => Err(self.exited(method, io_error).await),
            Ok(Err(limit)) => Err(silence::error(&self.server, method, limit)),
            Err(_) => {
                // 結果不明的說明與 HTTP 相同（FR-319-10）：逾時後伺服器可能已執行工具。
                bail!(crate::outcome::with_outcome(
                    format!(
                        "MCP server '{}' timed out after {} ms waiting for '{}' (override with {} in milliseconds)",
                        self.server,
                        timeout.as_millis(),
                        method,
                        timeout_var
                    ),
                    method
                ))
            }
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
    /// a request is still in flight (its waiter fails once stdout closes).
    pub(crate) async fn shutdown(&self) {
        self.closed.store(true, Ordering::SeqCst);
        child_registry::forget_stdin(self.pid);
        // 寫入卡住時 stdin 的鎖不會放開：限時等待，逾時直接結束子行程。
        let stuck = match tokio::time::timeout(child_registry::GRACE, self.stdin.lock()).await {
            Ok(mut stdin) => {
                drop(stdin.take());
                false
            }
            Err(_) => true,
        };
        let mut child = self.child.lock().await;
        if stuck {
            let _ = child.start_kill();
        }
        if tokio::time::timeout(child_registry::GRACE, child.wait()).await.is_err() {
            let _ = child.start_kill();
            let _ = child.wait().await;
        }
        child_registry::unregister(self.pid);
    }

    /// 開啟 `events/stream` 訂閱串流：先登記 `id` 再送出請求，不等回應；
    /// 回應與後續通知透過 reader task 的 `streams` 通道送回。沒有逾時（規格：
    /// 不套用一般請求的上限）。`eof` 時回錯誤。
    pub(crate) async fn open_stream(&self, params: Value) -> std::io::Result<(u64, mpsc::Receiver<StreamFrame>)> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = mpsc::channel(256);
        {
            let mut pending = self.pending.lock().unwrap();
            if pending.eof {
                return Err(stdout_closed());
            }
            pending.streams.insert(id, tx);
        }
        let params = with_meta(params);
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": "events/stream", "params": params});
        if let Err(e) = write_line(&self.stdin, &msg).await {
            self.pending.lock().unwrap().streams.remove(&id);
            return Err(e);
        }
        Ok((id, rx))
    }

    /// 結束 `id` 的訂閱：移除登記並送 `notifications/cancelled`；連線已結束時不送。
    /// 登記可能已因內容來不及讀而移除，伺服器仍在送，所以不以登記是否存在決定要不要送。
    pub(crate) async fn close_stream(&self, id: u64) {
        self.pending.lock().unwrap().streams.remove(&id);
        if self.at_eof() {
            return;
        }
        let msg = json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": id}});
        let _ = write_line(&self.stdin, &msg).await;
    }

    /// 伺服器的 stdout 是否已結束。
    pub(crate) fn at_eof(&self) -> bool {
        self.pending.lock().unwrap().eof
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
        let mut cancel = Cancel { pending: &self.pending, stdin: &self.stdin, closed: &self.closed, id, sent: false };
        // 取得鎖之前被丟棄：什麼都沒寫，只移除等待者。
        let stdin = self.stdin.clone().lock_owned().await;
        // 握手完成前不送取消（`initialize`，以及探測版本的 `server/discover`）：舊版伺服器可能
        // 不接受 `initialize` 之前的其他訊息。寫入工作持有鎖，取消通知因此排在這一行之後。
        cancel.sent = !matches!(msg["method"].as_str(), Some("initialize" | "server/discover"));
        finish_write(stdin, msg).await?;
        rx.await.map_err(|_| stdout_closed())
    }

    pub(crate) fn rpc_error(&self, method: &str, err: &Value) -> anyhow::Error {
        let message = err.get("message").and_then(Value::as_str).unwrap_or("unknown error");
        let message = self.redactor.redact(message);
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
                self.stderr.drained().await;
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
            self.redactor.redact(&self.stderr.suffix())
        )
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

fn stdout_closed() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "stdout closed")
}

/// 寫出一行。實際寫入在獨立工作進行：呼叫端被丟棄時整行仍會寫完，不會留下半行。
pub(crate) async fn write_line(stdin: &SharedStdin, msg: &Value) -> std::io::Result<()> {
    finish_write(stdin.clone().lock_owned().await, msg).await
}

async fn finish_write(mut stdin: OwnedMutexGuard<Option<ChildStdin>>, msg: &Value) -> std::io::Result<()> {
    let mut line = msg.to_string();
    line.push('\n');
    let write = tokio::spawn(async move {
        let Some(stdin) = stdin.as_mut() else {
            return Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "stdin closed by shutdown"));
        };
        stdin.write_all(line.as_bytes()).await?;
        stdin.flush().await
    });
    write.await.map_err(std::io::Error::other)?
}
