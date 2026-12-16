use crate::tool::Tool;
use anyhow::Context;
use async_trait::async_trait;
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream, tungstenite::protocol::Message};

/// Jupyter 伺服器與 kernel 工作階段的共享狀態。
///
/// JupyterTool 以 `&self` 呼叫 `invoke`，因此狀態置於 `Arc<Mutex<>>`
/// 內部可變；伺服器子行程子繼承，`shutdown` 會將其 `kill`。
struct JupyterSession {
    /// 伺服器基礎 URL，例如 `http://127.0.0.1:8888`（不含 trailing `/`）。
    base_url: Option<String>,
    /// 伺服器啟動輸出中解析的 token。
    token: Option<String>,
    /// 已建立工作階段的 kernel id（execute 前由 `create_session` 取得）。
    kernel_id: Option<String>,
    /// Jupyter notebook 伺服器子行程（start 時建立，shutdown 時 kill）。
    child: Option<tokio::process::Child>,
    /// `--notebook-dir` 指定的工作目錄。
    working_directory: Option<String>,
}

/// Jupyter kernel 整合工具。
///
/// 依 REQ-104：操作全經標準 Jupyter Notebook 協定執行，`execute` 透過
/// websocket `/api/kernels/{id}/channels` 發送 `execute_request`（內含
/// `code`，不含 `cell_index`），並從 websocket 的
/// `stream`/`execute_result`/`display_data`/`error` 訊息取得即時輸出；
/// `shutdown` 關閉 kernel 與伺服器並釋放子行程。僅在
/// `settings.jupyter_kernel`（`--jupyter-kernel`）為 true 時註冊。
pub struct JupyterTool {
    session: Arc<Mutex<JupyterSession>>,
}

impl JupyterTool {
    pub fn new() -> Self {
        Self {
            session: Arc::new(Mutex::new(JupyterSession {
                base_url: None,
                token: None,
                kernel_id: None,
                child: None,
                working_directory: None,
            })),
        }
    }

