//! D-113 測試共用：隔離 HOME、假金鑰、兼作 HTTP proxy 的本機 stub。

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const ENDPOINT: &str = "http://endpoint.test";
pub const KEY: &str = "sk-fake-d113-user-key";
pub const PROJECT_KEY: &str = "sk-fake-d113-project-key";
pub const SETUP_CREDENTIAL: &str = "sk-fake-d113-setup-credential";
/// 使用者訊息含此字串時，stub 要求執行一次 `env` 並寫到 `bash.env`。
pub const CALL_BASH: &str = "D113-CALL-BASH";

pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub struct Sandbox {
    _dir: tempfile::TempDir,
    root: PathBuf,
    port: u16,
    log: Arc<Mutex<Vec<String>>>,
    envs: Vec<(String, String)>,
    cwd: String,
}

pub fn model_json(endpoint: &str, api_key: &str) -> String {
    serde_json::json!({"model": {"name": "moda", "endpoint": endpoint, "api_key": api_key}}).to_string()
}

impl Sandbox {
    pub fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d113-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["home/.ommd", "home/.claude", "proj/.claude", "mem"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("managed.json"), "{}").unwrap();
        let log = Arc::new(Mutex::new(Vec::new()));
        let port = start_stub(Arc::clone(&log), root.join("bash.env"));
        Self { _dir: dir, root, port, log, envs: Vec::new(), cwd: "proj".into() }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn env(&mut self, key: &str, value: &str) {
        self.envs.push((key.into(), value.into()));
    }

    pub fn cwd(&mut self, rel: &str) {
        self.cwd = rel.into();
    }

    pub fn write(&self, rel: &str, content: &str) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    pub fn store_key(&self) {
        let cred = serde_json::json!({"version": 1, "credentials": [{
            "provider": "moda", "method": "ApiKey", "value": KEY, "created_at": "2026-12-23T00:00:00Z"
        }]});
        self.write("home/.ommd/.credentials.json", &cred.to_string());
    }

    pub fn trust(&self, lines: &[&Path]) {
        let text: String = lines.iter().map(|l| format!("{}\n", l.display())).collect();
        self.write("home/.config/ommd/trusted-folders", &text);
    }

    pub fn trust_list(&self) -> Option<String> {
        std::fs::read_to_string(self.path("home/.config/ommd/trusted-folders")).ok()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.env_clear()
            .current_dir(self.path(&self.cwd))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("HTTP_PROXY", format!("http://127.0.0.1:{}", self.port))
            .env("http_proxy", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_MEMORY_DIR", self.path("mem"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_MODEL", "moda")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .args(args);
        cmd
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.run_with_stdin(args, "")
    }

    pub fn run_with_stdin(&self, args: &[&str], stdin: &str) -> Output {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn ommd");
        // 提前拒絕時子行程不讀 stdin，EPIPE 屬預期。
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let out = child.wait_with_output().expect("wait ommd");
        Output {
            code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    pub fn hits(&self) -> usize {
        self.log.lock().unwrap().len()
    }

    /// 所有收到的請求（標頭＋本文）。
    pub fn requests(&self) -> String {
        self.log.lock().unwrap().join("\n----\n")
    }

    #[track_caller]
    pub fn assert_blocked(&self, o: &Output, file: &str) {
        assert_eq!(self.hits(), 0, "不得送出請求：{}\nstderr: {}", self.requests(), o.stderr);
        assert_eq!(o.code, Some(1), "stdout: {}\nstderr: {}", o.stdout, o.stderr);
        assert_eq!(o.stdout, "", "stderr: {}", o.stderr);
        let file = self.path(file).display().to_string();
        for needle in ["not sending your API key to ", "endpoint.test", file.as_str(), "--trust-workspace"] {
            assert!(o.stderr.contains(needle), "缺少 {needle}：{}", o.stderr);
        }
        assert!(!o.stderr.contains(KEY) && !o.stderr.contains(PROJECT_KEY), "stderr: {}", o.stderr);
    }

    #[track_caller]
    pub fn assert_sent(&self, o: &Output, key: &str) {
        assert_eq!(o.code, Some(0), "stdout: {}\nstderr: {}", o.stdout, o.stderr);
        let header = format!("x-api-key: {key}");
        assert!(self.requests().contains(&header), "stub 未收到金鑰：{}\nstderr: {}", self.requests(), o.stderr);
        assert!(!o.stdout.contains(key) && !o.stderr.contains(key), "stdout: {}\nstderr: {}", o.stdout, o.stderr);
    }
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf);
        let Some((head, _)) = text.split_once("\r\n\r\n") else { continue };
        let len: usize = head
            .to_lowercase()
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if buf.len() >= head.len() + 4 + len {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn respond(request: &str, bash_env: &Path) -> String {
    let first = request.lines().next().unwrap_or_default();
    if first.contains("/v1/models") {
        return r#"{"data":[{"id":"moda"},{"id":"x"}]}"#.into();
    }
    if first.starts_with("GET ") {
        return "file-content".into();
    }
    if first.contains("/chat/completions") {
        return r#"{"choices":[{"message":{"role":"assistant","content":"pong"},"finish_reason":"stop"}]}"#.into();
    }
    let (block, stop) = if request.contains(CALL_BASH) && !request.contains("tool_result") {
        let command = format!("env > '{}'", bash_env.display());
        (serde_json::json!({"type": "tool_use", "id": "toolu_d113", "name": "bash", "input": {"command": command}}), "tool_use")
    } else {
        (serde_json::json!({"type": "text", "text": "pong"}), "end_turn")
    };
    serde_json::json!({
        "id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [block],
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn start_stub(log: Arc<Mutex<Vec<String>>>, bash_env: PathBuf) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let request = read_request(&mut stream);
            if request.is_empty() {
                continue; // 只建立連線（doctor 的連線測試），沒有送出請求
            }
            let body = respond(&request, &bash_env);
            log.lock().unwrap().push(request);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    port
}
