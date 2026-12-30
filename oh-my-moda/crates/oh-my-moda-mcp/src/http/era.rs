//! 判斷 HTTP 伺服器是舊版（`initialize`）還是新版 MCP 2026-07-28（`server/discover`）並完成握手（D-333）。
//!
//! 規則照規格 `basic/versioning`「Backward Compatibility」：先以新版請求探測，伺服器的回應不是新版才有的，就改用舊版。
//! 結果記在 [`EraTable`]，與 stdio 共用。

use super::error::{truncate, SHOWN_CHARS};
use super::session::{self, Session};
use super::{Failure, HttpConnection};
use crate::client::CLIENT_NAME;
use crate::era::{decide, incompatible, probe_timeout, Decision, EraTable, ServerEra, NEW_PROTOCOL_VERSION};
use crate::modern::{init_result, with_meta};
use crate::reader::Reply;
use crate::retry::{Cause, Transient};
use crate::server_error::McpServerError;
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const DISCOVER: &str = "server/discover";
/// 只有新版伺服器會用的錯誤碼：標頭與本文不符、缺少必要的用戶端功能。
const MODERN_ONLY: [i64; 2] = [-32020, -32021];

/// 一次探測的結果。
enum Probe {
    /// JSON-RPC 的結果或錯誤，交給 [`decide`]。
    Reply(Reply),
    /// 不是新版伺服器會有的回應。`timed_out` 時也可能只是啟動慢。
    Legacy { timed_out: bool },
    /// 改用舊版也不會成功，直接回報。
    Report(anyhow::Error),
}

impl HttpConnection {
    /// 完成握手並公開新的 session，回傳 `initialize` 結果的形狀。首次連線、404 與斷線後的重新初始化共用。
    pub(super) async fn handshake(&self) -> Result<Value> {
        let (table, key) = (EraTable::instance(), &self.era_key);
        let deadline = Instant::now() + self.startup;
        let remaining = || deadline.saturating_duration_since(Instant::now());
        let known = table.get(key);
        if known == Some(ServerEra::Legacy) {
            return match self.handshake_legacy().await {
                // 伺服器可能已換成新版。
                Err(error) if rejected(&error) => {
                    table.clear(key);
                    self.modern_or(error, remaining()).await
                }
                result => result,
            };
        }
        let limit = if known == Some(ServerEra::Modern) { remaining() } else { probe_timeout(remaining()) };
        let timed_out = match self.probe(limit).await {
            Probe::Reply(reply) => match decide(&reply) {
                Decision::Modern => return Ok(self.adopt_modern(reply)),
                Decision::Incompatible(versions) => return Err(incompatible(&self.server, &versions)),
                Decision::Legacy => false,
            },
            Probe::Legacy { timed_out } => timed_out,
            Probe::Report(error) => return Err(error),
        };
        match self.handshake_legacy().await {
            Ok(init) => {
                table.set(key.clone(), ServerEra::Legacy);
                Ok(init)
            }
            Err(error) => {
                table.clear(key);
                // 啟動慢的新版伺服器：探測逾時，之後拒絕 `initialize`。
                if timed_out { self.modern_or(error, remaining()).await } else { Err(error) }
            }
        }
    }

    /// 再探測一次；是新版就採用，否則回報原本的 `error`。
    async fn modern_or(&self, error: anyhow::Error, limit: Duration) -> Result<Value> {
        match self.probe(limit).await {
            Probe::Reply(reply) if decide(&reply) == Decision::Modern => Ok(self.adopt_modern(reply)),
            _ => Err(error),
        }
    }

    async fn probe(&self, limit: Duration) -> Probe {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let body = json!({"jsonrpc": "2.0", "id": id, "method": DISCOVER, "params": with_meta(json!({}))});
        let session = modern_session(0);
        match tokio::time::timeout(limit, self.exchange(DISCOVER, id, &body, &session, None)).await {
            Err(_) => Probe::Legacy { timed_out: true },
            Ok(Ok((reply, _))) => Probe::Reply(reply),
            Ok(Err(failure)) => self.classify(failure),
        }
    }

