//! SA-314 端到端測試共用：127.0.0.1 模型 stub 與隔離的執行環境。

#[path = "../common/signals.rs"]
mod signals;

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(60);
const CLASSIFIER: &str = "You are a permission classifier";
pub const OTHER_SESSION: &str = "11111111-2222-4333-8444-555555555555";

pub type Call = (String, Value);
/// 工具結果：（內容, is_error）。
pub type ToolResult = (String, bool);
type Requests = Arc<Mutex<Vec<Value>>>;

pub fn call(name: &str, args: Value) -> Call {
    (name.to_string(), args)
}

pub fn bash(command: &str) -> Call {
    call("bash", json!({"command": command}))
}

pub struct Exec {
    pub stdout: String,
    pub stderr: String,
    pub status: Value,
}

pub fn exec(text: &str) -> Exec {
    let v: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let field = |k: &str| v[k].as_str().unwrap_or_else(|| panic!("no {k}: {text}")).to_string();
    Exec { stdout: field("stdout"), stderr: field("stderr"), status: v["status"].clone() }
}

/// 訊息中的存檔路徑。
pub fn saved_path(stdout: &str) -> PathBuf {
    let rest = stdout.split_once("Full output saved to: ").unwrap_or_else(|| panic!("not saved: {}", stdout.chars().take(300).collect::<String>())).1;
    PathBuf::from(rest.lines().next().unwrap())
}

/// `<session-id>/tool-results/<檔案>` 的 session id。
pub fn id_of(path: &Path) -> String {
    path.ancestors().nth(2).unwrap().file_name().unwrap().to_string_lossy().into_owned()
}

pub fn wait_for<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(start.elapsed() < DEADLINE, "等不到{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn read_request(stream: &TcpStream) -> Option<Value> {
    let mut reader = BufReader::new(stream);
    let (mut first, mut len) = (String::new(), 0usize);
    let _ = reader.read_line(&mut first);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    first.starts_with("POST ").then(|| serde_json::from_slice(&body).ok()).flatten()
}

/// 請求中的工具結果，依出現順序。
fn results(request: &Value) -> Vec<ToolResult> {
    let messages = request["messages"].as_array().cloned().unwrap_or_default();
    let blocks = messages.iter().filter_map(|m| m["content"].as_array()).flatten();
    blocks
        .filter(|b| b["type"] == "tool_result")
        .map(|b| (b["content"].as_str().unwrap_or_default().to_string(), b["is_error"] == true))
        .collect()
}

/// 每輪一個工具呼叫；`script` 回 `None` 時以純文字 `DONE` 結束。
fn start_stub(script: impl Fn(usize, &[ToolResult]) -> Option<Call> + Send + 'static) -> (u16, Requests) {
    let script = move |_: &str, turn: usize, done: &[ToolResult]| script(turn, done);
    let (port, requests, _) = start_judged_stub(script, |_| Some("allow")); // auto 模式的分類器：一律允許
    (port, requests)
}

