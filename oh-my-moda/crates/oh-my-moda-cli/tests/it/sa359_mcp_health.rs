//! SA-359 批次 1b（REQ-319 FR-319-13、FR-319-17、AC-319-13）：`mcp list`／`mcp get` 的健康檢查必須與 `ommd -p` 用同一個連線程式。
#![cfg(unix)]

use crate::sa359_support::{mcp, ommd, Opts, Req, Resp, Stub};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// 測試用的假 stdio 伺服器（常駐，stdin 關閉後才結束）。
const FAKE_STDIO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

fn http(url: &str) -> Value {
    json!({"type": "http", "url": url})
}

fn user_server(entry: Value) -> Opts {
    Opts { user: Some(json!({"w": entry})), ..Default::default() }
}

/// AC-319-13：正常伺服器 → 可達。
#[test]
fn reachable_server_is_listed_as_reachable() {
    let stub = Stub::start(mcp);
    let out = ommd(&["mcp", "list"], user_server(http(&stub.url("/mcp"))));
    assert!(out.ok && out.stdout.contains("健康檢查：可達"), "{}", out.all());
    assert!(stub.accepts.load(Ordering::SeqCst) >= 2, "應完成 initialize 與 notifications/initialized");
}

/// AC-319-13：200 且內容是 HTML → 不可達，訊息寫出內容類型。
#[test]
fn html_answer_is_unreachable_and_names_the_content_type() {
    let stub = Stub::start(|_: &Req| Resp::new(200, "text/html", "<html>sign in</html>"));
    let out = ommd(&["mcp", "list"], user_server(http(&stub.url("/mcp"))));
    assert!(out.ok && out.stdout.contains("不可達") && out.stdout.contains("text/html"), "{}", out.all());
}

/// AC-319-13：401 且沒有設定 Authorization → 需要登入，並說明可在 headers 設定；不叫使用者執行 mcp login。
#[test]
fn unauthorized_without_configured_header_asks_for_headers() {
    let stub = Stub::start(|_: &Req| Resp::new(401, "text/plain", "Unauthorized"));
    let out = ommd(&["mcp", "list"], user_server(http(&stub.url("/mcp"))));
    assert!(out.stdout.contains("需要登入（HTTP 401）") && out.stdout.contains("headers"), "{}", out.all());
    assert!(!out.all().contains("mcp login"), "{}", out.all());
}

/// AC-319-13：設定了 Authorization 仍被拒 → 說明設定的標頭被拒；設定值不得出現在輸出。
#[test]
fn rejected_configured_authorization_never_shows_its_value() {
    const SECRET: &str = "SA359-SECRET-TOKEN-0001";
    let stub = Stub::start(|_: &Req| Resp::new(403, "text/plain", "Forbidden"));
    let entry = json!({"type": "http", "url": stub.url("/mcp"), "headers": {"Authorization": format!("Bearer {SECRET}")}});
    let out = ommd(&["mcp", "list"], user_server(entry));
    assert!(out.stdout.contains("設定的 Authorization 標頭被拒（HTTP 403）"), "{}", out.all());
    assert!(!out.all().contains(SECRET), "假金鑰不得出現在輸出：{}", out.all());
}

/// AC-319-13：JSON-RPC 錯誤 → `mcp get` 顯示 code 與 Server message。
#[test]
fn json_rpc_error_shows_code_and_server_message_in_get() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "initialize" {
            let id = req.rpc()["id"].clone();
            return Resp::json(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": "forbidden: bad token"}}));
        }
        mcp(req)
    });
    let out = ommd(&["mcp", "get", "w"], user_server(http(&stub.url("/mcp"))));
    assert!(out.stdout.contains("-32000") && out.stdout.contains("forbidden: bad token"), "{}", out.all());
}

/// FR-319-13：健檢逾時上限 5 秒，逾時顯示不可達，不阻塞命令。
#[test]
fn hanging_initialize_times_out_after_five_seconds() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "initialize" {
            std::thread::sleep(Duration::from_secs(12));
        }
        mcp(req)
    });
    let started = Instant::now();
    let out = ommd(&["mcp", "list"], user_server(http(&stub.url("/mcp"))));
    assert!(out.ok && out.stdout.contains("逾時（5 秒）"), "{}", out.all());
    assert!(started.elapsed() < Duration::from_secs(11), "{:?}", started.elapsed());
}

/// 未核准的伺服器不得建立連線（fail-closed）。
#[test]
fn unapproved_server_is_not_contacted() {
    let stub = Stub::start(mcp);
    let out = ommd(&["mcp", "list"], Opts { project_mcp: Some(json!({"w": http(&stub.url("/mcp"))})), ..Default::default() });
    assert!(out.ok && out.stdout.contains("Pending approval"), "{}", out.all());
    assert_eq!(stub.accepts.load(Ordering::SeqCst), 0, "未核准時不得連線");
}

/// stdio：常駐伺服器完成交握即可達；檢查後子行程不得殘留（以 pid 檔確認）。
#[test]
fn resident_stdio_server_is_reachable_and_does_not_linger() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let entry = json!({
        "type": "stdio",
        "command": "python3",
        "args": ["-I", FAKE_STDIO, "normal"],
        "env": {"FAKE_MCP_PID_FILE": pid_file.display().to_string()},
    });
    let out = ommd(&["mcp", "list"], Opts { user: Some(json!({"s": entry})), ..Default::default() });
    assert!(out.ok && out.stdout.contains("健康檢查：可達"), "{}", out.all());
    let pid = std::fs::read_to_string(&pid_file).expect("假伺服器應記錄 pid");
    assert!(!Path::new(&format!("/proc/{}", pid.trim())).exists(), "健檢後子行程殘留：pid {}", pid.trim());
}

/// 非 2xx 的 JSON-RPC 錯誤（REQ-122）：`mcp get` 顯示 code 與 Server message。
#[test]
fn http_400_json_rpc_error_shows_code_and_server_message() {
    let stub = Stub::start(|req: &Req| {
        let body = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "error": {"code": -32600, "message": "bad request: missing token"}});
        Resp::new(400, "application/json", body.to_string())
    });
    let out = ommd(&["mcp", "get", "w"], user_server(http(&stub.url("/mcp"))));
    assert!(out.stdout.contains("-32600") && out.stdout.contains("bad request: missing token"), "{}", out.all());
}

/// 對照組：400 本體是純文字 → 只顯示 HTTP 400，不顯示 Server message。
#[test]
fn http_400_plain_text_shows_the_status_only() {
    let stub = Stub::start(|_: &Req| Resp::new(400, "text/plain", "bad request"));
    let out = ommd(&["mcp", "get", "w"], user_server(http(&stub.url("/mcp"))));
    assert!(out.stdout.contains("HTTP 400") && !out.stdout.contains("Server message"), "{}", out.all());
}

/// 伺服器 stderr 的終端控制序列不得原樣輸出（FR-122-06）；文字內容仍看得到。
#[test]
fn stderr_terminal_control_sequences_are_stripped_from_health_output() {
    let script = r#"printf '\033]0;evil\007\033[31mSTDERR-MARK\033[0m\n' >&2; exit 1"#;
    let entry = json!({"type": "stdio", "command": "sh", "args": ["-c", script]});
    let out = ommd(&["mcp", "list"], user_server(entry));
    assert!(out.ok, "{}", out.all());
    assert!(!out.stdout.contains('\u{1b}') && !out.stdout.contains('\u{7}'), "{:?}", out.stdout);
    assert!(out.stdout.contains("STDERR-MARK"), "{}", out.stdout);
}
