//! 背景工作階段與 `attach` 之間的本機 IPC（Unix Domain Socket，REQ-036
//! FR-036-20：端點只允許同一個使用者，放在使用者目錄，目錄 0700、
//! 端點 0600，不得監聽網路連接埠）。
//!
//! 協議：雙向 JSON 行幀，每行一個物件。
//!
//! 客戶端（`ommd attach`）→ 背景行程：
//!   {"type":"prompt","text":"<prompt>"}        送出一個新 prompt（或第一個 prompt）
//!   {"type":"approve","tool_use_id":"<id>"}     核准等待中的工具呼叫
//!   {"type":"deny","tool_use_id":"<id>"}        拒絕等待中的工具呼叫
//!   {"type":"status"}                           查詢當前狀態
//!
//! 背景行程 → 客戶端（廣播給所有連線的客戶端）：
//!   {"type":"output","text":"<text>"}           終端輸出（模型回覆、工具結果等）
//!   {"type":"status","status":"...","waiting_for":"..."}  狀態變更
//!   {"type":"approval_request","tool":"...","shown":"...","tool_use_id":"..."}  需要核准
//!   {"type":"end","ok":true}                    回合結束（連線保持，等待下一個 prompt）
//!
//! 多個客戶端可同時連線，畫面同步；任一客戶端都可輸入。

use super::store::BackgroundSessionStore;
use super::trust::{link, LinkKind};
use serde::{Deserialize, Serialize};
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::unix::OwnedWriteHalf;
use tokio::net::UnixListener;
use tokio::sync::{broadcast, mpsc};
use tokio::sync::Mutex as TokioMutex;
use tokio::task;

/// 背景工作階段紀錄中的 IPC 端點路徑。
pub(crate) const IPC_SUFFIX: &str = ".sock";

/// 背景行程與客戶端之間的訊息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub(crate) enum IpcMsg {
    /// 客戶端 → 伺服器：送出 prompt。
    Prompt { text: String },
    /// 客戶端 → 伺服器：核准等待中的工具呼叫。
    Approve { tool_use_id: String },
    /// 客戶端 → 伺服器：拒絕等待中的工具呼叫。
    Deny { tool_use_id: String },
    /// 客戶端 → 伺服器：查詢狀態。
    StatusQuery,
    /// 伺服器 → 客戶端：終端輸出。
    Output { text: String },
    /// 伺服器 → 客戶端：狀態變更。
    Status { status: String, waiting_for: Option<String> },
    /// 伺服器 → 客戶端：需要核准的工具呼叫。
    ApprovalRequest {
        tool: String,
        shown: String,
        tool_use_id: String,
    },
    /// 伺服器 → 客戶端：回合結束。
    End { ok: bool },
}

/// `AgenticLoop` 中使用的 IPC 端點：發送訊息給客戶端、接收來自客戶端的訊息。
pub(crate) struct BgIpc {
    /// 廣播給所有連線客戶端的發送端。
    pub tx: broadcast::Sender<IpcMsg>,
    /// 從客戶端接收訊息的通道（背景行程的 agent loop 讀取此處取得 prompt／核准回答）。
    pub rx: TokioMutex<mpsc::UnboundedReceiver<IpcMsg>>,
    /// 是否為背景工作階段行程（由啟動時 `take_link()` 讀入的 `LINK` 判定；環境變數已移除）。
    pub is_background: bool,
}

impl BgIpc {
    pub(crate) fn new() -> (Self, mpsc::UnboundedSender<IpcMsg>, broadcast::Sender<IpcMsg>) {
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<IpcMsg>();
        let (evt_tx, _evt_rx) = broadcast::channel::<IpcMsg>(128);
        let ipc = Self {
            tx: evt_tx.clone(),
            rx: TokioMutex::new(cmd_rx),
            is_background: link(LinkKind::Worker).is_some(),
        };
        (ipc, cmd_tx, evt_tx)
    }

    /// 送出輸出給所有客戶端。
    pub(crate) fn output(&self, text: &str) {
        let _ = self.tx.send(IpcMsg::Output { text: text.to_string() });
    }

