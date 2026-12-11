use oh_my_moda_config::settings::Settings;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{error, info, warn};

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
    /// notebook 伺服器基礎 URL
    base_url: String,
}

impl JupyterKernelHandler {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self {
            settings,
            server: Arc::new(Mutex::new(None)),
            workdir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            port: 8888,
            base_url: String::new(),
        }
    }

    /// 進入 Jupyter 整合模式：安裝核心環境、啟動 notebook 伺服器，並保持運行。
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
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

        // 保持運行直到伺服器結束，由外部呼叫者（app.rs）決定退出時機。
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            if !self.is_server_running().await {
                warn!("Jupyter notebook server is no longer running");
                break;
            }
        }

        Ok(())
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
    async fn start_server(&self, workdir: Option<&Path>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let dir = workdir.unwrap_or(&self.workdir);
        info!("Starting Jupyter notebook server in {}", dir.display());

        // 檢查 jupyter 執行檔是否存在
        if Command::new("jupyter").arg("--version").output().is_err() {
            return Err("jupyter executable not found; run install_jupyter_core first".into());
        }

        let mut child = Command::new("jupyter")
            .args([
                "notebook",
                "--no-browser",
                "--ip=127.0.0.1",
                &format!("--port={}", self.port),
                &format!("--notebook-dir={}", dir.display()),
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        // 簡單等待伺服器啟動（實際應輪詢 /api 端點確認就緒）
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        self.base_url = format!("http://127.0.0.1:{}", self.port);
        {
            let mut guard = self.server.lock().await;
            *guard = Some(child);
        }

        info!("Jupyter notebook server started at {}", self.base_url);
        Ok(())
    }

    /// 停止執行中的 Jupyter notebook 伺服器並釋放資源（FR-104-06）。
    async fn stop_server(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut guard = self.server.lock().await;
        if let Some(mut child) = guard.take() {
            let _ = child.start_kill();
            let _ = child.wait();
            info!("Jupyter notebook server stopped");
        }
        self.base_url.clear();
        Ok(())
    }

    /// 重啟 Jupyter notebook 伺服器（FR-104-06）。
    async fn restart_server(&self, workdir: Option<&Path>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.stop_server().await?;
        self.start_server(workdir).await
    }

    /// 在指定 notebook 的單元格索引處執行程式碼並取得執行結果（stdout＋stderr；FR-104-04／FR-104-05）。
    ///
    /// 實際的 Jupyter REST API（/api/sessions、/api/execute）整合點預留於此；reqwest
    /// 已在 agent crate 依賴中，可於後續階段接入即時串流輸出。
    pub async fn execute_cell(
        &self,
        notebook_path: &Path,
        cell_index: usize,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if self.base_url.is_empty() {
            return Err("Jupyter server is not running; start it first".into());
        }
        Err(format!(
            "execute_cell for {:?} cell {} not yet wired to Jupyter REST API",
            notebook_path, cell_index
        )
        .into())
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
