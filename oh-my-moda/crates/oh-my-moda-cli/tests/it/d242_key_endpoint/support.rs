//! D-242 測試共用：隔離 HOME、假金鑰、記錄全部請求的本機 stub，以及金鑰外洩掃描。
//!
//! 子行程一律 `env_clear()`，不繼承執行者的金鑰變數；端點一律是本機 stub。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// `<A>`：`ANTHROPIC_*` 的假值。兩個變數用不同的值，才能分辨送出的是哪一個。
pub const A: &str = "FAKE-D242-ANTH-KEY";
pub const A_TOKEN: &str = "FAKE-D242-ANTH-TOKEN";
/// `<M>`：moda 金鑰的假值。
pub const M: &str = "FAKE-D242-MODA";
/// `<O>`：`OMMD_*` 的假值。
pub const O: &str = "FAKE-D242-OMMD";
/// 忽略提示與舊名警告的特徵文字。
pub const IGNORED: &str = "warning: 已忽略 ";
pub const LEGACY_WARNING: &str = "偵測到舊版環境變數";

/// 提示內含這些字串時，stub 改變回覆。
pub const CALL_BASH: &str = "D242-CALL-BASH";
/// 提示含「此字串＋命令＋`;`」時，stub 要求以 Bash 執行該命令；命令不可含引號。
#[allow(dead_code)] // D-145 使用
pub const RUN: &str = "D145-RUN=";
pub const CALL_AGENT: &str = "D242-CALL-AGENT";
pub const FAIL_MAIN: &str = "D242-FAIL-MAIN";
pub const SUB_PROMPT: &str = "D242-SUB-PROMPT";
const CLASSIFIER_MARK: &str = "You are a permission classifier";

pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// 記錄每個請求（標頭＋本文）的本機端點。
#[derive(Clone)]
pub struct Stub {
    port: u16,
    log: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    pub fn start(bash_env: PathBuf) -> Self {
        Self::on("127.0.0.1:0", bash_env)
    }

    pub fn on(addr: &str, bash_env: PathBuf) -> Self {
        let listener = TcpListener::bind(addr).expect("bind stub");
        let stub = Self { port: listener.local_addr().unwrap().port(), log: Arc::default() };
        let log = Arc::clone(&stub.log);
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let (log, bash_env) = (Arc::clone(&log), bash_env.clone());
                std::thread::spawn(move || serve(&mut stream, &log, &bash_env));
            }
        });
        stub
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn requests(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    pub fn hits(&self) -> usize {
        self.log.lock().unwrap().len()
    }

    /// 每個請求帶的金鑰（`x-api-key` 與 `Authorization`），依收到的順序。
    pub fn keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        for request in self.requests() {
            let head = request.split("\r\n\r\n").next().unwrap_or_default().to_string();
            for line in head.lines() {
                let Some((name, value)) = line.split_once(':') else { continue };
                match name.to_ascii_lowercase().as_str() {
                    "x-api-key" => keys.push(value.trim().to_string()),
                    "authorization" => keys.push(value.trim().trim_start_matches("Bearer ").to_string()),
                    _ => {}
                }
            }
        }
        keys
    }
}

pub struct Sandbox {
    _dir: tempfile::TempDir,
    root: PathBuf,
    pub stub: Stub,
    envs: Vec<(String, String)>,
    inputs: Mutex<Vec<PathBuf>>,
}

