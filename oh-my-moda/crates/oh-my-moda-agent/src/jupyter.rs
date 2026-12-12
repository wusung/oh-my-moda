//! Jupyter Kernel 整合（REQ-104 / FR-104-01..07）。
//!
//! 負責 Jupyter 核心與 notebook 伺服器的生命週期管理：
//! 安裝核心環境、啟動 notebook 伺服器、建立工作階段、執行單元格、取得輸出、關閉伺服器。
//!
//! FR-104-04：`execute_cell` 透過標準 Jupyter Notebook 協定的 websocket
//! `/api/kernels/{id}/channels` 發送 `execute_request`（內含 `code`）；
//! `cell_index` 僅作為本地 notebook 索引，不進協定請求體。

use anyhow::{Context, Result};
use futures::{sink::SinkExt, stream::StreamExt};
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::time::sleep;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use url::Url;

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
    /// 回傳 Jupyter 伺服器的基礎 URL（從伺服器啟動輸出解析，不硬編碼）。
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
}

impl Drop for JupyterKernel {
    fn drop(&mut self) {
        // std::process::exit 不會執行 destructor；由 async_main 正常 return 時，
        // JupyterKernel 被 drop 時須將伺服器子行程殺掉，釋放資源（AC-104-05）。
        if let Some(mut child) = self.server_child.take() {
            let _ = child.kill();
        }
    }
}

/// 安裝 Jupyter 核心環境（包含必要的 Python 套件）（FR-104-02）。
pub async fn install_kernel(&self) -> Result<()> {
    let status = Command::new("pip")
        .args(["install", "--quiet", "jupyter", "ipykernel"])
        .status()
        .await
        .context("無法啟動 pip 來安裝 Jupyter 核心環境")?;
    anyhow::ensure!(
        status.success(),
        "pip 安裝 Jupyter 核心環境失敗（exit code: {:?}）",
        status.code()
    );
    Ok(())
}

/// 啟動 Jupyter notebook 伺服器（FR-104-03）。
/// 帶 `--NotebookApp.token=`（空 token＝不啟用 token 認證），從伺服器
/// 輸出解析實際監聽埠與 token（base_url 不硬編碼），並驗證埠可達
/// 後再視為伺服器已啟動。
pub async fn start_server(&mut self, work_dir: &str) -> Result<()> {
    let mut child = Command::new("jupyter")
        .args([
            "notebook",
            "--no-browser",
            "--notebook-dir",
            work_dir,
            "--ip",
            "127.0.0.1",
            "--NotebookApp.token=",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .context("無法啟動 Jupyter notebook 伺服器（請確認已安裝 jupyter 指令）")?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();

    // 耗盡 stdout，避免子行程因管道滿而阻塞；內容不解析。
    let _stdout_task = tokio::spawn(async move {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
            line.clear();
        }
    });

    // 從 stderr 解析伺服器實際監聽埠與 token（base_url 不硬編碼）。
    let (port, token) = parse_server_endpoint(stderr).await?;
    self.token = token;
    self.base_url = format!("http://127.0.0.1:{port}");
    self.server_child = Some(child);

    // 驗證埠可達，再視為伺服器已啟動。
    wait_port_reachable(port)
        .await
        .with_context(|| format!("Jupyter 伺服器埠 {port} 在逾時內未可達"))?;

    Ok(())
}

/// 建立 notebook 工作階段（FR-104-04 的前置作業）。
/// 檢查 HTTP 狀態碼，並將回傳的 kernel_id 寫回 self.kernel_id。
pub async fn create_session(&mut self, notebook_path: &str) -> Result<()> {
    let url = format!("{}/api/sessions", self.base_url);
    let mut req = self
        .client
        .post(&url)
        .json(&json!({"notebook": {"path": notebook_path}}));
    if let Some(token) = &self.token {
        req = req.query(&[("token", token)]);
    }
    let resp = req
        .send()
        .await
        .with_context(|| format!("無法建立 Jupyter 工作階段：{notebook_path}"))?;
    let status = resp.status();
    anyhow::ensure!(
        status.is_success(),
        "建立 Jupyter 工作階段失敗（HTTP {status}）：{notebook_path}"
    );
    let body: Value = resp
        .json()
        .await
        .with_context(|| format!("工作階段回應無法解析為 JSON：{notebook_path}"))?;
    if let Some(kid) = body.get("kernel").and_then(|k| k.get("id")).and_then(|v| v.as_str()) {
        self.kernel_id = Some(kid.to_string());
    }
    Ok(())
}

/// 執行指定索引的程式碼單元格並回傳執行結果（FR-104-04）。
/// 透過標準 Jupyter Notebook 協定的 websocket `/api/kernels/{id}/channels`
/// 發送 `execute_request`（內含 `code`）；`cell_index` 僅作為本地
/// notebook 索引，不進協定請求體。輸出透過 websocket 的
/// `execute_result`、`display_data`、`stream`、`error` 訊息接收。
pub async fn execute_cell(&self, cell_index: usize, code: &str) -> Result<String> {
    let _ = cell_index; // 本地 notebook 索引；不進協定請求體（FR-104-04）。
    let kernel_id = self
        .kernel_id
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("未建立 Jupyter 工作階段（kernel_id 為空）"))?;
    let mut ws_url = format!("{}/api/kernels/{kernel_id}/channels", self.base_url);
    if let Some(token) = &self.token {
        ws_url = format!("{ws_url}?token={token}");
    }
    let ws_url = Url::parse(&ws_url).with_context(|| format!("無效的 Jupyter websocket URL：{ws_url}"))?;
    let (mut ws_stream, _) = connect_async(ws_url.as_str())
        .await
        .with_context(|| format!("無法連線 Jupyter kernel websocket：{ws_url}"))?;
    let request = build_execute_request(code);
    ws_stream
        .send(Message::Text(request))
        .await
        .with_context(|| "傳送 execute_request 到 Jupyter kernel 失敗")?;
    let mut output = String::new();
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(30), ws_stream.next())
            .await
            .with_context(|| "等待 Jupyter 執行結果逾時")?
            .with_context(|| "Jupyter kernel websocket 已關閉")?;
        match msg {
            Message::Text(text) => {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    let msg_type = v.get("msg_type").and_then(|v| v.as_str()).unwrap_or("");
                    let content = v.get("content").cloned().unwrap_or(Value::Null);
                    match msg_type {
                        "stream" => {
                            if let Some(t) = content.get("text").and_then(|v| v.as_str()) {
                                output.push_str(t);
                            }
                        }
                        "execute_result" => {
                            if let Some(t) = content
                                .get("data")
                                .and_then(|d| d.get("text/plain"))
                                .and_then(|v| v.as_str())
                            {
                                output.push_str(t);
                            }
                        }
                        "display_data" => {
                            if let Some(t) = content
                                .get("data")
                                .and_then(|d| d.get("text/plain"))
                                .and_then(|v| v.as_str())
                            {
                                output.push_str(t);
                            }
                        }
                        "error" => {
                            let ename = content
                                .get("ename")
                                .and_then(|v| v.as_str())
                                .unwrap_or("error");
                            let evalue = content
                                .get("evalue")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            return Err(anyhow::anyhow!("Jupyter 執行錯誤：{ename} {evalue}"));
                        }
                        "status" => {
                            if content
                                .get("execution_state")
                                .and_then(|v| v.as_str())
                                == Some("idle")
                            {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
            }
            Message::Close(..) => break,
            _ => {}
        }
    }
    if output.is_empty() {
        Ok("(no output)".to_string())
    } else {
        Ok(output)
    }
}

/// 取得單元格執行的標準輸出與錯誤輸出（FR-104-04）。
pub async fn get_output(&self) -> Result<String> {
    let kernel_id = self.kernel_id.as_deref().unwrap_or("default");
    let mut url = format!("{}/api/kernels/{kernel_id}/output", self.base_url);
    if let Some(token) = &self.token {
        url = format!("{url}?token={token}");
    }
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
        let mut url = format!("{}/api/kernels/{kernel_id}", self.base_url);
        if let Some(token) = &self.token {
            url = format!("{url}?token={token}");
        }
        let _ = self.client.delete(&url).send().await;
    }
    if let Some(mut child) = self.server_child.take() {
        let _ = child.kill();
    }
    self.base_url.clear();
    self.token = None;
    Ok(())
}

