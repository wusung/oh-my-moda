//! SA-359（REQ-319 第一批）CLI 層測試的 harness：
//! - [`Stub`]：本機 HTTP 伺服器，記錄每個 TCP 連線（accept）與每個請求。
//! - [`ommd`]：以隔離的 HOME、專案目錄、環境執行 ommd，模型由 [`Model`] 依序回覆。

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 一個收到的 HTTP 請求。
#[derive(Clone, Debug)]
pub struct Req {
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Req {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    pub fn rpc(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
    pub fn rpc_method(&self) -> String {
        self.rpc()["method"].as_str().unwrap_or_default().to_string()
    }
}

pub struct Resp {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Resp {
    pub fn new(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> Self {
        Self { status, content_type: content_type.to_string(), body: body.into() }
    }
    pub fn json(v: Value) -> Self {
        Self::new(200, "application/json", v.to_string())
    }
}

type Handler = Arc<dyn Fn(&Req) -> Resp + Send + Sync>;

/// 本機 HTTP 伺服器。`accepts` 在 `accept` 時加一（不是請求數）。
pub struct Stub {
    pub port: u16,
    pub accepts: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<Req>>>,
}

impl Stub {
    pub fn start(handler: impl Fn(&Req) -> Resp + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let accepts = Arc::new(AtomicUsize::new(0));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (count, sink) = (accepts.clone(), seen.clone());
        let handler: Handler = Arc::new(handler);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                count.fetch_add(1, Ordering::SeqCst);
                let (sink, handler) = (sink.clone(), handler.clone());
                std::thread::spawn(move || serve_http(stream, &sink, &handler));
            }
        });
        Self { port, accepts, seen }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    pub fn seen(&self) -> Vec<Req> {
        self.seen.lock().unwrap().clone()
    }

    pub fn count(&self, method: &str) -> usize {
        self.seen().iter().filter(|r| r.rpc_method() == method).count()
    }
}

fn serve_http(mut stream: TcpStream, sink: &Mutex<Vec<Req>>, handler: &Handler) {
    let Some(req) = read_http(&stream) else { return };
    sink.lock().unwrap().push(req.clone());
    let resp = handler(&req);
    let head = format!(
        "HTTP/1.1 {} STUB\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        resp.status,
        resp.content_type,
        resp.body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&resp.body);
}

fn read_http(stream: &TcpStream) -> Option<Req> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let target = line.split_whitespace().nth(1)?.to_string();
    let mut headers = Vec::new();
    let mut len = 0;
    loop {
        let mut raw = String::new();
        reader.read_line(&mut raw).ok()?;
        let raw = raw.trim_end();
        if raw.is_empty() {
            break;
        }
        if let Some((k, v)) = raw.split_once(':') {
            let (k, v) = (k.trim().to_string(), v.trim().to_string());
            if k.eq_ignore_ascii_case("content-length") {
                len = v.parse().unwrap_or(0);
            }
            headers.push((k, v));
        }
    }
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body).ok()?;
    Some(Req { target, headers, body: String::from_utf8_lossy(&body).into_owned() })
}

/// 一般的 MCP 伺服器：工具 `echo`（第一頁）與 `other`（第二頁），資源 `mem://x`，初始化含 instructions。
pub fn mcp(req: &Req) -> Resp {
    let id = req.rpc()["id"].clone();
    let params = req.rpc()["params"].clone();
    match req.rpc_method().as_str() {
        "initialize" => Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": {
            "protocolVersion": "2025-11-25", "capabilities": {"tools": {}, "resources": {}},
            "serverInfo": {"name": "stub", "version": "1"}, "instructions": "SA359-INSTRUCTIONS"
        }})),
        "tools/list" => {
            let page = if params["cursor"].is_null() {
                json!({"tools": [{"name": "echo", "inputSchema": {"type": "object"}}], "nextCursor": "p2"})
            } else {
                json!({"tools": [{"name": "other", "inputSchema": {"type": "object"}}]})
            };
            Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": page}))
        }
        "tools/call" => {
            let text = if params["name"] == "other" { "second page".to_string() } else { "hi".to_string() };
            Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": text}], "isError": false}}))
        }
        "resources/read" => Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": {
            "contents": [{"uri": params["uri"], "text": "hello resource"}]
        }})),
        m if m.starts_with("notifications/") || m.is_empty() => Resp::new(202, "text/plain", ""),
        _ => Resp::json(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "nope"}})),
    }
}

/// 模型 stub：依序回覆 `steps`（content 區塊），之後回 [`DONE`]；記錄每個 `/v1/messages` 請求的本文。
pub struct Model {
    pub port: u16,
    seen: Arc<Mutex<Vec<Value>>>,
}

pub const DONE: &str = "SA359-DONE";