    /// 送出狀態變更給所有客戶端。
    pub(crate) fn status(&self, status: &str, waiting_for: Option<&str>) {
        let _ = self.tx.send(IpcMsg::Status {
            status: status.to_string(),
            waiting_for: waiting_for.map(|s| s.to_string()),
        });
    }

    /// 送出核准請求給所有客戶端。
    pub(crate) fn approval_request(&self, tool: &str, shown: &str, tool_use_id: &str) {
        let _ = self.tx.send(IpcMsg::ApprovalRequest {
            tool: tool.to_string(),
            shown: shown.to_string(),
            tool_use_id: tool_use_id.to_string(),
        });
    }

    /// 送出回合結束給所有客戶端。
    pub(crate) fn end(&self, ok: bool) {
        let _ = self.tx.send(IpcMsg::End { ok });
    }

    /// 背景行程是否已啟動（環境變數 `OMMD_BG_WORKER` 設定）。
    pub(crate) fn is_background(&self) -> bool {
        self.is_background
    }
}

/// 背景行程的 IPC 伺服器：監聽 Unix Domain Socket，接受多條連線，將收到的
/// 客戶端訊息轉送到 `cmd_tx`（供背景行程的 agent loop 讀取），並將背景行程
/// 的 `evt_rx` 訊息廣播給所有客戶端。（僅 Unix；Windows 無此端點。）
#[cfg(unix)]
pub(crate) struct IpcServer {
    /// Socket 路徑。
    path: PathBuf,
    /// 已綁定的 Unix listener（由 `bind` 建立，`serve` 複用，不可重複 bind）。
    listener: UnixListener,
    /// 送往背景行程 agent loop 的訊息發送端。
    cmd_tx: mpsc::UnboundedSender<IpcMsg>,
    /// 背景行程事件的廣播接收端（訂閱 `BgIpc.tx`）。
    evt_rx: TokioMutex<broadcast::Receiver<IpcMsg>>,
}

