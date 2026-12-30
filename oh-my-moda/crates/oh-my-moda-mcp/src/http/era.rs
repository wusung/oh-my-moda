//! HTTP 傳輸的新舊版協定判斷（D-333 commit 1）。
//!
//! Streamable HTTP 伺服器可能是舊版（initialize，protocolVersion 2025-06-18）或
//! 新版 MCP 2026-07-28（server/discover，每個請求帶 _meta 三欄，無 session）。
//! 本模組負責在首次連線時判斷伺服器時代，並把結果快取至 EraTable。

use super::session::Session;
use super::{Failure, HttpConnection};
use super::error::{truncate, SHOWN_CHARS};
use crate::client::CLIENT_NAME;
use crate::era::{decide, EraTable, ServerEra, NEW_PROTOCOL_VERSION, probe_timeout, Decision};
use crate::modern::{init_result, with_meta};
use crate::reader::Reply;
use anyhow::{bail, Result};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// `server/discover` 探測的動作結果。
enum ProbeAction {
    /// 伺服器判定為新版，discover 結果已取得（用於 init_result）。
    Modern(Value),
    /// 視為舊版，繼續手shake_legacy。
    Legacy,
    /// 直接回報錯誤，不送 initialize。
    Report(anyhow::Error),
}

impl HttpConnection {
    /// 新舊版協定握手。先嘗試 `server/discover` 判斷伺服器時代；
    /// 舊版則退回 `initialize` 握手。結果快取於 `EraTable`。
    pub(crate) async fn handshake(&self) -> Result<Value> {
        let key = &self.era_key;
        let deadline = Instant::now() + self.startup;
        let remaining = |d: Instant| d.saturating_duration_since(Instant::now());

        // 已知為舊版：直接握手，不探測。
        if EraTable::instance().get(key) == Some(ServerEra::Legacy) {
            return self.handshake_legacy().await;
        }

        let known_modern = EraTable::instance().get(key) == Some(ServerEra::Modern);

        // 送 server/discover（帶 _meta 三欄、MCP-Protocol-Version: 2026-07-28、不帶 session）。
        let probe_limit = if known_modern {
            remaining(deadline)
        } else {
            probe_timeout(remaining(deadline))
        };
        match self.send_discover(probe_limit).await {
            Ok(reply) => match decide(&reply) {
                Decision::Modern => {
                    let discover = reply_value(&reply);
                    return self.adopt_modern_http(&discover, key).await;
                }
                Decision::Incompatible(versions) => {
                    bail!(incompatible_message(self.server.as_str(), &versions))
                }
                Decision::Legacy => {}
            },
            Err(failure) => match classify_probe_failure(self, "server/discover", failure) {
                ProbeAction::Modern(discover) => {
                    return self.adopt_modern_http(&discover, key).await;
                }
                ProbeAction::Legacy => {}
                ProbeAction::Report(err) => return Err(err),
            },
        }

        // 送 initialize（舊版握手）。
        match self.handshake_legacy().await {
            Ok(init) => {
                EraTable::instance().set(key.clone(), ServerEra::Legacy);
                Ok(init)
            }
            Err(e) => {
                // 失敗原因是 401/403 以外的 4xx 或 JSON-RPC 錯誤時，清掉快取並探測一次。
                if should_probe_after_init_failure(&e) {
                    EraTable::instance().clear(key);
                    if !remaining(deadline).is_zero() {
                        if let Ok(reply) = self.send_discover(remaining(deadline)).await {
                            if decide(&reply) == Decision::Modern {
                                let discover = reply_value(&reply);
                                return self.adopt_modern_http(&discover, key).await;
                            }
                        }
                    }
                }
                Err(e)
            }
        }
    }

    /// 舊版握手：`initialize` → `notifications/initialized`（內容與原 handshake 不變）。
    async fn handshake_legacy(&self) -> Result<Value> {
        let params = json!({
            "protocolVersion": super::session::PROTOCOL_VERSION,
            "capabilities": {"roots": {}},
            "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
        });
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let body = json!({"jsonrpc": "2.0", "id": id, "method": "initialize", "params": params});
        let (reply, new_id) = self
            .exchange("initialize", id, &body, &Session::default(), None)
            .await
            .map_err(|f| self.failure("initialize", f))?;
        let result = reply.map_err(|e| self.rpc_error("initialize", &e))?;
        let version = super::session::negotiated(result["protocolVersion"].as_str().unwrap_or_default()).map_err(|e| {
            anyhow::anyhow!("MCP server '{}': {}", self.server, truncate(&self.clean.clean(&e), SHOWN_CHARS))
        })?;
        if let Some(sid) = &new_id {
            self.clean.add_secret(sid);
        }
        let next = Session { id: new_id, version: Some(version), generation: self.snapshot().generation + 1, modern: false };
        let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        self.send_plain("notifications/initialized", &note, &next)
            .await
            .map_err(|f| self.failure("notifications/initialized", f))?;
        *self.session.lock().unwrap() = next;
        Ok(result)
    }