impl Model {
    fn start(steps: Vec<Value>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        std::thread::spawn(move || {
            let mut turn = 0;
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let Some(req) = read_http(&stream) else { continue };
                let body: Value = serde_json::from_str(&req.body).unwrap_or(Value::Null);
                let block = if body["messages"].is_array() {
                    sink.lock().unwrap().push(body);
                    let block = steps.get(turn).cloned().unwrap_or(json!({"type": "text", "text": DONE}));
                    turn += 1;
                    block
                } else {
                    json!({"type": "text", "text": DONE})
                };
                let stop = if block["type"] == "tool_use" { "tool_use" } else { "end_turn" };
                let out = json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": [block],
                                 "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}});
                let text = out.to_string();
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                    text.len()
                );
            }
        });
        Self { port, seen }
    }
}

/// `ommd` 執行的設定。
#[derive(Default)]
pub struct Opts {
    /// 使用者層 `~/.claude.json` 的 `mcpServers`。
    pub user: Option<Value>,
    /// 專案根目錄的 `.mcp.json` 的 `mcpServers`（需核准）。
    pub project_mcp: Option<Value>,
    /// `--mcp-config` 檔案的 `mcpServers`（視為已核准）。
    pub mcp_config: Option<Value>,
    /// `--permission-prompt-tool` 的值（`mcp__<server>__<tool>`）。
    pub permission_prompt_tool: Option<String>,
    /// 專案 `.claude/settings.json`。
    pub settings: Option<Value>,
    /// 使用者層設定 `home/.ommd/settings.json`（可核准專案 `.mcp.json`，專案層不能核准，見 D-137）。
    pub user_settings: Option<Value>,
    /// managed 設定檔的原文（預設 `{}`）。
    pub managed: Option<String>,
    /// 額外環境變數（`env_clear` 之後套用）。
    pub envs: Vec<(String, String)>,
    /// 模型依序回覆的 content 區塊。
    pub steps: Vec<Value>,
}

/// 執行結果。
pub struct Out {
    pub ok: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// 模型收到的 `/v1/messages` 本文。
    pub requests: Vec<Value>,
    /// 暫存目錄：必須活到結果用完。
    pub _dir: tempfile::TempDir,
}

impl Out {
    pub fn all(&self) -> String {
        format!("{}\n{}", self.stdout, self.stderr)
    }
    /// 所有模型請求的文字（含系統提示與工具結果）。
    pub fn model_text(&self) -> String {
        self.requests.iter().map(Value::to_string).collect::<Vec<_>>().join("\n")
    }
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// 執行 `ommd <args>`。`proj` 為工作目錄，`home` 為 HOME。
pub fn ommd(args: &[&str], opts: Opts) -> Out {
    let dir = tempfile::tempdir().unwrap();
    let (home, proj) = (dir.path().join("home"), dir.path().join("proj"));
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&proj).unwrap();
    if let Some(user) = &opts.user {
        write(&home.join(".claude.json"), &json!({"mcpServers": user}).to_string());
    }
    if let Some(project) = &opts.project_mcp {
        write(&proj.join(".mcp.json"), &json!({"mcpServers": project}).to_string());
    }
    if let Some(settings) = &opts.settings {
        write(&proj.join(".claude/settings.json"), &settings.to_string());
    }
    if let Some(settings) = &opts.user_settings {
        write(&home.join(".ommd/settings.json"), &settings.to_string());
    }
    let managed = dir.path().join("managed.json");
    write(&managed, opts.managed.as_deref().unwrap_or("{}"));
    let mut cmd_args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    if let Some(servers) = &opts.mcp_config {
        let config = dir.path().join("mcp-config.json");
        write(&config, &json!({"mcpServers": servers}).to_string());
        cmd_args.push("--mcp-config".into());
        cmd_args.push(config.display().to_string());
    }
    if let Some(tool) = &opts.permission_prompt_tool {
        cmd_args.push("--permission-prompt-tool".into());
        cmd_args.push(tool.clone());
    }

    let model = Model::start(opts.steps.clone());
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.env_clear()
        .current_dir(&proj)
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("LC_ALL", "C.UTF-8")
        .env("TERM", "xterm")
        .env("HOME", &home)
        .env("OMMD_MEMORY_DIR", &home)
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", model.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("MCP_TIMEOUT", "10000")
        .envs(opts.envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .stdin(Stdio::null())
        .args(&cmd_args);
    let out = cmd.output().unwrap();
    let requests = model.seen.lock().unwrap().clone();
    Out {
        ok: out.status.success(),
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        requests,
        _dir: dir,
    }
}

/// 單一工具呼叫的模型步驟。
pub fn call(name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": "toolu_1", "name": name, "input": input})
}
