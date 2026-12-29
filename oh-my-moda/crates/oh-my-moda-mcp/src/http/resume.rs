//! 回應串流接續（REQ-319 FR-319-22）：串流中斷時以 GET 加 `Last-Event-ID` 接回，不重送請求。
//! 總時間由 [`HttpConnection::request`] 的逾時限制。

use super::headers::media_type;
use super::idle::{within_idle, Stall};
use super::session::Session;
use super::{sse, Failure, HttpConnection};
use crate::reader::Reply;
use reqwest::header::{HeaderValue, CONTENT_TYPE};
use std::time::Duration;

/// 連續幾次接續都沒有收到新的事件 id 就放棄。
const MAX_WITHOUT_NEW_ID: usize = 5;
/// 伺服器沒有給 `retry` 時的等待（毫秒）。
const DEFAULT_RETRY_MS: u64 = 1_000;
const MIN_RETRY_MS: u64 = 100;
const MAX_RETRY_MS: u64 = 30_000;

/// 接續位置：已完成事件中最近一次的 `id` 與 `retry`。
#[derive(Default)]
pub(super) struct Cursor {
    pub(super) last_id: Option<String>,
    retry_ms: Option<u64>,
}

impl Cursor {
    /// 事件沒有 `id` 或 `retry` 時保留先前的值。
    pub(super) fn update(&mut self, event: &sse::Event) {
        if event.id.is_some() {
            self.last_id.clone_from(&event.id);
        }
        self.retry_ms = event.retry.or(self.retry_ms);
    }

    fn delay(&self) -> Duration {
        Duration::from_millis(self.retry_ms.unwrap_or(DEFAULT_RETRY_MS).clamp(MIN_RETRY_MS, MAX_RETRY_MS))
    }
}

impl HttpConnection {
    /// 反覆以 GET 接續，直到收到同 `id` 的回應。放棄時一律回 `no_answer`，不可以回
    /// `Failure::Status(404, …)`：`send_with_session` 會因此重新初始化並重送，工具就會執行兩次。
    pub(super) async fn resume_sse(
        &self,
        method: &str,
        id: u64,
        session: &Session,
        idle: Option<Duration>,
        mut cursor: Cursor,
    ) -> Result<Reply, Failure> {
        let mut without_new_id = 0;
        while without_new_id < MAX_WITHOUT_NEW_ID {
            tokio::time::sleep(cursor.delay()).await;
            let before = cursor.last_id.clone();
            if let Some(reply) = self.resume_once(method, id, session, idle, &mut cursor).await? {
                return Ok(reply);
            }
            // 伺服器可以刻意分段關閉串流；有新的 id 就是有進度，重新計數。
            without_new_id = if cursor.last_id == before { without_new_id + 1 } else { 0 };
        }
        Err(Failure::Other(self.no_answer(method)))
    }

    /// 一次接續。`Ok(None)` 表示可以再試；`Err` 表示放棄。
    async fn resume_once(
        &self,
        method: &str,
        id: u64,
        session: &Session,
        idle: Option<Duration>,
        cursor: &mut Cursor,
    ) -> Result<Option<Reply>, Failure> {
        let give_up = || Failure::Other(self.no_answer(method));
        // 事件 id 由伺服器決定，可能含不能放進標頭的字元。
        let last_id = cursor.last_id.as_deref().unwrap_or_default();
        let last_id = HeaderValue::from_bytes(last_id.as_bytes()).map_err(|_| give_up())?;
        let get = self.with_headers(self.client.get(self.url.as_str()), "text/event-stream", session);
        let mut resp = match within_idle(idle, get.header("Last-Event-ID", last_id).send()).await {
            Ok(resp) => resp,
            Err(Stall::Http(_)) => return Ok(None),
            Err(stall) => return Err(self.stall(method, stall)),
        };
        let status = resp.status();
        if status.is_server_error() || status.as_u16() == 429 {
            return Ok(None);
        }
        let content_type = resp.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
        if !status.is_success() || media_type(content_type) != "text/event-stream" {
            return Err(give_up());
        }
        let mut parser = sse::Parser::default();
        loop {
            match within_idle(idle, resp.chunk()).await {
                Ok(Some(chunk)) => {
                    if let Some(reply) = self.feed_sse(&mut parser, &chunk, method, id, session, cursor)? {
                        return Ok(Some(reply));
                    }
                }
                Ok(None) | Err(Stall::Http(_)) => return Ok(None),
                Err(stall) => return Err(self.stall(method, stall)),
            }
        }
    }
}
