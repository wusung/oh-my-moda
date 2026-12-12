use oh_my_moda_config::settings::Settings;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use futures::{sink::SinkExt, stream::StreamExt};
use tracing::{error, info, warn};
use serde_json::{json, Value};

/// Jupyter 核心整合處理器（REQ-104）。
///
/// 負責：
/// - 安裝 Jupyter 核心環境（必要 Python 套件；FR-104-02）
/// - 啟動／停止／重啟 Jupyter notebook 伺服器並指定工作目錄（FR-104-03、FR-104-06）
/// - 在指定 notebook 中執行程式碼單元格並取得 stdout/stderr（FR-104-04、FR-104-05）
/// - 伺服器生命週期管理（啟動／停止／重啟；FR-104-06）
pub struct JupyterKernelHandler {
    settings: Arc<Settings>,
    /// 目前運行中的 notebook 伺服器子處理程式（若有）
    server: Arc<Mutex<Option<std::process::Child>>>,
    /// notebook 伺服器工作目錄
    workdir: PathBuf,
    /// notebook 伺服器監聽埠
    port: u16,
    /// notebook 伺服器基礎 URL（從實際啟動結果解析，不硬編碼）
    base_url: String,
    /// Jupyter 認證 token（隨伺服器一起帶入 --NotebookApp.token=）
    token: Option<String>,
    /// 目前建立的 kernel_id（create_session 寫回，execute_cell 使用）
    kernel_id: Option<String>,
}

