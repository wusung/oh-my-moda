//! `--remote-control-client`（REQ-208）；互動模式斷線後自動重連並接回原對話（REQ-395 FR-395-02）。

use super::protocol::{self, Frame};
use anyhow::{bail, Context, Result};
use oh_my_moda_cli::remote_conversations::greeting::{self, Origin};
use oh_my_moda_cli::remote_retry::Retry;
use std::collections::VecDeque;
use std::io::{ErrorKind, Write as _};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::TcpStream;

/// TCP connect timeout for `--remote-control-client` (NFR-208-01).
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Remote control client (REQ-208).
pub struct RemoteControlClient {
    server_addr: String,
}

impl RemoteControlClient {
    pub fn new(server_addr: String) -> Self {
        Self { server_addr }
    }

    /// Connect to the server, authenticate, and interact with the session.
    ///
    /// The client key is read from the `OMMD_REMOTE_KEY` environment variable
    /// (legacy `OMD_REMOTE_KEY` honored with a warning). If it is not set an
    /// empty key is sent, so the attempt still proceeds and the server rejects
    /// it (AC-208-03).
    ///
    /// `initial` (the positional prompt) is sent as the first input. With
    /// `one_shot` (`--print`) the client sends only `initial`, prints the
    /// complete reply and returns without reading stdin; an error reply or a
    /// connection lost before the end of the reply is an error.
    pub async fn connect(&self, initial: Option<String>, one_shot: bool) -> Result<()> {
        let key = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_KEY").unwrap_or_default();
        let (link, session) = Link::dial(&self.server_addr, &key).await?;
        println!("Connected to remote control session: {session}");
        let _ = std::io::stdout().flush();
        // 協議以行為單位：多行 prompt 逐行送出，每行各有一則回覆。
        let inputs = initial.iter().flat_map(|p| p.lines()).map(|line| line.trim().to_string()).collect();
        if one_shot {
            self.print_replies(link, inputs).await
        } else {
            self.interact(link, &key, inputs).await
        }
    }

    async fn print_replies(&self, mut link: Link, inputs: VecDeque<String>) -> Result<()> {
        for input in inputs {
            match link.exchange(&input).await? {
                Reply::Done => {}
                Reply::Error => bail!("the server replied with an error"),
                Reply::Disconnected | Reply::TakenOver => {
                    bail!("{} disconnected before the reply was complete", self.server_addr)
                }
            }
        }
        Ok(())
    }

    /// 逐行送出 `inputs` 與標準輸入，直到標準輸入結束、無法重連或對話被接管。
    async fn interact(&self, mut link: Link, key: &str, mut inputs: VecDeque<String>) -> Result<()> {
        // 代號只留在這個行程的記憶體。
        let (_, mut code) = link.conversation(None).await?;
        let mut stdin = BufReader::new(tokio::io::stdin()).lines();
        loop {
            let input = match inputs.pop_front() {
                Some(input) => Some(input),
                None => tokio::select! {
                    line = stdin.next_line() => match line? {
                        Some(line) => Some(line.trim().to_string()),
                        None => return Ok(()),
                    },
                    // 沒有輸入時伺服器只會送來接管通知，或是連線中斷。
                    () = link.readable() => None,
                },
            };
            let reply = match &input {
                Some(input) => link.exchange(input).await?,
                None => link.read_reply().await?,
            };
            match reply {
                Reply::Done | Reply::Error => {}
                Reply::TakenOver => {
                    eprintln!("這段對話已由另一條連線接管，連線結束。");
                    return Ok(());
                }
                Reply::Disconnected => {
                    let Some(next) = self.reconnect(key, &code).await else { return Ok(()) };
                    (link, code) = next;
                    if input.is_some() {
                        eprintln!("最後一則訊息的回覆沒有收完；需要時請重新輸入。");
                    }
                }
            }
        }
    }

    /// 斷線之後重試，直到接上伺服器；放棄時說明原因並回傳 `None`。
    async fn reconnect(&self, key: &str, code: &str) -> Option<(Link, String)> {
        eprintln!("正在重新連線…");
        let mut retry = Retry::new(Instant::now());
        loop {
            // 伺服器沒有回應時，整次嘗試也要有期限。
            let attempt = tokio::time::timeout(CONNECT_TIMEOUT, self.resume(key, code)).await;
            let error = match attempt.unwrap_or_else(|_| bail_timeout(&self.server_addr)) {
                Ok((link, origin, code)) => {
                    eprintln!("{}", if origin == Origin::Resumed { "已重新連線，接回原對話。" } else { "無法接回原對話，已開新對話。" });
                    return Some((link, code));
                }
                Err(error) => error,
            };
            let refused = error.chain().any(|cause| {
                cause.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == ErrorKind::ConnectionRefused)
            });
            let delay = if error.is::<Rejected>() { None } else { retry.after_failure(refused, Instant::now()) };
            let Some(delay) = delay else {
                eprintln!("無法重新連線：{error:#}");
                return None;
            };
            tokio::time::sleep(delay).await;
        }
    }

    async fn resume(&self, key: &str, code: &str) -> Result<(Link, Origin, String)> {
        let (mut link, _) = Link::dial(&self.server_addr, key).await?;
        let (origin, code) = link.conversation(Some(code)).await?;
        Ok((link, origin, code))
    }
}

