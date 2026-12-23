//! SA-341 HTTP hook 測試用的本機 stub（hook 服務與 proxy）與有逾時的 ommd 執行。
use crate::harness::Env;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單次 ommd 執行的上限；超過即終止並使測試失敗。
const RUN_LIMIT: Duration = Duration::from_secs(60);
const PROXY_VARS: &[&str] = &["HTTP_PROXY", "http_proxy", "HTTPS_PROXY", "https_proxy", "NO_PROXY", "no_proxy", "ALL_PROXY", "all_proxy"];

/// 收到的一個請求。
#[derive(Clone, Debug)]
pub struct Request {
    pub head: String,
    pub body: Vec<u8>,
}

impl Request {
    pub fn line(&self) -> &str {
        self.head.lines().next().unwrap_or_default()
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().skip(1).find_map(|l| {
            let (n, v) = l.split_once(':')?;
            n.eq_ignore_ascii_case(name).then(|| v.trim())
        })
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

/// 記錄請求的本機伺服器；`answer` 依序號（從 1 起）與請求寫出回應。
pub struct Stub {
    pub port: u16,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Stub {
    pub fn start(answer: impl Fn(usize, &Request, &mut TcpStream) + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (log, answer) = (Arc::clone(&seen), Arc::new(answer));
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let (log, answer) = (Arc::clone(&log), Arc::clone(&answer));
                std::thread::spawn(move || {
                    while let Some(request) = read_request(&mut stream) {
                        let n = {
                            let mut log = log.lock().unwrap();
                            log.push(request.clone());
                            log.len()
                        };
                        answer(n, &request, &mut stream);
                        // CONNECT 成功後，同一條連線上接著是通道內的請求；443 接著是 TLS，stub 不支援而直接關閉。
                        if !request.line().starts_with("CONNECT") || request.line().contains(":443 ") {
                            return;
                        }
                    }
                });
            }
        });
        Self { port, seen }
    }

    /// 每次都回同一個狀態碼與內容。
    pub fn fixed(status: u16, body: impl Into<String>) -> Self {
        let body = body.into();
        Self::start(move |_, _, s| respond(s, status, &body))
    }

    /// 轉送模型請求、記錄 CONNECT 的 proxy；`tunnel` 為 false 時以 403 拒絕，否則自己扮演目的端回空內容。
    pub fn proxy(tunnel: bool) -> Self {
        Self::start(move |_, request, s| match request.line() {
            l if l.starts_with("CONNECT") && !tunnel => respond(s, 403, ""),
            l if l.starts_with("CONNECT") => {
                let _ = s.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n");
            }
            l if l.contains("://") => forward(request, s),
            _ => respond(s, 200, ""),
        })
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/hook", self.port)
    }

    pub fn requests(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }

    /// 模型請求以外的請求（proxy 用）。
    pub fn non_model_lines(&self) -> Vec<String> {
        self.requests().iter().map(|r| r.line().to_string()).filter(|l| !l.contains("/v1/")).collect()
    }
}

pub fn respond(stream: &mut TcpStream, status: u16, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
}

/// 把 absolute-form 請求原樣送到 127.0.0.1 上的目的埠。
fn forward(request: &Request, client: &mut TcpStream) {
    let authority = request.line().split("://").nth(1).unwrap().split('/').next().unwrap();
    let port: u16 = authority.rsplit(':').next().unwrap().parse().unwrap();
    let mut upstream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    upstream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    upstream.write_all(request.head.as_bytes()).unwrap();
    upstream.write_all(b"\r\n\r\n").unwrap();
    upstream.write_all(&request.body).unwrap();
    let mut answer = Vec::new();
    let _ = upstream.read_to_end(&mut answer);
    let _ = client.write_all(&answer);
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let mut request = Request { head: String::from_utf8_lossy(&buf[..end]).into_owned(), body: Vec::new() };
        let len = request.header("content-length").map_or(0, |v| v.parse().unwrap());
        if buf.len() >= end + 4 + len {
            request.body = buf[end + 4..end + 4 + len].to_vec();
            return Some(request);
        }
    }
}

pub struct Outcome {
    /// Bash 是否執行。
    pub ran: bool,
    /// 送給使用者與留在磁碟上的所有輸出。
    pub stdout: String,
    pub stderr: String,
    /// HOME 內所有檔案的內容（逐字稿、debug log；不含設定檔）。
    pub files: String,
}

impl Outcome {
    /// 任何輸出或檔案中是否出現 `needle`。
    pub fn leaks(&self, needle: &str) -> bool {
        [&self.stdout, &self.stderr, &self.files].iter().any(|s| s.contains(needle))
    }
}

/// `ommd -p go`，bypassPermissions，輸出 stream-json 並開啟 hooks 除錯紀錄。
pub fn run(env: &Env, vars: &[(&str, &str)]) -> Outcome {
    let mut cmd: Command = env.command();
    for name in PROXY_VARS {
        cmd.env_remove(name);
    }
    let open = |name: &str| (File::create(env.path(name)).unwrap(), env.path(name));
    let ((stdout, out_path), (stderr, err_path)) = (open("stdout"), open("stderr"));
    let debug_log = env.path("home/debug.log");
    let mut child = cmd
        .envs(vars.iter().copied())
        .args(["-p", "go", "--permission-mode", "bypassPermissions", "--output-format", "stream-json", "--verbose"])
        .args(["--debug-file", debug_log.to_str().unwrap()])
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .spawn()
        .unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if start.elapsed() > RUN_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let read = |p| String::from_utf8_lossy(&std::fs::read(p).unwrap()).into_owned();
    let (stdout, stderr) = (read(out_path), read(err_path));
    assert!(status.is_some_and(|s| s.success()), "{status:?}\n{stderr}");
    let mut files = String::new();
    collect(&env.path("home"), &mut files);
    Outcome { ran: env.path("marker").exists(), stdout, stderr, files }
}

fn collect(dir: &std::path::Path, out: &mut String) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.file_name().is_some_and(|n| n != "settings.json") {
            out.push_str(&String::from_utf8_lossy(&std::fs::read(&path).unwrap()));
        }
    }
}

/// 只有一個 PreToolUse handler 的設定。
pub fn pre_tool(handler: Value) -> Value {
    json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [handler]}]}})
}

/// `handler` 加上 `"onFailure": "block"`。
pub fn blocking(mut handler: Value) -> Value {
    handler["onFailure"] = json!("block");
    handler
}