impl Sandbox {
    /// 沒有設定端點，也沒有任何金鑰；呼叫端必須先指定端點才能執行會送出請求的命令。
    pub fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d242-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["home/.ommd", "home/.claude", "proj", "tmp"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("managed.json"), "{}").unwrap();
        let stub = Stub::start(root.join("bash.env"));
        let sb = Self { _dir: dir, root, stub, envs: Vec::new(), inputs: Mutex::default() };
        sb.with("OMMD_MODEL", "moda")
    }

    /// 端點為 `OMMD_BASE_URL`（AC-184-09 的環境，尚未設定金鑰）。
    pub fn ommd_endpoint() -> Self {
        let sb = Self::new();
        let url = sb.stub.url();
        sb.with("OMMD_BASE_URL", &url)
    }

    /// 端點為 `ANTHROPIC_BASE_URL`。
    pub fn anthropic_endpoint() -> Self {
        let sb = Self::new();
        let url = sb.stub.url();
        sb.with("ANTHROPIC_BASE_URL", &url)
    }

    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.without_mut(key);
        self.envs.push((key.into(), value.into()));
        self
    }

    pub fn without(mut self, key: &str) -> Self {
        self.without_mut(key);
        self
    }

    fn without_mut(&mut self, key: &str) {
        self.envs.retain(|(k, _)| k != key);
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// 寫入測試的輸入檔；掃描外洩時略過這些檔。
    pub fn write(&self, rel: &str, content: &Value) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content.to_string()).unwrap();
        self.inputs.lock().unwrap().push(path);
    }

    pub fn store_key(&self, value: &str) {
        self.write(
            "home/.ommd/.credentials.json",
            &json!({"version": 1, "credentials": [{
                "provider": "moda", "method": "ApiKey", "value": value, "created_at": "2026-12-24T00:00:00Z"
            }]}),
        );
    }

    pub fn setup_token(&self, value: &str) {
        self.write("home/.ommd/token.json", &json!({"version": 1, "token": value, "created_at": "2026-12-24T00:00:00Z"}));
    }

    /// `~/.claude/settings.json` 的 `env` 區塊。
    pub fn claude_env(&self, env: Value) {
        self.write("home/.claude/settings.json", &json!({"env": env}));
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.env_clear()
            .current_dir(self.path("proj"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("TMPDIR", self.path("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .env("LC_ALL", "C.UTF-8")
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .args(args);
        cmd
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.run_with_stdin(args, "")
    }

    pub fn run_with_stdin(&self, args: &[&str], stdin: &str) -> Output {
        let out = assert_cmd::Command::from_std(self.command(args))
            .write_stdin(stdin.to_owned())
            .timeout(Duration::from_secs(60))
            .output()
            .expect("run ommd");
        Output {
            code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    /// `-p`，並寫出除錯記錄供外洩掃描。
    pub fn print(&self, prompt: &str) -> Output {
        self.print_with(&[], prompt)
    }

    pub fn print_with(&self, extra: &[&str], prompt: &str) -> Output {
        let log = self.path("debug.log");
        let mut args = vec!["--debug-file", log.to_str().unwrap()];
        args.extend_from_slice(extra);
        args.extend_from_slice(&["-p", prompt]);
        self.run(&args)
    }

    /// L3：`secret` 不得出現在請求、輸出，或沙盒內 ommd 寫出的任何檔案（會話、除錯記錄、暫存檔）。
    #[track_caller]
    pub fn assert_absent(&self, secret: &str, o: &Output) {
        for request in self.stub.requests() {
            assert!(!request.contains(secret), "{secret} 出現在請求：{request}");
        }
        self.assert_not_printed(secret, o);
    }

    /// 同上，但允許出現在送往 stub 的請求（該金鑰正常送出的案例）。
    #[track_caller]
    pub fn assert_not_printed(&self, secret: &str, o: &Output) {
        assert!(!o.stdout.contains(secret), "{secret} 出現在 stdout：{}", o.stdout);
        assert!(!o.stderr.contains(secret), "{secret} 出現在 stderr：{}", o.stderr);
        let inputs = self.inputs.lock().unwrap().clone();
        for file in files_under(&self.root) {
            let content = std::fs::read(&file).unwrap_or_default();
            let found = content.windows(secret.len()).any(|w| w == secret.as_bytes());
            assert!(!found || inputs.contains(&file), "{secret} 出現在 {}", file.display());
        }
    }

    /// 所有請求都只帶 `key`，而且至少有一個請求。
    #[track_caller]
    pub fn assert_only_key(&self, key: &str, o: &Output) {
        let keys = self.stub.keys();
        assert!(!keys.is_empty(), "stub 沒有收到帶金鑰的請求\nstdout: {}\nstderr: {}", o.stdout, o.stderr);
        assert!(keys.iter().all(|k| k == key), "預期只有 {key}：{keys:?}\nstderr: {}", o.stderr);
    }
}

pub fn count(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        match entry.file_type() {
            Ok(t) if t.is_dir() => found.extend(files_under(&entry.path())),
            Ok(t) if t.is_file() => found.push(entry.path()),
            _ => {}
        }
    }
    found
}

fn serve(stream: &mut TcpStream, log: &Mutex<Vec<String>>, bash_env: &Path) {
    let request = read_request(stream);
    if request.is_empty() {
        return; // 只建立連線（doctor 的連線測試）
    }
    let (status, body) = respond(&request, bash_env);
    log.lock().unwrap().push(request);
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nx-should-retry: false\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize =
            head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn message(block: Value, stop: &str) -> (&'static str, String) {
    let body = json!({
        "id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [block],
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
    });
    ("200 OK", body.to_string())
}

fn respond(request: &str, bash_env: &Path) -> (&'static str, String) {
    let first = request.lines().next().unwrap_or_default();
    if first.contains("/models") {
        return ("200 OK", r#"{"data":[{"id":"moda"},{"id":"other"}]}"#.into());
    }
    if first.starts_with("GET ") {
        return ("200 OK", "file-content".into());
    }
    if first.contains("/chat/completions") {
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"pong"},"finish_reason":"stop"}]}"#;
        return ("200 OK", body.into());
    }
    let text = |t: &str| message(json!({"type": "text", "text": t}), "end_turn");
    if request.contains(CLASSIFIER_MARK) {
        return text("allow");
    }
    if request.contains(FAIL_MAIN) && request.contains(r#""model":"moda""#) {
        return ("503 Service Unavailable", r#"{"type":"error","error":{"type":"api_error","message":"down"}}"#.into());
    }
    let tool = |name: &str, input: Value| {
        message(json!({"type": "tool_use", "id": "toolu_d242", "name": name, "input": input}), "tool_use")
    };
    if !request.contains("tool_result") {
        if request.contains(CALL_BASH) {
            return tool("bash", json!({"command": format!("env -0 > '{}'", bash_env.display())}));
        }
        if let Some((command, _)) = request.split_once(RUN).and_then(|(_, rest)| rest.split_once(';')) {
            return tool("bash", json!({"command": command}));
        }
        if request.contains(CALL_AGENT) {
            let input = json!({"description": "d", "prompt": SUB_PROMPT, "subagent_type": "general-purpose"});
            return tool("Agent", input);
        }
    }
    text("pong")
}
