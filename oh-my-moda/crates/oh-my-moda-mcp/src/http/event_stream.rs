//! HTTP 的 `events/stream` 推送（REQ-261）：開訂閱、收內容，結束後照間隔重新訂閱。
//! 等待期間只持有 `Weak`，連線才能釋放；丟掉回應就會關閉連線，等於取消訂閱，不另外送取消通知。

use super::headers::media_type;
use super::reconnect::LinkState;
use super::response::{frames, read_capped};
use super::session::Session;
use super::{sse, Failure, HttpConnection, MAX_ERROR_BODY_BYTES};
use crate::client::McpClient;
use crate::modern::with_meta;
use crate::reader::Reply;
use crate::subscription::state::{Signal, State};
use crate::subscription::{retry_delay, EventUpdate, MAX_UNCONFIRMED};
use oh_my_moda_model::tls::mcp_redirect_refused;
use reqwest::header::CONTENT_TYPE;
use reqwest::Response;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Weak;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{timeout_at, Instant};

const METHOD: &str = "events/stream";
/// 一次訂閱維持這麼久，下次重新訂閱的間隔就從最短開始。
const STABLE: Duration = Duration::from_secs(30);
/// 超過心跳間隔的這個倍數沒有任何訊息，視為斷線。
const MISSED_HEARTBEATS: u32 = 3;
/// 參數標頭與伺服器目前的事件定義不符。
const HEADER_MISMATCH: i64 = -32020;

/// 一次訂閱如何結束。
enum End {
    /// 照間隔重新訂閱，文字是原因。
    Retry(String),
    /// 重新列出事件後立刻再訂閱一次；仍然不符就停止，文字是原因。
    Refresh(String),
    /// 不再訂閱，文字是原因。
    Stop(String),
    /// 呼叫端已丟棄 `Receiver`。
    Dropped,
}

/// 處理一則訊息的結果。
enum Step {
    Nothing,
    Send(EventUpdate),
    End(End),
}

/// 訂閱到呼叫端丟棄 `Receiver`、連線釋放或訂閱結束為止。
pub(crate) async fn stream_loop(client: Weak<McpClient>, conn: Weak<HttpConnection>, name: String, arguments: Value, tx: mpsc::Sender<EventUpdate>) {
    let mut subscription = Subscription { conn, state: State::new(name, arguments), confirmed: false, tx };
    let (mut attempt, mut unconfirmed, mut refreshed) = (0, 0, false);
    let reason = loop {
        let started = Instant::now();
        subscription.confirmed = false;
        let end = subscription.run().await;
        if subscription.confirmed {
            unconfirmed = 0;
        } else {
            unconfirmed += 1;
        }
        if started.elapsed() >= STABLE {
            (attempt, refreshed) = (0, false);
        }
        match end {
            None | Some(End::Dropped) => return,
            Some(End::Stop(reason)) => break reason,
            Some(End::Refresh(reason)) if refreshed => break reason,
            Some(End::Refresh(_)) => {
                refreshed = true;
                // 失敗時照樣再訂閱一次，由伺服器決定。
                let Some(client) = client.upgrade() else { return };
                let _ = client.list_events().await;
                continue;
            }
            Some(End::Retry(reason)) if unconfirmed >= MAX_UNCONFIRMED => break reason,
            Some(End::Retry(_)) => {}
        }
        tokio::select! {
            _ = tokio::time::sleep(retry_delay(attempt)) => attempt += 1,
            _ = subscription.tx.closed() => return,
        }
    };
    let _ = subscription.tx.send(EventUpdate::Stopped(reason)).await;
}

struct Subscription {
    conn: Weak<HttpConnection>,
    state: State,
    /// 這一次訂閱已得到伺服器確認。
    confirmed: bool,
    tx: mpsc::Sender<EventUpdate>,
}