/// 同 [`start_stub`]；分類器請求以 `classify`（引數為提示全文）回覆，`None` 為 HTTP 500。另回傳收到的提示。
fn start_judged_stub(
    script: impl Fn(&str, usize, &[ToolResult]) -> Option<Call> + Send + 'static,
    classify: impl Fn(&str) -> Option<&'static str> + Send + 'static,
) -> (u16, Requests, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Requests::default();
    let log = Arc::clone(&requests);
    let prompts = Arc::new(Mutex::new(Vec::new()));
    let asked = Arc::clone(&prompts);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (status, reply) = match read_request(&stream) {
                None => ("404 Not Found", json!({})),
                // 分類器請求不計入對話
                Some(request) if request.to_string().contains(CLASSIFIER) => {
                    let prompt = prompt_text(&request);
                    let answer = classify(&prompt);
                    asked.lock().unwrap().push(prompt);
                    match answer {
                        Some(text) => ("200 OK", json!({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":text}],
                            "stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}})),
                        None => ("500 Internal Server Error", json!({"type":"error","error":{"type":"api_error","message":"stub failure"}})),
                    }
                }
                Some(request) => {
                    let done = results(&request);
                    let turn = done.len();
                    let first = first_text(&request);
                    log.lock().unwrap().push(request);
                    let (content, stop) = match script(&first, turn, &done) {
                        Some((name, input)) => (json!({"type":"tool_use","id":format!("t{turn}"),"name":name,"input":input}), "tool_use"),
                        None => (json!({"type":"text","text":"DONE"}), "end_turn"),
                    };
                    ("200 OK", json!({"id":"m","type":"message","role":"assistant","model":"moda","content":[content],
                        "stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}))
                }
            };
            let reply = reply.to_string();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (port, requests, prompts)
}

/// 首則訊息的文字：用來分辨主對話與子代理。
pub fn first_text(request: &Value) -> String {
    let content = request["messages"][0]["content"].clone();
    let blocks = content.as_array().into_iter().flatten().filter_map(|b| b["text"].as_str());
    content.as_str().map(String::from).unwrap_or_else(|| blocks.collect())
}

/// 最後一則訊息的文字。
fn prompt_text(request: &Value) -> String {
    let content = request["messages"].as_array().and_then(|m| m.last()).map(|m| m["content"].clone()).unwrap_or_default();
    let blocks = content.as_array().into_iter().flatten().filter_map(|b| b["text"].as_str());
    content.as_str().map(String::from).unwrap_or_else(|| blocks.collect())
}

/// 指定分類器回覆的一次執行。
pub struct Judged {
    pub run: Run,
    pub status: ExitStatus,
    /// 分類器收到的提示，依序。
    pub prompts: Vec<String>,
}

pub struct Run {
    results: Vec<ToolResult>,
    /// 模型收到的每個請求。
    #[allow(dead_code)]
    pub requests: Vec<Value>,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// 模型收到的第 `i` 個工具結果。
    pub fn result(&self, i: usize) -> ToolResult {
        self.results.get(i).cloned().unwrap_or_else(|| panic!("no result {i}: {}\n{}", self.stdout, self.stderr))
    }

    pub fn exec(&self, i: usize) -> Exec {
        exec(&self.result(i).0)
    }
}

/// 執行中的 ommd；drop 時終止。
pub struct Running {
    child: Child,
    stdout: PathBuf,
}

impl Running {
    pub fn signal(&self, signal: i32) {
        unsafe { libc::kill(self.child.id() as i32, signal) };
    }

    pub fn stdout(&self) -> String {
        std::fs::read_to_string(&self.stdout).unwrap_or_default()
    }

    pub fn wait(&mut self) -> ExitStatus {
        wait_for("ommd 結束", || self.child.try_wait().unwrap())
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `home`、`work`（工作目錄）、`sessions`、`tmp`（TMPDIR）與外部檔案 `secret.txt`。
pub struct Env {
    base: TempDir,
    settings: Value,
    vars: Vec<(String, String)>,
    home: String,
}

impl Env {
    pub fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-sa314-").tempdir().unwrap();
        for dir in ["home/.ommd", "registry", "work", "sessions", "memory", "scratch", "tmp", "interrupts", "log"] {
            std::fs::create_dir_all(base.path().join(dir)).unwrap();
        }
        std::fs::write(base.path().join("secret.txt"), "SECRET\nSECRET\nSECRET\n").unwrap();
        Self { base, settings: json!({"permissions": {"allow": ["Bash"]}}), vars: Vec::new(), home: "home".into() }
    }

    pub fn at(&self, rel: &str) -> PathBuf {
        self.base.path().join(rel)
    }

    /// 之後啟動的會話以 `rel`（相對於此 Env）當作 `HOME`；預設 `home`。設定檔一併寫入該處。
    #[allow(dead_code)]
    pub fn use_home(&mut self, rel: &str) {
        self.home = rel.to_string();
    }

    pub fn setting(mut self, key: &str, value: Value) -> Self {
        self.settings[key] = value;
        self
    }

    pub fn permission(mut self, kind: &str, rule: &str) -> Self {
        self.settings["permissions"][kind] = json!([rule]);
        self
    }

    pub fn block_reads(mut self) -> Self {
        self.settings["permissions"]["blockReadsOutsideWorkingDirectories"] = json!(true);
        self
    }

    pub fn var(mut self, key: &str, value: &str) -> Self {
        self.vars.push((key.into(), value.into()));
        self
    }

    /// 另一個工作階段的存檔。
    pub fn other_session(&self) {
        let dir = self.at("sessions").join(OTHER_SESSION).join("tool-results");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("x.txt"), "SECRET\nSECRET\nSECRET\n").unwrap();
    }

    /// sessions 目錄下所有 `tool-results` 內的檔案。
    pub fn saved_files(&self) -> Vec<PathBuf> {
        let dirs = std::fs::read_dir(self.at("sessions")).unwrap().flatten().map(|e| e.path().join("tool-results"));
        dirs.filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|e| e.path()).collect()
    }

    pub fn temp_files(&self) -> Vec<PathBuf> {
        std::fs::read_dir(self.at("tmp")).unwrap().flatten().map(|e| e.path()).collect()
    }

    pub fn assert_no_temp_files(&self) {
        assert_eq!(self.temp_files(), Vec::<PathBuf>::new());
    }

    pub fn command(&self, args: &[&str], port: u16) -> Command {
        let home = self.at(&self.home);
        std::fs::create_dir_all(home.join(".ommd")).unwrap();
        std::fs::write(home.join(".ommd/settings.json"), self.settings.to_string()).unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("LC_ALL", "C.UTF-8")
            .env("HOME", home)
            // D-287：登記根目錄固定在本 Env 的 tempdir，不觸碰真實家目錄（僅測試建置生效）。
            .env("OMMD_TEST_REGISTRY_ROOT", self.at("registry"))
            .env("TMPDIR", self.at("tmp"))
            .env("OMMD_SESSIONS_DIR", self.at("sessions"))
            .env("OMMD_MEMORY_DIR", self.at("memory"))
            .env("OMMD_TMPDIR", self.at("scratch"))
            .env("OMMD_INTERRUPT_DIR", self.at("interrupts"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .envs(self.vars.iter().map(|(k, v)| (k, v)))
            .current_dir(self.at("work"));
        cmd
    }

    fn start(&self, args: &[&str], port: u16) -> Running {
        let stdout = self.at("log/stdout");
        let file = |p: &Path| std::fs::File::create(p).unwrap();
        let mut cmd = self.command(args, port);
        cmd.stdin(Stdio::piped()).stdout(file(&stdout)).stderr(file(&self.at("log/stderr")));
        // 測試行程被 SIGKILL 時一起結束；否則 stub 消失後，`-p` 會一直重試到次數用完。
        #[cfg(target_os = "linux")]
        unsafe {
            use std::os::unix::process::CommandExt;
            let parent = std::process::id() as libc::pid_t;
            // SAFETY: prctl／getppid 皆為 async-signal-safe。
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) < 0 || libc::getppid() != parent {
                    return Err(std::io::Error::last_os_error());
                }
                signals::restore_defaults()
            });
        }
        Running { child: cmd.spawn().expect("spawn ommd"), stdout }
    }

    pub fn spawn(&self, args: &[&str], script: impl Fn(usize, &[ToolResult]) -> Option<Call> + Send + 'static) -> Running {
        self.start(args, start_stub(script).0)
    }

    /// `ommd <args> -p go`；結束碼必須是 0。
    pub fn print_with(&self, args: &[&str], script: impl Fn(usize, &[ToolResult]) -> Option<Call> + Send + 'static) -> Run {
        let (port, requests) = start_stub(script);
        let args: Vec<&str> = args.iter().copied().chain(["-p", "go"]).collect();
        let (run, status) = self.finish(&args, port, &requests);
        assert!(status.success(), "{args:?}: {status:?}\n{}", run.stderr);
        run
    }

    /// 同 [`Env::print_with`]；`script` 另外收到該對話首則訊息的文字。
    pub fn print_by_conversation(&self, args: &[&str], script: impl Fn(&str, usize, &[ToolResult]) -> Option<Call> + Send + 'static) -> Run {
        let (port, requests, _) = start_judged_stub(script, |_| Some("allow"));
        let args: Vec<&str> = args.iter().copied().chain(["-p", "go"]).collect();
        let (run, status) = self.finish(&args, port, &requests);
        assert!(status.success(), "{args:?}: {status:?}\n{}", run.stderr);
        run
    }

    /// `ommd -p go`，依序呼叫 `calls`；分類器請求以 `classify` 回覆（`None` 為 HTTP 500）。不檢查結束碼。
    pub fn print_judged(&self, calls: Vec<Call>, classify: impl Fn(&str) -> Option<&'static str> + Send + 'static) -> Judged {
        let (port, requests, prompts) = start_judged_stub(move |_, turn, _| calls.get(turn).cloned(), classify);
        let (run, status) = self.finish(&["-p", "go"], port, &requests);
        let prompts = prompts.lock().unwrap().clone();
        Judged { run, status, prompts }
    }

    fn finish(&self, args: &[&str], port: u16, requests: &Requests) -> (Run, ExitStatus) {
        let mut child = self.start(args, port);
        let status = child.wait();
        let stderr = std::fs::read_to_string(self.at("log/stderr")).unwrap_or_default();
        let requests = requests.lock().unwrap().clone();
        let results = requests.last().map(results).unwrap_or_default();
        (Run { results, requests, stdout: child.stdout(), stderr }, status)
    }

    pub fn print(&self, args: &[&str], calls: Vec<Call>) -> Run {
        self.print_with(args, move |turn, _| calls.get(turn).cloned())
    }
}
