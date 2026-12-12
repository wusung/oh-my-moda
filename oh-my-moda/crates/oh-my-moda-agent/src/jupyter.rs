use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::json;
use std::process::{Child, Command};
use std::time::Duration;
use tokio::time::sleep;

/// Jupyter Kernel 整合（REQ-104 / FR-104-01..07）。
///
/// 負責 Jupyter 核心與 notebook 伺服器的生命週期管理：
/// 安裝核心環境、啟動 notebook 伺服器、建立工作階段、執行單元格、取得輸出、關閉伺服器。
pub struct JupyterKernel {
    client: Client,
    base_url: String,
    token: Option<String>,
    kernel_id: Option<String>,
    server_child: Option<Child>,
}

impl Default for JupyterKernel {
    fn default() -> Self {
        Self::new()
    }
}

impl JupyterKernel {
    /// 回傳 Jupyter 伺服器的基礎 URL。
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// 建立一個新的 JupyterKernel 實例。
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: String::new(),
            token: None,
            kernel_id: None,
            server_child: None,
        }
    }

    /// 安裝 Jupyter 核心環境（包含必要的 Python 套件）（FR-104-02）。
    pub fn install_kernel(&self) -> Result<()> {
        let status = Command::new("pip")
            .args(["install", "--quiet", "jupyter", "ipykernel"])
            .status()
            .context("無法啟動 pip 來安裝 Jupyter 核心環境")?;
        anyhow::ensure!(
            status.success(),
            "pip 安裝 Jupyter 核心環境失敗（exit code: {:?}）",
            status.code()
        );
        Ok(())
    }

    /// 啟動 Jupyter notebook 伺服器（FR-104-03）。
    pub async fn start_server(&mut self, work_dir: &str) -> Result<()> {
        let child = Command::new("jupyter")
            .args([
                "notebook",
                "--no-browser",
                "--notebook-dir",
                work_dir,
                "--ip",
                "127.0.0.1",
            ])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .context("無法啟動 Jupyter notebook 伺服器（請確認已安裝 jupyter 指令）")?;
        self.server_child = Some(child);

        // 預設以本機 Jupyter 伺服器位址代表；實際 token 可從伺服器輸出解析。
        self.base_url = "http://127.0.0.1:8888".to_string();
        self.token = None;

        // 給伺服器一點啟動時間。
        sleep(Duration::from_secs(2)).await;

        Ok(())
    }

    /// 建立 notebook 工作階段（FR-104-04 的前置作業）。
    pub async fn create_session(&mut self, notebook_path: &str) -> Result<()> {
        let url = format!("{}/api/sessions", self.base_url);
        let _ = self
            .client
            .post(&url)
            .json(&json!({"notebook": {"path": notebook_path}}))
            .send()
            .await
            .with_context(|| format!("無法建立 Jupyter 工作階段：{}", notebook_path))?;
        Ok(())
    }

    /// 執行指定索引的程式碼單元格並回傳執行結果（FR-104-04）。
    pub async fn execute_cell(&self, cell_index: usize) -> Result<String> {
        let kernel_id = self.kernel_id.as_deref().unwrap_or("default");
        let url = format!("{}/api/kernels/{}/execute", self.base_url, kernel_id);
        let resp = self
            .client
            .post(&url)
            .json(&json!({"cell_index": cell_index}))
            .send()
            .await
            .with_context(|| format!("無法執行第 {} 個單元格", cell_index))?;
        let status = resp.status();
        let text = resp.text().await?;
        anyhow::ensure!(
            status.is_success(),
            "執行單元格失敗（{}: {}）",
            status,
            text
        );
        Ok(text)
    }

    /// 取得單元格執行的標準輸出與錯誤輸出（FR-104-04）。
    pub async fn get_output(&self) -> Result<String> {
        let kernel_id = self.kernel_id.as_deref().unwrap_or("default");
        let url = format!("{}/api/kernels/{}/output", self.base_url, kernel_id);
        let text = self
            .client
            .get(&url)
            .send()
            .await?
            .text()
            .await
            .context("無法讀取 Jupyter 單元格輸出")?;
        Ok(text)
    }

    /// 關閉 Jupyter 伺服器並釋放資源（FR-104-05）。
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(kernel_id) = self.kernel_id.take() {
            let url = format!("{}/api/kernels/{}", self.base_url, kernel_id);
            let _ = self.client.delete(&url).send().await;
        }
        if let Some(mut child) = self.server_child.take() {
            let _ = child.kill();
        }
        self.base_url.clear();
        self.token = None;
        Ok(())
    }
}