fn bail_timeout<T>(addr: &str) -> Result<T> {
    bail!("Failed to connect to {addr}: timed out after {}s", CONNECT_TIMEOUT.as_secs())
}

/// 伺服器拒絕金鑰；重試不會有不同的結果。
#[derive(Debug)]
struct Rejected(String);

impl std::fmt::Display for Rejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Rejected {}

/// How one exchange with the server ended.
#[derive(Debug, PartialEq, Eq)]
enum Reply {
    Done,
    Error,
    Disconnected,
    TakenOver,
}

/// 一條已通過授權的連線。
struct Link {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

impl Link {
    /// 連線並通過授權；回傳伺服器的會話名稱。
    async fn dial(addr: &str, key: &str) -> Result<(Self, String)> {
        let stream = match tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(addr)).await {
            Ok(stream) => stream.with_context(|| format!("Failed to connect to {addr}"))?,
            Err(_) => return bail_timeout(addr),
        };
        super::keepalive::enable(&stream);
        let (read_half, mut writer) = stream.into_split();
        let mut reader = BufReader::new(read_half);
        writer.write_all(format!("AUTH {key}\n").as_bytes()).await?;

        let mut response = String::new();
        reader.read_line(&mut response).await?;
        let response = response.trim();
        if response.is_empty() {
            bail!("authentication failed: {addr} closed the connection during the handshake");
        }
        if response != "OK" && !response.starts_with("OK ") {
            let hint = if key.is_empty() { " (OMMD_REMOTE_KEY is not set)" } else { "" };
            let message = format!("authentication failed: server rejected the key ({response}){hint}");
            return Err(Rejected(message).into());
        }
        let session = response.trim_start_matches("OK").trim().to_string();
        Ok((Self { reader, writer }, session))
    }

    /// 開新對話，或以 `code` 接回；回傳結果與之後使用的代號。
    async fn conversation(&mut self, code: Option<&str>) -> Result<(Origin, String)> {
        self.writer.write_all(greeting::request(code).as_bytes()).await?;
        let mut line = String::new();
        self.reader.read_line(&mut line).await?;
        // 錯誤訊息不含收到的內容，其中可能有代號。
        let (origin, code) = greeting::parse_answer(&line)
            .context("the server did not answer the conversation request; use the same ommd version on both sides")?;
        Ok((origin, code.to_string()))
    }

    /// 等到有資料可讀或連線中斷；不取走資料，可以隨時取消。
    async fn readable(&mut self) {
        let _ = self.reader.fill_buf().await;
    }

    /// Send one input line and print the whole reply.
    async fn exchange(&mut self, input: &str) -> Result<Reply> {
        if input.is_empty() {
            return Ok(Reply::Done);
        }
        // 寫入失敗時對方可能已送來接管通知，仍要讀完。
        let _ = self.writer.write_all(format!("{input}\n").as_bytes()).await;
        self.read_reply().await
    }

    /// Print one reply. A lost connection is reported on stderr (NFR-208-04).
    async fn read_reply(&mut self) -> Result<Reply> {
        loop {
            // 連線被重設（例如伺服器行程結束）與正常關閉同樣視為斷線。
            match protocol::read_frame(&mut self.reader).await.unwrap_or(Frame::Disconnected) {
                Frame::Text(line) => {
                    // D-350：stdin 可以沒有盡頭，回覆沒人讀就結束。
                    let mut out = std::io::stdout();
                    oh_my_moda_out::exit_on_broken_pipe(writeln!(out, "{line}").and_then(|()| out.flush()))?;
                }
                Frame::End { ok } => return Ok(if ok { Reply::Done } else { Reply::Error }),
                Frame::TakenOver => return Ok(Reply::TakenOver),
                Frame::Disconnected => break,
            }
        }
        eprintln!("Remote control server disconnected");
        Ok(Reply::Disconnected)
    }
}