    /// 送 `server/discover`（帶 _meta 三欄、MCP-Protocol-Version: 2026-07-28、不帶 session）。
    async fn send_discover(&self, limit: Duration) -> Result<Reply, Failure> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let params = with_meta(json!({}));
        let body = json!({"jsonrpc": "2.0", "id": id, "method": "server/discover", "params": params});
        let session = Session { id: None, version: Some(NEW_PROTOCOL_VERSION.to_string()), generation: 0, modern: false };
        self.exchange("server/discover", id, &body, &session, None).await.map(|(reply, _)| reply)
    }

    /// 採用新版：設定 session.modern / version / id、記快取、generation 加一，
    /// 回傳 init_result(&discover)。
    async fn adopt_modern_http(&self, discover: &Value, key: &(String, String)) -> Result<Value> {
        let mut session = self.session.lock().unwrap();
        session.modern = true;
        session.version = Some(NEW_PROTOCOL_VERSION.to_string());
        session.id = None;
        session.generation += 1;
        drop(session);
        EraTable::instance().set(key.clone(), ServerEra::Modern);
        Ok(init_result(discover))
    }
}

/// 從 Reply 取出 discover 結果（JSON-RPC result）；無 result 時回空物件。
fn reply_value(reply: &Reply) -> Value {
    match reply {
        Ok(result) => result.clone(),
        Err(_) => json!({}),
    }
}

/// 分類 `server/discover` 探測的失敗，決定後續動作。
fn classify_probe_failure(conn: &HttpConnection, method: &str, failure: Failure) -> ProbeAction {
    match failure {
        // 401、403、429：直接回報，不送 initialize。
        Failure::Status(code, body, retry) if code == 401 || code == 403 || code == 429 => {
            ProbeAction::Report(conn.failure(method, Failure::Status(code, body, retry)))
        }
        // 4xx，本體是 JSON-RPC 錯誤。
        Failure::Status(code, body, retry) if (400..=499).contains(&code) => {
            if let Some((rpc_code, data)) = http_rpc_error_full(&body) {
                // -32020、-32021：伺服器是新版，直接回報錯誤，保留 error.data。
                if rpc_code == -32020 || rpc_code == -32021 {
                    return ProbeAction::Report(conn.rpc_error_with_data(method, rpc_code, &data));
                }
                // 其他碼交給 era::decide（保留 error.data，供 -32022 讀 data.supported）。
                let message = data.get("message").and_then(Value::as_str).unwrap_or("unknown error");
                let error_obj = json!({"code": rpc_code, "message": message, "data": data});
                match decide(&Err(error_obj)) {
                    Decision::Modern => ProbeAction::Modern(json!({})),
                    Decision::Incompatible(versions) => {
                        ProbeAction::Report(anyhow::anyhow!(incompatible_message(conn.server.as_str(), &versions)))
                    }
                    Decision::Legacy => ProbeAction::Legacy,
                }
            } else {
                // 其他 4xx（本體空白或不是 JSON-RPC）→ 舊版
                ProbeAction::Report(conn.failure(method, Failure::Status(code, body, retry)))
            }
        }
        // 連線被拒：直接回報。
        Failure::Other(e) if is_connection_refused(&e) => ProbeAction::Report(e),
        // 5xx、逾時、送出後斷線、無法解析的回應、其他內容類型 → 舊版
        _ => ProbeAction::Legacy,
    }
}

/// 解析非 2xx 本體的 JSON-RPC error，回傳 (code, data)。rpc_fields 僅取 code/message 不夠用。
fn http_rpc_error_full(body: &str) -> Option<(i64, Value)> {
    let value: Value = serde_json::from_str(body.trim()).ok()?;
    if value.get("jsonrpc")?.as_str()? != "2.0" {
        return None;
    }
    let error = value.get("error")?;
    let code = error.get("code")?.as_i64()?;
    let data = error.get("data").cloned().unwrap_or(Value::Null);
    Some((code, data))
}

/// 連線被拒的判斷（依錯誤訊息）。
fn is_connection_refused(e: &anyhow::Error) -> bool {
    let msg = e.to_string();
    msg.contains("connection refused") || msg.contains("Connection refused")
}

/// 初始化失敗後是否應再探測一次：401/403 以外的 4xx 或 JSON-RPC 錯誤。
fn should_probe_after_init_failure(e: &anyhow::Error) -> bool {
    let msg = e.to_string();
    msg.contains("HTTP 400") || msg.contains("HTTP 402") || msg.contains("HTTP 4xx")
        || msg.contains("RPC Error")
}

/// `Decision::Incompatible` 的訊息，與 stdio 的 detect_stdio 相同。
fn incompatible_message(server: &str, versions: &[String]) -> String {
    format!(
        "MCP server '{server}' does not support any protocol version ommd supports (ommd: [\"2026-07-28\", \"2025-06-18\"], server: {:?})",
        versions
    )
}