/// 保持 process 存活，使 Jupyter 伺服器於運行期間可被連線（AC-104-01／06）。
/// 等待使用者按下 Ctrl-C；收到後正常關閉伺服器（stop 會刪除 kernel、kill 子行程）。
/// async_main 接著正常返回，JupyterKernel drop 時 server_child 已為 None，不會重複 kill。
pub async fn keep_alive(&mut self) -> Result<()> {
    tokio::signal::ctrl_c()
        .await
        .context("等待 Ctrl-C 中斷訊號失敗")?;
    self.stop().await
}

/// 從 Jupyter 伺服器 stderr 輸出中解析監聽埠與 token。
/// 傳回 (埠，token)。逾時 15 秒仍未找到則回錯誤。
async fn parse_server_endpoint(mut stderr: tokio::process::ChildStderr) -> Result<(u16, Option<String>)> {
    let mut reader = BufReader::new(stderr);
    let mut line = String::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    while std::time::Instant::now() < deadline {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => break, // EOF
            Ok(_) => {
                if let Some(endpoint) = extract_endpoint(&line) {
                    return Ok(endpoint);
                }
            }
            Err(_) => break,
        }
    }
    Err(anyhow::anyhow!("未從 Jupyter 伺服器輸出解析到監聽埠"))
}

/// 從單行輸出中解析 `http://127.0.0.1:<port>[?token=<token>]`。
fn extract_endpoint(line: &str) -> Option<(u16, Option<String>)> {
    let marker = "127.0.0.1:";
    let pos = line.find(marker)?;
    let start = pos + marker.len();
    let end = line[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .count();
    let port: u16 = line[start..start + end].parse().ok()?;
    let token = line.find("?token=").map(|t| {
        let start = t + "?token=".len();
        let end = line[start..]
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '"' && *c != '\'')
            .count();
        line[start..start + end].to_string()
    });
    Some((port, token))
}

/// 驗證埠可達：重試連線，成功即回傳。
async fn wait_port_reachable(port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    for _ in 0..50 {
        if TcpStream::connect(&addr).await.is_ok() {
            return Ok(());
        }
        sleep(Duration::from_millis(200)).await;
    }
    Err(anyhow::anyhow!("埠 {addr} 在逾時內未可達"))
}

/// 建構 Jupyter 協定的 execute_request 訊息（JSON 字串）。
/// `cell_index` 僅作為本地 notebook 索引參考，不放入協定請求體（FR-104-04）。
fn build_execute_request(code: &str) -> String {
    let msg = json!({
        "header": {
            "msg_id": uuid::Uuid::new_v4().to_string(),
            "username": "ommd",
            "session": uuid::Uuid::new_v4().to_string(),
            "msg_type": "execute_request",
            "msg_version": "5.1",
        },
        "metadata": {},
        "content": {
            "code": code,
            "store_history": true,
            "user_expressions": {},
            "allow_stdin": false,
            "stop_on_error": true,
        },
        "buffers": [],
    });
    serde_json::to_string(&msg).expect("execute_request 序列化不應失敗")
}