    fn classify(&self, failure: Failure) -> Probe {
        match failure {
            Failure::Status(401 | 403 | 429, ..) => Probe::Report(self.failure(DISCOVER, failure)),
            Failure::Status(400..=499, body, _) => match rpc_error_object(&body) {
                Some((code, error)) if MODERN_ONLY.contains(&code) => Probe::Report(self.rpc_error(DISCOVER, &error)),
                Some((_, error)) => Probe::Reply(Err(error)),
                None => Probe::Legacy { timed_out: false },
            },
            Failure::Other(error) if refused(&error) => Probe::Report(error),
            _ => Probe::Legacy { timed_out: false },
        }
    }

    /// 採用新版：沒有 session id，伺服器給了也不使用。
    fn adopt_modern(&self, reply: Reply) -> Value {
        let discover = reply.unwrap_or_else(|_| json!({}));
        let list_changed = discover
            .get("capabilities")
            .and_then(|c| c.get("tools"))
            .and_then(|t| t.get("listChanged"))
            .and_then(Value::as_bool)
            == Some(true);
        let mut next = modern_session(self.snapshot().generation + 1);
        next.list_changed = list_changed;
        *self.session.lock().unwrap() = next;
        EraTable::instance().set(self.era_key.clone(), ServerEra::Modern);
        // `-32022` 的清單也可能含新版；那時沒有 `DiscoverResult`，與 stdio 相同以空的結果處理。
        init_result(&discover)
    }

    /// `initialize`（不帶 session）→ `notifications/initialized`（已帶新 session）→ 才公開新 session 與世代加一。
    async fn handshake_legacy(&self) -> Result<Value> {
        let params = json!({
            "protocolVersion": session::PROTOCOL_VERSION,
            "capabilities": {"roots": {}},
            "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
        });
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let body = json!({"jsonrpc": "2.0", "id": id, "method": "initialize", "params": params});
        // `initialize` 不受閒置上限限制（由 MCP_TIMEOUT 限制），也不送取消（MCP 規格禁止）。
        let (reply, new_id) = self
            .exchange("initialize", id, &body, &Session::default(), None)
            .await
            .map_err(|f| self.failure("initialize", f))?;
        let result = reply.map_err(|e| self.rpc_error("initialize", &e))?;
        let version = session::negotiated(result["protocolVersion"].as_str().unwrap_or_default()).map_err(|e| {
            anyhow!("MCP server '{}': {}", self.server, truncate(&self.clean.clean(&e), SHOWN_CHARS))
        })?;
        if let Some(sid) = &new_id {
            self.clean.add_secret(sid);
        }
        let next = Session { id: new_id, version: Some(version), generation: self.snapshot().generation + 1, modern: false, list_changed: false };
        let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        self.send_plain("notifications/initialized", &note, &next)
            .await
            .map_err(|f| self.failure("notifications/initialized", f))?;
        *self.session.lock().unwrap() = next;
        Ok(result)
    }
}

fn modern_session(generation: u64) -> Session {
    Session { id: None, version: Some(NEW_PROTOCOL_VERSION.to_string()), generation, modern: true, list_changed: false }
}

/// 錯誤回應本體的 JSON-RPC `error` 與它的 `code`；保留 `data`，版本清單在裡面。
fn rpc_error_object(body: &str) -> Option<(i64, Value)> {
    let mut value: Value = serde_json::from_str(body.trim()).ok()?;
    if value["jsonrpc"] != "2.0" {
        return None;
    }
    let error = value.get_mut("error")?.take();
    Some((error.get("code")?.as_i64()?, error))
}

/// 連線被拒，請求沒有送出。
fn refused(error: &anyhow::Error) -> bool {
    error.downcast_ref::<Transient>().is_some_and(|t| t.cause == Cause::Connect)
}

/// 伺服器明確拒絕了握手：JSON-RPC 錯誤，或 401、403、429 以外的 4xx（429 與 5xx 標為 [`Transient`]）。
fn rejected(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<McpServerError>(),
        Some(McpServerError::RpcError { .. } | McpServerError::HttpStatus { .. })
    )
}