    /// 取得目前工作階段的快照鎖（呼叫端須自行 `drop` 再做異步 I/O）。
    fn session_lock(&self) -> std::sync::LockResult<std::sync::MutexGuard<'_, JupyterSession>> {
        self.session.lock()
    }

    /// FR-104-02：安裝 Jupyter 核心環境。已安裝則視為成功；否則嘗試
    /// 透過 pip 安裝 `jupyter`。
    async fn install_jupyter() -> anyhow::Result<Value> {
        if let Ok(output) = tokio::process::Command::new("jupyter")
            .arg("--version")
            .output()
            .await
        {
            if output.status.success() {
                let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
                return Ok(json!({
                    "stdout": format!("Jupyter core already installed: {version}\n"),
                    "stderr": "",
                    "status": 0
                }));
            }
        }
        let install = async {
            if let Ok(output) = tokio::process::Command::new("python3")
                .args(["-m", "pip", "install", "jupyter"])
                .output()
                .await
            {
                return Ok(output);
            }
            tokio::process::Command::new("pip")
                .args(["install", "jupyter"])
                .output()
                .await
        }
        .await
        .context("找不到 jupyter 與 pip，無法安裝 Jupyter 核心")?;
        Ok(json!({
            "stdout": String::from_utf8_lossy(&install.stdout),
            "stderr": String::from_utf8_lossy(&install.stderr),
            "status": install.status.code().unwrap_or(1) as u64
        }))
    }

    /// FR-104-03：啟動 Jupyter notebook 伺服器，指定工作目錄；從伺服器
    /// 輸出解析 `http://127.0.0.1:{port}/?token=...`，取得 base_url 與 token，
    /// 並把子行程保留以便 `shutdown` 釋放。
    async fn start_server(&self, working_dir: &str) -> anyhow::Result<Value> {
        let port = free_port().await?;
        let token = uuid::Uuid::new_v4().simple().to_string();
        let base_url = format!("http://127.0.0.1:{port}");

        let mut cmd = tokio::process::Command::new("jupyter");
        cmd.args([
            "notebook",
            "--no-browser",
            "--ip",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--NotebookApp.token=",
            &token,
            "--NotebookApp.password=",
            "",
            "--notebook-dir",
            working_dir,
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

        let mut child = cmd
            .spawn()
            .context("jupyter 指令不存在，請先執行 operation=install 安裝 Jupyter 核心")?;
        let stdout = child
            .stdout
            .take()
            .context("jupyter 程序無法取得 stdout")?;

        let (url_tx, mut url_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let _reader = tokio::spawn(async move {
            use tokio::io::AsyncBufReadExt;
            let mut reader = tokio::io::BufReader::new(stdout);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if line.contains("127.0.0.1") && line.contains("token=") {
                            let _ = url_tx.send(line.clone());
                        }
                    }
                }
            }
        });

        let mut found: Option<(String, String)> = None;
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if found.is_none() {
                if let Ok(Some(line)) = tokio::time::timeout(Duration::from_millis(300), url_rx.recv()).await
                {
                    if let Some(parsed) = parse_jupyter_url(&line, port) {
                        found = Some(parsed);
                    }
                }
            }
            if found.is_some() {
                break;
            }
            if child.try_wait().ok().flatten().is_some() {
                break;
            }
        }

        let (base_url, token) = found.context(format!(
            "jupyter 伺服器在 20 秒內未印出含 token 的 URL（port {port}；執行目錄 {working_dir}）"
        ))?;

        let mut session = self.session_lock().expect("jupyter session lock poisoned");
        session.base_url = Some(base_url.clone());
        session.token = Some(token.clone());
        session.child = Some(child);
        session.working_directory = Some(working_dir.to_string());
        drop(session);

        Ok(json!({
            "stdout": format!("Jupyter notebook server started at {base_url} (token={token})\n"),
            "stderr": "",
            "status": 0
        }))
    }

    /// 建立 kernel 工作階段（POST /api/sessions），回傳 kernel id。
    async fn create_session(&self, base_url: &str, token: &str, notebook_path: &str) -> anyhow::Result<String> {
        let body = json!({
            "notebook": { "path": notebook_path },
            "type": "notebook"
        });
        let url = format!("{base_url}/api/sessions?token={token}");
        let resp = reqwest::Client::new()
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("POST /api/sessions 連線失敗：Jupyter 伺服器是否已啟動")?;
        let value: Value = resp.json().await.context("POST /api/sessions 回應非 JSON")?;
        let kernel_id = value
            .get("kernel")
            .and_then(|k| k.get("id"))
            .and_then(|v| v.as_str())
            .context("POST /api/sessions 回應缺少 kernel.id")?;
        Ok(kernel_id.to_string())
    }

    /// FR-104-04／FR-104-05：經由 websocket `/api/kernels/{id}/channels`
    /// 發送 `execute_request`（內含 `code`，不含 `cell_index`），並從
    /// `stream`/`execute_result`/`display_data`/`error` 訊息取得即時輸出。
    /// `code` 缺省時，從 `notebook_path` 的 `cell_index` 單元格讀取原始碼。
    async fn execute_cell(&self, args: &Value) -> anyhow::Result<Value> {
        let notebook_path = args
            .get("notebook_path")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let cell_index = args
            .get("cell_index")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let code = match args.get("code").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => read_cell_code(&notebook_path, cell_index)?,
        };

        // 同步區塊取出狀態：guard 在此區塊結束即放棄，絕不跨過後續 .await。
        let (base_url, token, kernel_id_opt) = {
            let session = self.session_lock().expect("jupyter session lock poisoned");
            (
                session
                    .base_url
                    .as_deref()
                    .context("Jupyter server not started; call operation=start first")?
                    .to_string(),
                session
                    .token
                    .as_deref()
                    .context("missing jupyter server token")?
                    .to_string(),
                session.kernel_id.clone(),
            )
        };

        let kernel_id = match kernel_id_opt {
            Some(id) => id,
            None => {
                let kernel_id = self
                    .create_session(&base_url, &token, &notebook_path)
                    .await?;
                let mut session =
                    self.session_lock().expect("jupyter session lock poisoned");
                debug_assert!(session.kernel_id.is_none());
                session.kernel_id = Some(kernel_id.clone());
                kernel_id
            }
        };

        let ws_url = format!(
            "{}/api/kernels/{kernel_id}/channels?token={token}",
            base_url.replace("http://", "ws://")
        );
        let (mut ws_stream, _) = connect_async(&ws_url)
            .await
            .context(format!("connect websocket {ws_url} 失敗：Jupyter 伺服器是否已啟動"))?;

        let session_id = uuid::Uuid::new_v4();
        let msg_id = uuid::Uuid::new_v4();
        let header = json!({
            "msg_id": msg_id.to_string(),
            "username": "ommd",
            "session": session_id.to_string(),
            "msg_type": "execute_request",
            "version": "5.3"
        });
        // 標準 Jupyter wire 訊息：[msg_id, session, header, parent_header, metadata, content]
        let request = json!([
            msg_id.to_string(),
            session_id.to_string(),
            header,
            json!({}),
            json!({}),
            {
                "code": code,
                "silent": false,
                "store_history": true,
                "user_expressions": {},
                "allow_stdin": false,
                "stop_on_error": true
            }
        ]);
        ws_stream
            .send(Message::Text(request.to_string()))
            .await
            .context("websocket 發送 execute_request 失敗")?;

        Self::read_kernel_output(&mut ws_stream, kernel_id).await
    }

    /// 讀取 kernel 經 websocket 傳回的 `stream`/`execute_result`/`display_data`/`error`/
    /// `status` 訊息，直到 kernel 回到 idle 或伺服器關閉連線；最後乾淨發送 Close。
    async fn read_kernel_output(
        ws_stream: &mut WebSocketStream<MaybeTlsStream<TcpStream>>,
        kernel_id: String,
    ) -> anyhow::Result<Value> {
        let (mut write, mut read) = ws_stream.split();
        let mut stdout = String::new();
        let mut stderr = String::new();
        let mut has_error = false;
        let mut done = false;
        while !done {
            let msg = tokio::time::timeout(Duration::from_secs(60), read.next())
                .await
                .context("等待 kernel 執行結果逾時（60 秒）")?
                .context("kernel websocket 已由伺服器關閉")?;
            match msg? {
                Message::Text(text) => {
                    let arr: Vec<Value> =
                        serde_json::from_str(&text).context("websocket 訊息非標準 Jupyter wire 格式")?;
                    let Some(content) = arr.get(5) else {
                        continue;
                    };
                    let msg_type = content
                        .get("msg_type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    match msg_type {
                        "stream" => {
                            let name = content.get("name").and_then(|v| v.as_str()).unwrap_or("");
                            let text = content.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            if name == "stderr" {
                                stderr.push_str(text);
                            } else {
                                stdout.push_str(text);
                            }
                        }
                        "execute_result" | "display_data" => {
                            if let Some(data) = content.get("data") {
                                stdout.push_str(&render_data(data));
                                stdout.push('\n');
                            }
                        }
                        "error" => {
                            has_error = true;
                            let ename = content
                                .get("ename")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Error");
                            let evalue = content
                                .get("evalue")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            stderr.push_str(&format!("{ename}: {evalue}\n"));
                            if let Some(traceback) = content.get("traceback").and_then(|v| v.as_array()) {
                                for line in traceback {
                                    if let Some(line) = line.as_str() {
                                        stderr.push_str(line);
                                        stderr.push('\n');
                                    }
                                }
                            }
                        }
                        "status" => {
                            if content.get("execution_state").and_then(|v| v.as_str()) == Some("idle") {
                                done = true;
                                // 乾淨關閉 websocket：先發 Close，伺服端回 Close 後才結束，
                                // 避免直接斷線導致 `Connection reset without closing handshake`。
                                let _ = write.send(Message::Close(None)).await;
                            }
                        }
                        _ => {}
                    }
                }
                Message::Close(..) => {
                    done = true;
                }
                _ => {}
            }
        }

        Ok(json!({
            "stdout": stdout,
            "stderr": stderr,
            "status": if has_error { 1 } else { 0 },
            "kernel_id": kernel_id
        }))
    }

    /// FR-104-06：關閉 kernel 與 notebook 伺服器，釋放子行程。
    async fn shutdown_server(&self) -> anyhow::Result<Value> {
        let (base_url, token, kernel_id) = {
            let mut session = self.session_lock().expect("jupyter session lock poisoned");
            (
                session.base_url.take(),
                session.token.take(),
                session.kernel_id.take(),
            )
        };
        if let (Some(base_url), Some(token), Some(kernel_id)) = (base_url, token, kernel_id) {
            let _ = reqwest::Client::new()
                .delete(format!("{base_url}/api/kernels/{kernel_id}?token={token}"))
                .send()
                .await;
        }
        let child = {
            let mut session = self.session_lock().expect("jupyter session lock poisoned");
            session.child.take()
        };
        if let Some(mut child) = child {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
        Ok(json!({
            "stdout": "Jupyter server shutdown\n",
            "stderr": "",
            "status": 0
        }))
    }
}

