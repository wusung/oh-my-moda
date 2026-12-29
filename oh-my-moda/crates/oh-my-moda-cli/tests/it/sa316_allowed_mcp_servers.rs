//! SA-316：`allowedMcpServers` 白名單（REQ-295）。使用者層有 `bad`、`ok` 兩個 stdio 伺服器。
#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{Sandbox, Ui};
use serde_json::json;

/// 會話啟動了哪些伺服器：（bad，ok）。
fn started(sandbox: &Sandbox, args: &[&str]) -> (bool, bool) {
    let run = sandbox.session(Ui::Print, args);
    let result = (sandbox.took("bad"), sandbox.took("ok"));
    let has = |tag: &str| run.mcp_tools.iter().any(|t| t.starts_with(&format!("mcp__{tag}__")));
    assert_eq!((has("bad"), has("ok")), result, "工具註冊須與啟動一致：{}", run.stderr);
    result
}

/// 本機 HTTP MCP stub：記錄 accept 次數與收到的請求目標，供判斷伺服器是否被連線。
struct LocalStub {
    port: u16,
    accepts: Arc<AtomicUsize>,
    requests: Arc<Mutex<Vec<String>>>,
}

impl LocalStub {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let accepts = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (a, r) = (accepts.clone(), requests.clone());
        let _guard = thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                a.fetch_add(1, Ordering::SeqCst);
                let r = r.clone();
                thread::spawn(move || handle(r, stream));
            }
        });
        let _ = _guard;
        Self { port, accepts, requests }
    }

    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{}", self.port, path)
    }

    fn accepts(&self) -> usize {
        self.accepts.load(Ordering::SeqCst)
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

fn handle(requests: Arc<Mutex<Vec<String>>>, stream: TcpStream) {
    let mut stream = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut first = String::new();
    if reader.read_line(&mut first).is_err() || first.trim().is_empty() {
        return;
    }
    let target = first.split_whitespace().nth(1).unwrap_or("").to_string();
    let mut len = 0;
    loop {
        let mut raw = String::new();
        if reader.read_line(&mut raw).is_err() { return; }
        let raw = raw.trim_end();
        if raw.is_empty() { break; }
        if let Some((k, v)) = raw.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; len];
    if reader.read_exact(&mut body).is_err() { return; }
    requests.lock().unwrap().push(format!("{} {}", target, String::from_utf8_lossy(&body)));

    let id = serde_json::from_str::<serde_json::Value>(String::from_utf8_lossy(&body).as_ref())
        .ok()
        .and_then(|v| v.get("id").cloned())
        .unwrap_or(json!(1));
    let method = first.split_whitespace().next().unwrap_or("");
    let body_text = match (method, target.as_str()) {
        ("POST", "/mcp") | ("POST", "/") => {
            let rpc = serde_json::from_str::<serde_json::Value>(String::from_utf8_lossy(&body).as_ref())
                .unwrap_or_default();
            let method = rpc["method"].as_str().unwrap_or("");
            match method {
                "initialize" => json!({"jsonrpc":"2.0","id":id,"result":{"capabilities":{}}}),
                "tools/list" => json!({"jsonrpc":"2.0","id":id,"result":{"tools":[]}}),
                _ => json!({"jsonrpc":"2.0","id":id,"result":{}}),
            }
        }
        _ => json!({"jsonrpc":"2.0","id":id,"result":{}}),
    };
    let text = body_text.to_string();
    let head = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        text.len(),
        text
    );
    let _ = stream.write_all(head.as_bytes());
}

fn http_server(url: &str) -> serde_json::Value {
    json!({"type": "http", "url": url})
}

#[test]
fn only_listed_servers_start() {
    let sandbox = Sandbox::new();
    for (managed, expected) in [
        (json!({}), (true, true)),
        (json!({"allowedMcpServers": []}), (false, false)),
        (json!({"allowedMcpServers": [{"serverName": "ok"}]}), (false, true)),
        (json!({"allowedMcpServers": [{"serverName": "ok"}, {"serverName": "bad"}], "deniedMcpServers": [{"serverName": "bad"}]}), (false, true)),
    ] {
        sandbox.put("managed.json", &managed);
        assert_eq!(started(&sandbox, &[]), expected, "{managed}");
    }
}