impl Subscription {
    /// 訂閱一次，直到結束；連線已釋放時為 `None`。呼叫端丟棄 `Receiver` 或連線關閉時立刻結束。
    async fn run(&mut self) -> Option<End> {
        let (stop, disconnected) = {
            let conn = self.conn.upgrade()?;
            (conn.stop.clone(), format!("MCP server '{}' disconnected", conn.server))
        };
        // 先登記再檢查，兩者之間的關閉才不會漏掉。
        let stopped = stop.notified();
        if self.conn.upgrade()?.is_closed() {
            return Some(End::Stop(disconnected));
        }
        let tx = self.tx.clone();
        tokio::select! {
            end = self.subscribe(&disconnected) => end,
            _ = tx.closed() => Some(End::Dropped),
            // 連線已釋放時沒有人要通知；`shutdown()` 才說明原因。
            _ = stopped => self.conn.upgrade().map(|_| End::Stop(disconnected)),
        }
    }

    async fn subscribe(&mut self, disconnected: &str) -> Option<End> {
        // 重連中就等到有結果。
        let mut link = self.conn.upgrade()?.link.subscribe();
        let state = *link.wait_for(|state| *state != LinkState::Reconnecting).await.ok()?;
        if state == LinkState::Failed {
            return Some(End::Stop(disconnected.to_string()));
        }
        let (request, id, session, startup) = {
            let conn = self.conn.upgrade()?;
            let session = conn.snapshot();
            // 重新連線後可能換成舊版的伺服器。
            if !session.modern {
                return Some(End::Stop(format!("MCP server '{}' does not offer events", conn.server)));
            }
            let id = conn.next_id.fetch_add(1, Ordering::SeqCst);
            let body = json!({"jsonrpc": "2.0", "id": id, "method": METHOD, "params": with_meta(self.state.params())});
            (conn.post(&body, &session), id, session, conn.startup)
        };
        let deadline = Instant::now() + startup;
        let resp = match timeout_at(deadline, request.send()).await {
            Err(_) => return Some(End::Retry(self.no_answer(startup)?)),
            Ok(Err(e)) => {
                let refused = mcp_redirect_refused(&e).is_some();
                let reason = self.conn.upgrade()?.send_error(METHOD, e).to_string();
                return Some(if refused { End::Stop(reason) } else { End::Retry(reason) });
            }
            Ok(Ok(resp)) => resp,
        };
        let content_type = resp.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(media_type).unwrap_or_default();
        if resp.status().is_success() && content_type == "text/event-stream" {
            return self.read(resp, id, &session, deadline, startup).await;
        }
        match timeout_at(deadline, self.answer(resp, &content_type, id, &session)).await {
            Ok(end) => end,
            Err(_) => Some(End::Retry(self.no_answer(startup)?)),
        }
    }

    /// 讀到串流結束。確認前的上限是 `deadline`；確認後依心跳判斷是否斷線。
    async fn read(&mut self, mut resp: Response, id: u64, session: &Session, mut deadline: Instant, startup: Duration) -> Option<End> {
        let mut parser = sse::Parser::default();
        loop {
            let chunk = match timeout_at(deadline, resp.chunk()).await {
                Ok(Ok(Some(chunk))) => chunk,
                Ok(_) => return Some(End::Retry(format!("MCP server '{}' closed the event stream", self.conn.upgrade()?.server))),
                Err(_) if self.confirmed => {
                    return Some(End::Retry(format!("MCP server '{}' stopped sending heartbeats", self.conn.upgrade()?.server)));
                }
                Err(_) => return Some(End::Retry(self.no_answer(startup)?)),
            };
            let events = match parser.feed(&chunk) {
                Ok(events) => events,
                Err(e) => return Some(End::Retry(format!("MCP server '{}': {e}", self.conn.upgrade()?.server))),
            };
            let received = !events.is_empty();
            let values = events.iter().filter_map(|event| serde_json::from_str::<Value>(&event.data).ok());
            for frame in values.flat_map(frames) {
                match self.accept(&frame, id, session)? {
                    Step::Nothing => {}
                    Step::Send(update) => self.tx.send(update).await.ok()?,
                    Step::End(end) => return Some(end),
                }
            }
            if received && self.confirmed {
                deadline = Instant::now() + self.state.heartbeat() * MISSED_HEARTBEATS;
            }
        }
    }

