//! D-315（SA-359 批次 1b 造成的缺陷）：遠端 MCP 伺服器回 401／403 且本體是 JSON-RPC `error` 時，
//! `mcp get` 必須同時顯示「需要登入」狀態與 Server message（REQ-122 FR-122-02；REQ-319 FR-319-13、FR-319-17）。

use crate::sa359_support::{mcp, ommd, Opts, Req, Resp, Stub};
use serde_json::{json, Value};

/// 每個請求都回 `status`，本體為 JSON-RPC `error`。
fn rpc_denied(status: u16, code: i64, message: &'static str) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    move |req: &Req| {
        let body = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "error": {"code": code, "message": message}});
        Resp::new(status, "application/json", body.to_string())
    }
}

fn http(url: &str) -> Value {
    json!({"type": "http", "url": url})
}

fn user_server(entry: Value) -> Opts {
    Opts { user: Some(json!({"w": entry})), ..Default::default() }
}

/// (a) 403＋JSON-RPC error、沒有 Authorization → 需要登入（HTTP 403），並顯示 code 與 Server message。
#[test]
fn d315_403_json_rpc_error_shows_login_status_and_server_message() {
    let stub = Stub::start(rpc_denied(403, -32001, "scope denied by policy"));
    let out = ommd(&["mcp", "get", "w"], user_server(http(&stub.url("/mcp"))));
    assert!(out.stdout.contains("需要登入（HTTP 403）"), "{}", out.all());
    assert!(out.stdout.contains("-32001"), "{}", out.all());
    assert!(out.stdout.contains("Server message") && out.stdout.contains("scope denied by policy"), "{}", out.all());
}

/// (b) 401＋JSON-RPC error、沒有 Authorization → 同 (a)，狀態為 HTTP 401。
#[test]
fn d315_401_json_rpc_error_shows_login_status_and_server_message() {
    let stub = Stub::start(rpc_denied(401, -32001, "scope denied by policy"));
    let out = ommd(&["mcp", "get", "w"], user_server(http(&stub.url("/mcp"))));
    assert!(out.stdout.contains("需要登入（HTTP 401）"), "{}", out.all());
    assert!(out.stdout.contains("-32001"), "{}", out.all());
    assert!(out.stdout.contains("Server message") && out.stdout.contains("scope denied by policy"), "{}", out.all());
}

/// (c) 設定了 Authorization 而被拒（403）→ 說明設定的標頭被拒，並顯示 Server message；
/// 伺服器即使把 Authorization 的值放進訊息回傳，輸出也不得含該假值。
#[test]
fn d315_rejected_authorization_shows_message_without_secret_value() {
    const SECRET: &str = "D315-SECRET-TOKEN-0002";
    let stub = Stub::start(rpc_denied(403, -32001, "echo: Bearer D315-SECRET-TOKEN-0002 rejected"));
    let entry = json!({"type": "http", "url": stub.url("/mcp"), "headers": {"Authorization": format!("Bearer {SECRET}")}});
    let out = ommd(&["mcp", "get", "w"], user_server(entry));
    assert!(out.stdout.contains("設定的 Authorization 標頭被拒（HTTP 403）"), "{}", out.all());
    assert!(out.stdout.contains("Server message") && out.stdout.contains("rejected"), "{}", out.all());
    assert!(!out.all().contains(SECRET), "假金鑰不得出現在輸出：{}", out.all());
}

/// (d) 對照組：403＋純文字本體 → 需要登入（HTTP 403），沒有 Server message 列。
#[test]
fn d315_403_plain_text_shows_status_without_server_message() {
    let stub = Stub::start(|_: &Req| Resp::new(403, "text/plain", "Forbidden"));
    let out = ommd(&["mcp", "get", "w"], user_server(http(&stub.url("/mcp"))));
    assert!(out.stdout.contains("需要登入（HTTP 403）"), "{}", out.all());
    assert!(!out.stdout.contains("Server message"), "{}", out.all());
}

/// (e) 訊息含 ESC、BEL → 輸出不含控制字元，但訊息的可見部分仍在。
#[test]
fn d315_control_characters_in_server_message_are_stripped() {
    let stub = Stub::start(rpc_denied(403, -32001, "\u{1b}[31mred\u{7} visible-msg"));
    let out = ommd(&["mcp", "get", "w"], user_server(http(&stub.url("/mcp"))));
    assert!(!out.stdout.contains('\u{1b}') && !out.stdout.contains('\u{7}'), "{:?}", out.stdout);
    assert!(out.stdout.contains("visible-msg"), "{}", out.stdout);
}