#[cfg(unix)]
impl IpcServer {
    /// 建立伺服器並綁定 socket。`store` 用於決定 socket 所在目錄（與記錄
    /// 檔案同目錄，目錄已為 0700）。
    pub(crate) fn bind(
        store: &BackgroundSessionStore,
        id: &str,
        cmd_tx: mpsc::UnboundedSender<IpcMsg>,
        evt_rx: broadcast::Receiver<IpcMsg>,
    ) -> Result<Self, String> {
        let dir = store.dir();
        let path = dir.join(format!("{id}{IPC_SUFFIX}"));
        // 舊 socket 檔若殘留，先移除。
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).map_err(|e| format!("cannot bind IPC socket {path:?}: {e}"))?;
        // 端點檔案權限 0600（FR-036-20）。
        #[cfg(unix)]
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        Ok(Self { path, listener, cmd_tx, evt_rx: TokioMutex::new(evt_rx) })
    }

    /// Socket 路徑，供 attach 客戶端連線。
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// 啟動伺服器迴圈：接受連線、讀取客戶端訊息轉送 `cmd_tx`，並將
    /// 背景行程事件廣播給所有客戶端。此函式不返回（由背景行程的 tokio
    /// runtime 在背景任務中運行）。複用 `bind` 已建立的 listener，不重複綁定。
    pub(crate) async fn serve(self: Arc<Self>, evt_tx: broadcast::Sender<IpcMsg>) {
        let listener = &self.listener;
        let cmd_tx = self.cmd_tx.clone();
        // 接受連線：每條連線 spawn 一個讀取任務（客戶端→伺服器）和一個
        // 廣播任務（伺服器→客戶端，訂閱 evt_tx）。
        loop {
            match listener.accept().await {
                Ok((stream, _addr)) => {
                    let cmd_tx = cmd_tx.clone();
                    let evt_tx = evt_tx.subscribe();
                    let (read_half, write_half) = stream.into_split();
                    let mut reader = BufReader::new(read_half);
                    // 客戶端訊息 → agent loop（使用 read 端）。
                    task::spawn(async move {
                        loop {
                            let mut local_line = String::new();
                            match reader.read_line(&mut local_line).await {
                                Ok(0) => break,
                                Ok(_) => {
                                    let trimmed = local_line.trim().to_string();
                                    if trimmed.is_empty() { continue; }
                                    match serde_json::from_str::<IpcMsg>(&trimmed) {
                                        Ok(msg) => {
                                            let _ = cmd_tx.send(msg);
                                        }
                                        Err(e) => {
                                            eprintln!("Warning: invalid IPC message: {e}");
                                        }
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                    });
                    // 背景行程事件 → 客戶端（使用 write 端）。
                    task::spawn(async move {
                        let mut rx = evt_tx;
                        let mut writer = write_half;
                        while let Ok(msg) = rx.recv().await {
                            let json = match serde_json::to_string(&msg) {
                                Ok(j) => j,
                                Err(_) => continue,
                            };
                            let _ = writer.write_all(format!("{json}\n").as_bytes()).await;
                            let _ = writer.flush().await;
                        }
                    });
                }
                Err(e) => {
                    eprintln!("Warning: IPC accept failed: {e}");
                }
            }
        }
    }
}

/// 附加至背景工作階段的客戶端：連到 Unix Domain Socket，與背景行程交換訊息。（僅 Unix）
#[cfg(unix)]
pub(crate) struct IpcClient {
    path: PathBuf,
}

#[cfg(unix)]
impl IpcClient {
    pub(crate) fn new(path: &Path) -> Self {
        Self { path: path.to_path_buf() }
    }

    /// 連線並執行互動迴圈：讀取 stdin，每行作為 prompt 發送；將來自伺服器的
    /// 訊息印到 stdout/stderr。收到 `ApprovalRequest` 時，等待 stdin 的 y/n 並
    /// 發送 Approve/Deny。 stdin EOF 時結束。
    pub(crate) async fn run(&self) -> std::io::Result<i32> {
        let stream = tokio::net::UnixStream::connect(&self.path).await?;
        let (read_half, mut write_half) = stream.into_split();
        let mut reader = BufReader::new(read_half);
        let stdin = tokio::io::BufReader::new(tokio::io::stdin());
        let mut stdin_lines = std::pin::pin!(stdin.lines());
        let mut pending_approval: Option<String> = None;
        loop {
            tokio::select! {
                biased;
                result = async {
                    let mut local_line = String::new();
                    let n = reader.read_line(&mut local_line).await?;
                    Ok::<(usize, String), std::io::Error>((n, local_line))
                } => {
                    match result {
                        Ok((0, _)) => break,
                        Ok((_, local_line)) => {
                            let trimmed = local_line.trim().to_string();
                            if trimmed.is_empty() { continue; }
                            match serde_json::from_str::<IpcMsg>(&trimmed) {
                                Ok(IpcMsg::Output { text }) => {
                                    print!("{text}");
                                    let _ = std::io::stdout().flush();
                                }
                                Ok(IpcMsg::Status { status, waiting_for }) => {
                                    eprintln!("[status] {status} {:?}", waiting_for);
                                }
                                Ok(IpcMsg::ApprovalRequest { tool, shown, tool_use_id }) => {
                                    eprintln!("\nApproval required for {tool}: {shown}");
                                    eprintln!("Approve? (y/n): ");
                                    let _ = std::io::stderr().flush();
                                    pending_approval = Some(tool_use_id);
                                }
                                Ok(IpcMsg::End { ok }) => {
                                    eprintln!("[turn ended ok={ok}]");
                                }
                                Ok(msg) => {
                                    eprintln!("[ipc] {msg:?}");
                                }
                                Err(e) => {
                                    eprintln!("Warning: invalid IPC message: {e}");
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
                line_result = stdin_lines.next_line() => {
                    match line_result {
                        Ok(Some(input)) => {
                            let text = input.trim().to_string();
                            if text.is_empty() { continue; }
                            if let Some(tool_use_id) = pending_approval.take() {
                                if text == "y" || text == "yes" {
                                    let msg = IpcMsg::Approve { tool_use_id };
                                    let json = serde_json::to_string(&msg).unwrap();
                                    let _ = write_half.write_all(format!("{json}\n").as_bytes()).await;
                                } else if text == "n" || text == "no" {
                                    let msg = IpcMsg::Deny { tool_use_id };
                                    let json = serde_json::to_string(&msg).unwrap();
                                    let _ = write_half.write_all(format!("{json}\n").as_bytes()).await;
                                } else {
                                    eprintln!("Please enter 'y' or 'n'.");
                                    pending_approval = Some(tool_use_id);
                                }
                                let _ = write_half.flush().await;
                            } else {
                                let msg = IpcMsg::Prompt { text };
                                let json = serde_json::to_string(&msg).unwrap();
                                let _ = write_half.write_all(format!("{json}\n").as_bytes()).await;
                                let _ = write_half.flush().await;
                            }
                        }
                        Ok(None) => break,
                        Err(_) => break,
                    }
                }
            }
        }
        Ok(0)
    }

    /// 單次交握：發送一個訊息並讀取一條回覆。
    pub(crate) async fn exchange(&self, msg: &IpcMsg) -> std::io::Result<Option<IpcMsg>> {
        let stream = tokio::net::UnixStream::connect(&self.path).await?;
        let (read_half, mut write_half) = stream.into_split();
        let json = serde_json::to_string(msg).unwrap();
        write_half.write_all(format!("{json}\n").as_bytes()).await?;
        write_half.flush().await?;
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        match reader.read_line(&mut line).await {
            Ok(0) => Ok(None),
            Ok(_) => {
                let trimmed = line.trim().to_string();
                if trimmed.is_empty() {
                    Ok(None)
                } else {
                    serde_json::from_str(&trimmed).map(Some).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                }
            }
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_msg_serialization_roundtrip() {
        let msgs: Vec<IpcMsg> = vec![
            IpcMsg::Prompt { text: "hello".to_string() },
            IpcMsg::Approve { tool_use_id: "call_1".to_string() },
            IpcMsg::Deny { tool_use_id: "call_2".to_string() },
            IpcMsg::StatusQuery,
            IpcMsg::Output { text: "hi".to_string() },
            IpcMsg::Status { status: "waiting".to_string(), waiting_for: Some("permission prompt".to_string()) },
            IpcMsg::ApprovalRequest { tool: "Bash".to_string(), shown: "Bash(rm -rf /)".to_string(), tool_use_id: "call_3".to_string() },
            IpcMsg::End { ok: true },
        ];
        for m in msgs {
            let json = serde_json::to_string(&m).unwrap();
            let back: IpcMsg = serde_json::from_str(&json).unwrap();
            assert_eq!(format!("{m:?}"), format!("{back:?}"));
        }
    }

    #[test]
    fn ipc_socket_path_is_under_store_dir() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let store = BackgroundSessionStore::new(dir.path().to_path_buf());
        let (cmd_tx, _cmd_rx) = mpsc::unbounded_channel::<IpcMsg>();
        let (_evt_tx, evt_rx) = broadcast::channel::<IpcMsg>(16);
        let server = IpcServer::bind(&store, "abc12345", cmd_tx, evt_rx).expect("bind");
        assert!(server.path().starts_with(dir.path()));
        assert!(server.path().file_name().and_then(|n| n.to_str()).map_or(false, |n| n.ends_with(IPC_SUFFIX)));
    }
}

/// `BackgroundIpc` 實作：透過 Unix Domain Socket 與 `attach` 客戶端交握。
#[async_trait::async_trait]
impl oh_my_moda_agent::loop_::BackgroundIpc for BgIpc {
    fn approval_request(&self, tool: &str, shown: &str, tool_use_id: &str) {
        self.approval_request(tool, shown, tool_use_id);
    }

    async fn wait_for_answer(&self, tool_use_id: &str) -> Result<bool, anyhow::Error> {
        loop {
            let msg = {
                let mut rx = self.rx.lock().await;
                match rx.recv().await {
                    Some(msg) => msg,
                    None => return Ok(false), // channel closed
                }
            };
            match msg {
                IpcMsg::Approve { tool_use_id: id } if id == *tool_use_id => return Ok(true),
                IpcMsg::Deny { tool_use_id: id } if id == *tool_use_id => return Ok(false),
                // 不相關的訊息（例如另一個客戶端的 prompt）忽略，繼續等待。
                _ => continue,
            }
        }
    }

    fn output(&self, text: &str) {
        self.output(text);
    }

    fn status(&self, status: &str, waiting_for: Option<&str>) {
        self.status(status, waiting_for);
    }

    fn end(&self, ok: bool) {
        self.end(ok);
    }

    fn is_background(&self) -> bool {
        self.is_background
    }
}