/// 從 Jupyter 伺服器輸出行中解析 `(base_url, token)`。
/// 行形如 `http://127.0.0.1:8888/?token=<token>` 或 `.../lab?token=<token>&...`。
fn parse_jupyter_url(line: &str, port: u16) -> Option<(String, String)> {
    let prefix = format!("http://127.0.0.1:{port}/");
    let pos = line.find(&prefix)?;
    let rest = &line[pos + prefix.len()..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '&' || c == '"' || c == '\'')
        .unwrap_or(rest.len());
    let token_part = &rest[..end];
    let token = token_part.strip_prefix("?token=")?;
    Some((format!("http://127.0.0.1:{port}"), token.to_string()))
}

/// 取得本機閒置 TCP 埠（供 jupyter --port 使用）。
async fn free_port() -> anyhow::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    Ok(listener.local_addr()?.port())
}

/// 從 .ipynb 檔案的 `cells[cell_index].source` 讀取單元格原始碼。
/// `cell_index` 僅是本地 notebook 索引，不進入協定請求體（REQ-104 FR-104-04）。
fn read_cell_code(notebook_path: &str, cell_index: usize) -> anyhow::Result<String> {
    let content = fs::read_to_string(notebook_path)
        .with_context(|| format!("無法讀取 notebook 檔案：{notebook_path}"))?;
    let nb: Value = serde_json::from_str(&content)
        .with_context(|| format!("notebook 檔案非合法 JSON：{notebook_path}"))?;
    let cells = nb
        .get("cells")
        .and_then(|v| v.as_array())
        .context("notebook 缺少 cells 陣列")?;
    let cell = cells
        .get(cell_index)
        .with_context(|| format!("cell_index {cell_index} 超出 notebook 範圍（共 {} 個單元格）", cells.len()))?;
    let source = cell
        .get("source")
        .context("單元格缺少 source 欄位")?;
    Ok(match source {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<&str>>()
            .join(""),
        _ => String::new(),
    })
}