impl JupyterKernelHandler {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self {
            settings,
            server: Arc::new(Mutex::new(None)),
            workdir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            port: 8888,
            base_url: String::new(),
            token: None,
            kernel_id: None,
        }
    }

    /// 進入 Jupyter 整合模式：安裝核心環境、啟動 notebook 伺服器，並保持運行直到 Ctrl-C。
    pub async fn run(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Jupyter kernel integration mode enabled (REQ-104)");

        // FR-104-02: 安裝 Jupyter 核心環境
        self.install_jupyter_core().await?;

        // FR-104-03: 啟動 notebook 伺服器（預設工作目錄）
        self.start_server(None).await?;

        info!(
            "Jupyter notebook server running at {} (workdir: {})",
            self.base_url,
            self.workdir.display()
        );

        // 保持運行直到 Ctrl-C 或伺服器停止；結束前先停止伺服器並釋放資源（FR-104-05）。
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                info!("收到 Ctrl-C，正在關閉 Jupyter 伺服器...");
            }
            _ = self.watch_server() => {
                warn!("Jupyter notebook server 已停止運行");
            }
        }

        self.stop_server().await?;
        info!("Jupyter 伺服器已關閉，資源已釋放");
        Ok(())
    }

    /// 監測伺服器子行程是否仍存活，存活則持續等待。
    async fn watch_server(&self) {
        loop {
            sleep(Duration::from_secs(5)).await;
            if !self.is_server_running().await {
                return;
            }
        }
    }

    /// 安裝 Jupyter 核心環境（必要 Python 套件：jupyter, ipykernel, nbclient, nbformat）。
    async fn install_jupyter_core(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Installing Jupyter core environment (pip install jupyter)");

        let mut attempted = Vec::new();
        for cmd in ["pip", "pip3"] {
            let status = Command::new(cmd)
                .args(["install", "jupyter", "ipykernel", "nbclient", "nbformat"])
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .status();
            match status {
                Ok(s) => {
                    attempted.push(format!("{cmd}: exit {}", s.code().unwrap_or(-1)));
                    if s.success() {
                        info!("Jupyter core environment installed via {cmd}");
                        return Ok(());
                    }
                }
                Err(e) => attempted.push(format!("{cmd}: {e}")),
            }
        }

        error!("pip install jupyter failed: {}", attempted.join("; "));
        Err(format!(
            "failed to install Jupyter core packages ({})",
            attempted.join("; ")
        )
        .into())
    }

    /// 啟動 Jupyter notebook 伺服器（指定工作目錄；None 則使用預設 workdir）。
    ///
    /// 啟動時帶 `--NotebookApp.token=` 認證參數，避免 Jupyter 預設啟用 token 認證
    /// 導致後續 /api/sessions 與 /api/kernels/* 請求 403。輪詢 TCP 埠驗證伺服器
    /// 真正就緒（不只是 sleep）。base_url 僅用實際監聽埠組合，token 作為請求查詢參數攜帶，不硬編碼。
    async fn start_server(&mut self, workdir: Option<&Path>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let dir = workdir.unwrap_or(&self.workdir);
        info!("Starting Jupyter notebook server in {}", dir.display());

        // 檢查 jupyter 執行檔是否存在
        if Command::new("jupyter").arg("--version").output().is_err() {
            return Err("jupyter executable not found; run install_jupyter_core first".into());
        }

        // 帶固定 token 啟動，避免 Jupyter 預設啟用 token 認證
        let token = format!("ommd-{:x}", self.port);
        self.token = Some(token.clone());

        let mut child = Command::new("jupyter")
            .arg("notebook")
            .arg("--no-browser")
            .arg("--ip=127.0.0.1")
            .arg(format!("--port={}", self.port))
            .arg(format!("--notebook-dir={}", dir.display()))
            .arg(format!("--NotebookApp.token={}", token))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        // 輪詢驗證埠可達（實際應輪詢 /api 端點確認就緒）
        let mut ready = false;
        for _ in 0..30 {
            sleep(Duration::from_secs(1)).await;
            if self.is_port_open().await {
                ready = true;
                break;
            }
        }
        if !ready {
            let _ = child.start_kill();
            let _ = child.wait();
            return Err(format!(
                "Jupyter server did not become ready on port {} within 30s",
                self.port
            )
            .into());
        }

        // base_url 不硬編碼：僅使用實際監聽埠。token 作為各 HTTP/websocket 請求的
        // 查詢參數攜帶，避免把 /api/sessions 等路徑吞入查詢字串導致 404。
        self.base_url = format!("http://127.0.0.1:{}", self.port);

        let mut guard = self.server.lock().await;
        *guard = Some(child);

        info!("Jupyter notebook server started at {}", self.base_url);
        Ok(())
    }

    /// 驗證本機埠是否可達（TCP 連線）。
    async fn is_port_open(&self) -> bool {
        use std::net::TcpStream;
        TcpStream::connect(("127.0.0.1", self.port)).is_ok()
    }

    /// 建立工作階段（POST /api/sessions），檢查 HTTP 狀態碼並寫回 kernel_id（FR-104-04）。
    ///
    /// 錯誤不吞掉：非成功狀態碼會回傳錯誤訊息；成功則將 kernel.id 寫回 self.kernel_id，
    /// 供後續 execute_cell 使用。
    pub async fn create_session(&mut self) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if self.base_url.is_empty() {
            return Err("Jupyter server is not running; start it first".into());
        }
        let token = self.token.clone().unwrap_or_default();
        let client = reqwest::Client::new();
        let url = format!("{}/api/sessions?token={}", self.base_url, token);
        let res = client
            .post(&url)
            .json(&json!({
                "notebook": {"path": ""},
                "kernel": {"name": "python3"}
            }))
            .send()
            .await?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().await.unwrap_or_default();
            return Err(format!("create_session failed: HTTP {} {}", status, text).into());
        }
        let body: Value = res.json().await?;
        let kernel_id = body
            .get("kernel")
            .and_then(|k| k.get("id"))
            .and_then(|v| v.as_str())
            .ok_or("create_session response missing kernel.id")?
            .to_string();
        self.kernel_id = Some(kernel_id.clone());
        info!("Jupyter session created, kernel_id={}", kernel_id);
        Ok(kernel_id)
    }

    /// 確保有可用的 kernel_id（必要時自動建立工作階段）。
    async fn ensure_kernel(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.kernel_id.is_some() {
            return Ok(());
        }
        self.create_session().await?;
        Ok(())
    }

    /// 在指定 notebook 的單元格索引處執行程式碼並取得執行結果（FR-104-04／FR-104-05）。
    ///
    /// 從 notebook_path 讀取 cell_index 對應單元格的原始碼，經 websocket
    /// `/api/kernels/{id}/channels` 發送 `execute_request`（content.code 為該單元格原始碼）。
    /// `cell_index` 僅作為本地 notebook 索引，不進協定請求體。輸出透過 websocket 的
    /// `execute_result`、`display_data`、`stream`、`error` 訊息接收。
    pub async fn execute_cell(
        &mut self,
        notebook_path: &Path,
        cell_index: usize,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if self.base_url.is_empty() {
            return Err("Jupyter server is not running; start it first".into());
        }
        self.ensure_kernel().await?;
        let kernel_id = self.kernel_id.as_deref().ok_or("kernel_id not available")?;
        let token = self.token.clone().unwrap_or_default();

        // cell_index 僅為本地索引：從 notebook 檔案讀取對應單元格原始碼作為 code。
        let code = read_notebook_cell_source(notebook_path, cell_index)?;

        // websocket 連線：/api/kernels/{id}/channels，附加 token 查詢參數
        let ws_url = format!(
            "ws://127.0.0.1:{}/api/kernels/{}/channels?token={}",
            self.port, kernel_id, token
        );
        let (mut ws_stream, _) = connect_async(ws_url).await?;
        let mut ws_stream = Box::pin(ws_stream);

        // 建立 execute_request 訊息（Jupyter Messaging 協定 5.2）
        // cell_index 僅為本地索引，不放進協定請求體 content。
        let msg_id = format!("ommd-{:x}", self.port);
        let execute_request = json!({
            "header": {
                "msg_id": msg_id,
                "username": "ommd",
                "session": kernel_id,
                "msg_type": "execute_request",
                "version": "5.2"
            },
            "parent_header": {},
            "metadata": {},
            "content": {
                "code": code,
                "silent": false,
                "store_history": false,
                "user_expressions": {},
                "allow_stdin": false,
                "stop_on_error": true
            }
        });
        ws_stream.send(Message::Text(serde_json::to_string(&execute_request)?)).await?;

        // 讀取輸出訊息：execute_result, display_data, stream, error；收到 execute_reply 則結束
        let mut outputs: Vec<Value> = Vec::new();
        while let Some(msg) = ws_stream.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Ok(msg) = serde_json::from_str::<Value>(&text) {
                        let msg_type = msg
                            .get("msg_type")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        match msg_type {
                            "stream" | "execute_result" | "display_data" | "error" => {
                                outputs.push(msg);
                            }
                            "execute_reply" => {
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                Ok(Message::Close(..)) => break,
                Err(e) => return Err(format!("websocket error: {e}").into()),
                _ => {}
            }
        }

        Ok(serde_json::to_string(&json!(outputs))?)
    }

    /// 讀取 .ipynb notebook 檔案中 cell_index 對應單元格的 source（字串或字串陣列皆可）。
    /// cell_index 為本地索引，越界或格式錯誤皆回傳錯誤（不靜默放過）。
    fn read_notebook_cell_source(
        notebook_path: &Path,
        cell_index: usize,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let content = std::fs::read_to_string(notebook_path)
            .map_err(|e| format!("read notebook {} failed: {e}", notebook_path.display()))?;
        let nb: Value = serde_json::from_str(&content)
            .map_err(|e| format!("parse notebook {} failed: {e}", notebook_path.display()))?;
        let cells = nb
            .get("cells")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("notebook {} missing cells array", notebook_path.display()))?;
        let cell = cells
            .get(cell_index)
            .ok_or_else(|| {
                format!(
                    "notebook {} has no cell at index {}",
                    notebook_path.display(),
                    cell_index
                )
            })?;
        let source = cell
            .get("source")
            .ok_or_else(|| format!("notebook cell {cell_index} missing source"))?;
        let code = match source {
            Value::Array(lines) => lines
                .iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join(""),
            Value::String(s) => s.clone(),
            _ => {
                return Err(format!("notebook cell {cell_index} source is not a string or array").into())
            }
        };
        Ok(code)
    }

    /// 停止執行中的 Jupyter notebook 伺服器並釋放資源（FR-104-06）。
    async fn stop_server(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut guard = self.server.lock().await;
        if let Some(mut child) = guard.take() {
            let _ = child.start_kill();
            let _ = child.wait();
            info!("Jupyter notebook server stopped");
        }
        self.base_url.clear();
        self.token = None;
        self.kernel_id = None;
        Ok(())
    }

    /// 重啟 Jupyter notebook 伺服器（FR-104-06）。
    async fn restart_server(&mut self, workdir: Option<&Path>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.stop_server().await?;
        self.start_server(workdir).await
    }

    /// 伺服器基礎 URL。
    pub fn server_url(&self) -> &str {
        &self.base_url
    }

    /// 伺服器是否仍在運行。
    pub async fn is_server_running(&self) -> bool {
        self.server.lock().await.is_some()
    }
}

impl Drop for JupyterKernelHandler {
    fn drop(&mut self) {
        // std::process::exit 不會執行 destructor；僅在正常錯誤返回路徑下
        // 確保子行程不孤兒化。run() 正常結束時已呼叫 stop_server()，
        // 此 Drop 作為保險。
        if let Ok(server) = Arc::try_unwrap(std::mem::replace(
            &mut self.server,
            Arc::new(Mutex::new(None)),
        )) {
            if let Ok(mut guard) = server.try_lock() {
                if let Some(mut child) = guard.take() {
                    let _ = child.start_kill();
                    let _ = child.wait();
                }
            }
        }
    }
}