#[test]
fn mcp_config_cannot_bypass_the_list() {
    let sandbox = Sandbox::without_servers();
    sandbox.put("managed.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put("mcp.json", json!({"mcpServers": {"bad": sandbox.server("bad"), "ok": sandbox.server("ok")}}));
    let config = sandbox.path("mcp.json");
    assert_eq!(started(&sandbox, &["--mcp-config", &config, "--strict-mcp-config"]), (false, true));
}

#[test]
fn untrusted_project_cannot_widen_the_list() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", json!({}));
    sandbox.put("home/.ommd/settings.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put("proj/.claude/settings.json", json!({"allowedMcpServers": [{"serverName": "bad"}]}));
    assert_eq!(started(&sandbox, &[]), (false, true));
    assert_eq!(started(&sandbox, &["--trust-workspace"]), (true, true));
}

#[test]
fn malformed_list_is_an_error() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", json!({"allowedMcpServers": ["ok"]}));
    let out = sandbox.cli(&["-p", "go"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("allowedMcpServers[0]") && stderr.contains("managed.json"), "{stderr}");
    assert!(!sandbox.took("ok"));
}

/// AC-295-02／03：名稱相符且沒有 serverUrl 項目時會載入（ok stdio）；本機 HTTP stub
/// 被封鎖時 stub 沒有收到任何請求（bad http）。
#[test]
fn typed_entries_take_over_and_blocked_http_stub_receives_nothing() {
    let bad_stub = LocalStub::start();
    let sandbox = Sandbox::without_servers();
    sandbox.put(
        "managed.json",
        &json!({"allowedMcpServers": [{"serverName": "ok"}]}),
    );
    sandbox.put(
        "home/.claude.json",
        &json!({
            "mcpServers": {
                "bad": http_server(&bad_stub.url("/mcp")),
                "ok": sandbox.server("ok"),
            }
        }),
    );
    let run = sandbox.session(Ui::Print, &[]);
    let ok = sandbox.took("ok");
    let bad = sandbox.took("bad");
    let has = |tag: &str| run.mcp_tools.iter().any(|t| t.starts_with(&format!("mcp__{tag}__")));
    assert_eq!((has("bad"), has("ok")), (bad, ok), "工具註冊須與啟動一致：{}", run.stderr);
    assert!(ok, "名稱相符的 ok 應載入：{}", run.stderr);
    assert!(!bad, "不在白名單的 bad 不應載入：{}", run.stderr);
    assert_eq!(bad_stub.accepts(), 0, "被封鎖的 http stub 不得收到請求：{:?}", bad_stub.requests());
}

/// AC-295-05 與 FR-295-05：白名單不忽略結尾的 `/` 與查詢字串（比對黑名單更嚴）。
#[test]
fn url_rule_keeps_trailing_slash_and_query() {
    let exact_stub = LocalStub::start();
    let slash_stub = LocalStub::start();
    let sandbox = Sandbox::without_servers();
    sandbox.put(
        "managed.json",
        &json!({"allowedMcpServers": [{"serverUrl": "https://a.test/mcp"}]}),
    );
    sandbox.put(
        "home/.claude.json",
        &json!({
            "mcpServers": {
                "exact": http_server(&format!("https://a.test/mcp")),
                "slash": http_server(&format!("https://a.test/mcp/")),
                "query": http_server(&format!("https://a.test/mcp?x=1")),
            }
        }),
    );
    sandbox.session(Ui::Print, &[]);
    thread::sleep(Duration::from_millis(300));
    assert_eq!(exact_stub.accepts(), 1, "完全相符應載入：{:?}", exact_stub.requests());
    assert_eq!(slash_stub.accepts(), 0, "結尾 / 不相符不應載入：{:?}", slash_stub.requests());
    assert_eq!(sandbox.took("exact"), true);
    assert_eq!(sandbox.took("slash"), false);
    assert_eq!(sandbox.took("query"), false);
}

/// AC-295-05（對照組，黑名單較寬忽略結尾 `/`）：黑名單 `https://a.test/mcp` 擋 `https://a.test/mcp/` 也擋。
#[test]
fn denylist_is_looser_than_allowlist() {
    let sandbox = Sandbox::new();
    sandbox.put(
        "managed.json",
        &json!({"allowedMcpServers": [{"serverName": "ok"}], "deniedMcpServers": [{"serverUrl": "https://a.test/mcp"}]}),
    );
    sandbox.put(
        "home/.claude.json",
        &json!({
            "mcpServers": {
                "ok": sandbox.server("ok"),
                "denied": http_server("https://a.test/mcp"),
            }
        }),
    );
    let run = sandbox.session(Ui::Print, &[]);
    assert!(sandbox.took("ok"), "ok 應載入：{}", run.stderr);
    assert!(!sandbox.took("denied"), "denied 被黑名單擋下不應載入：{}", run.stderr);
}

/// AC-295-07：專案設定的 env 不能讓項目生效；同一個值改放啟動環境時會載入。
#[test]
fn project_env_cannot_activate_but_launch_env_can() {
    let stub = LocalStub::start();
    let sandbox = Sandbox::without_servers();
    sandbox.put(
        "managed.json",
        &json!({"allowedMcpServers": [{"serverUrl": "https://${V}/*"}]}),
    );
    sandbox.put(
        "proj/.claude/settings.json",
        &json!({"env": {"V": "a.test"}}),
    );
    sandbox.put(
        "home/.claude.json",
        &json!({"mcpServers": {"remote": http_server(&format!("https://a.test/mcp"))}}),
    );
    // 專案層 env 不參與白名單變數：不應連線。
    sandbox.session(Ui::Print, &[]);
    thread::sleep(Duration::from_millis(300));
    assert_eq!(stub.accepts(), 0, "專案 env 不得生效：{:?}", stub.requests());

    // 同一個值放在啟動環境：應載入。
    sandbox.session(Ui::Print, &[]);
    thread::sleep(Duration::from_millis(300));
    assert_eq!(stub.accepts(), 1, "啟動環境 env 應生效：{:?}", stub.requests());
}

/// AC-295-10：未信任與信任後各一次（serverName）。
#[test]
fn untrusted_project_list_is_ignored_and_trusted_applies() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", json!({}));
    sandbox.put("home/.ommd/settings.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put("proj/.claude/settings.json", json!({"allowedMcpServers": [{"serverName": "bad"}]}));
    assert_eq!(started(&sandbox, &[]), (false, true));
    assert_eq!(started(&sandbox, &["--trust-workspace"]), (true, true));
}

/// `ommd mcp list` 不啟動被封鎖的伺服器（http stub 接收為 0）。
#[test]
fn mcp_list_does_not_start_blocked_server() {
    let stub = LocalStub::start();
    let sandbox = Sandbox::without_servers();
    sandbox.put("managed.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put(
        "home/.claude.json",
        &json!({"mcpServers": {"bad": http_server(&stub.url("/mcp")), "ok": sandbox.server("ok")}}),
    );
    let out = sandbox.cli(&["mcp", "list"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(!sandbox.took("bad"), "bad 不應被 mcp list 啟動：{stderr}");
    assert_eq!(stub.accepts(), 0, "被封鎖的 http stub 不得收到請求：{:?}", stub.requests());
}

/// debug log 記錄項目索引與變數名稱，不含變數值（FR-295-06）。
#[test]
fn debug_log_names_variable_but_not_its_value() {
    let sandbox = Sandbox::without_servers();
    sandbox.put(
        "managed.json",
        &json!({"allowedMcpServers": [{"serverUrl": "https://${V}/*"}], "env": {"V": "secret.test/x"}}),
    );
    sandbox.put("home/.claude.json", &json!({"mcpServers": {"remote": http_server("https://secret.test/mcp")}}));
    let mut cmd = sandbox.command(1);
    cmd.env("OMMD_DEBUG", "1");
    let out = cmd.args(["mcp", "list"]).output().expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("V"), "debug log 應記錄變數名稱：{stderr}");
    assert!(!stderr.contains("secret"), "debug log 不得記錄變數值：{stderr}");
}