/// 將 `display_data`/`execute_result` 的 `data` 對象轉為可顯示文字，
/// 優先 `text/plain`。
fn render_data(data: &Value) -> String {
    data.get("text/plain")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| data.to_string())
}

#[async_trait]
impl Tool for JupyterTool {
    fn name(&self) -> &'static str {
        "jupyter"
    }

    fn description(&self) -> &'static str {
        "Jupyter kernel operations over the standard Jupyter Notebook websocket protocol (/api/kernels/{id}/channels): install, start, execute, shutdown. Requires --jupyter-kernel to register."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {
                    "type": "string",
                    "description": "The Jupyter operation to perform",
                    "enum": ["install", "start", "execute", "shutdown"]
                },
                "working_directory": {
                    "type": "string",
                    "description": "Working directory for Jupyter notebook server"
                },
                "notebook_path": {
                    "type": "string",
                    "description": "Path to notebook file (.ipynb)"
                },
                "cell_index": {
                    "type": "integer",
                    "description": "Local notebook cell index (not sent over the protocol)"
                },
                "code": {
                    "type": "string",
                    "description": "Code to execute in a cell; if omitted, read from notebook_path cell at cell_index"
                }
            },
            "required": ["operation"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let operation = args
            .get("operation")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'operation' for jupyter tool"))?;

        match operation {
            "install" => Self::install_jupyter().await,
            "start" => {
                let working_dir = args
                    .get("working_directory")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".");
                self.start_server(working_dir).await
            }
            "execute" => self.execute_cell(&args).await,
            "shutdown" => self.shutdown_server().await,
            _ => Err(anyhow::anyhow!("Unknown operation: {operation}")),
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests;