    /// 處理一則訊息；連線已釋放時為 `None`。
    fn accept(&mut self, frame: &Value, id: u64, session: &Session) -> Option<Step> {
        let conn = self.conn.upgrade()?;
        let Some(kind) = frame["method"].as_str().and_then(|method| method.strip_prefix("notifications/events/")) else {
            return Some(match conn.handle_frame(frame, Some(id), session) {
                Some(reply) => Step::End(ended(&conn, reply)),
                None => Step::Nothing,
            });
        };
        let params = &frame["params"];
        let target = &params["_meta"]["io.modelcontextprotocol/subscriptionId"];
        let target = target.as_u64().or_else(|| target.as_str().and_then(|s| s.parse().ok()));
        if target.is_some_and(|target| target != id) {
            return Some(Step::Nothing);
        }
        self.confirmed |= kind == "active";
        Some(match self.state.notification(kind, params) {
            Signal::Nothing => Step::Nothing,
            Signal::Update(update) => Step::Send(update),
            Signal::Error(error) => Step::Send(EventUpdate::Error(conn.rpc_error(METHOD, &error).to_string())),
            Signal::Terminated(error) => Step::End(End::Stop(conn.rpc_error(METHOD, &error).to_string())),
        })
    }

    /// 不是 SSE 的回應：錯誤狀態碼、JSON，或其他內容。
    async fn answer(&self, mut resp: Response, content_type: &str, id: u64, session: &Session) -> Option<End> {
        let status = resp.status();
        if !status.is_success() {
            let body = read_capped(&mut resp, MAX_ERROR_BODY_BYTES, None).await;
            let body = body.map(|c| String::from_utf8_lossy(&c.bytes).into_owned()).unwrap_or_default();
            let conn = self.conn.upgrade()?;
            let code = conn.http_rpc_error(&body).map(|(code, _)| code);
            let reason = conn.failure(METHOD, Failure::Status(status.as_u16(), body, None)).to_string();
            return Some(match status.as_u16() {
                408 | 429 | 500..=599 => End::Retry(reason),
                _ if code == Some(HEADER_MISMATCH) => End::Refresh(reason),
                _ => End::Stop(reason),
            });
        }
        let conn = self.conn.upgrade()?;
        if content_type != "application/json" {
            let shown = conn.clean.clean(content_type);
            return Some(End::Stop(format!("MCP server '{}': Unexpected content type: {shown}", conn.server)));
        }
        Some(match conn.read_json(&mut resp, METHOD, id, session, None).await {
            Ok(reply) => ended(&conn, reply),
            Err(failure) => End::Retry(conn.failure(METHOD, failure).to_string()),
        })
    }

    fn no_answer(&self, limit: Duration) -> Option<String> {
        let conn = self.conn.upgrade()?;
        let (server, ms) = (&conn.server, limit.as_millis());
        Some(format!("MCP server '{server}' did not confirm the subscription within {ms} ms (override with MCP_TIMEOUT in milliseconds)"))
    }
}

/// 伺服器以 JSON-RPC 回應結束訂閱。
fn ended(conn: &HttpConnection, reply: Reply) -> End {
    match reply {
        Ok(_) => End::Retry(format!("MCP server '{}' ended the subscription", conn.server)),
        Err(error) => {
            let reason = conn.rpc_error(METHOD, &error).to_string();
            match error["code"].as_i64() {
                Some(HEADER_MISMATCH) => End::Refresh(reason),
                _ => End::Stop(reason),
            }
        }
    }
}
