//! D-182 端到端測試共用：127.0.0.1 模型 stub、隔離的 HOME 與工作目錄、`-p` 與 pty 互動執行。

use serde_json::{json, Value};
use std::ffi::CString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
pub const PROMPT: &str = "go-d182";
type Requests = Arc<Mutex<Vec<Value>>>;

/// 模型送出的一個工具呼叫。
pub type Call = (String, Value);

pub fn call(name: &str, args: Value) -> Call {
    (name.to_string(), args)
}

/// 請求中的工具名稱（排序後）。
pub fn tool_names(request: &Value) -> Vec<String> {
    let tools = request["tools"].as_array().cloned().unwrap_or_default();
    let mut names: Vec<String> = tools.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect();
    names.sort();
    names
}

/// 讀一個 HTTP 請求；GET 回 `None`。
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
    if first.starts_with("POST ") { serde_json::from_slice(&body).ok() } else { None }
}

/// 第 n 個請求回覆 `script[n]` 的工具呼叫（id 為 `t<n>-<i>`）；空的或用完時回純文字 `DONE`。
fn start_stub(script: Vec<Vec<Call>>) -> (u16, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests: Requests = Arc::default();
    let log = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (status, reply) = match read_request(&stream) {
                None => ("404 Not Found", json!({})),
                Some(request) => {
                    let mut log = log.lock().unwrap();
                    let turn = log.len();
                    log.push(request);
                    let calls = script.get(turn).into_iter().flatten().enumerate();
                    let mut content: Vec<Value> =
                        calls.map(|(i, (n, a))| json!({"type":"tool_use","id":format!("t{turn}-{i}"),"name":n,"input":a})).collect();
                    let stop = if content.is_empty() { "end_turn" } else { "tool_use" };
                    if content.is_empty() {
                        content.push(json!({"type":"text","text":"DONE"}));
                    }
                    ("200 OK", json!({"id":"m","type":"message","role":"assistant","model":"moda","content":content,
                        "stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}))
                }
            };
            let reply = reply.to_string();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (port, requests)
}

/// 一次非互動執行的結果。
pub struct Run {
    pub requests: Vec<Value>,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    pub fn tools(&self, request: usize) -> Vec<String> {
        tool_names(self.requests.get(request).unwrap_or_else(|| panic!("no request {request}: {}", self.stderr)))
    }

    /// 第一輪第 `i` 個呼叫的（內容, is_error）。
    pub fn result(&self, i: usize) -> (String, bool) {
        let id = format!("t0-{i}");
        let messages = self.requests.last().unwrap()["messages"].as_array().cloned().unwrap_or_default();
        let mut blocks = messages.iter().filter_map(|m| m["content"].as_array()).flatten();
        let block = blocks.find(|b| b["type"] == "tool_result" && b["tool_use_id"] == id.as_str());
        let block = block.unwrap_or_else(|| panic!("no result {id}: {messages:#?}\n{}", self.stderr));
        (block["content"].as_str().unwrap_or_default().to_string(), block["is_error"] == true)
    }

    /// 「`fs` 已移除」警告的行數。
    pub fn fs_warnings(&self) -> usize {
        self.stderr.lines().filter(|l| l.contains("`fs`")).count()
    }

    /// stderr 中把 `fs` 當成一個詞提到的行數。
    pub fn fs_mentions(&self) -> usize {
        let word = |l: &&str| l.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w.eq_ignore_ascii_case("fs"));
        self.stderr.lines().filter(word).count()
    }
}

/// `<base>/home`、`<base>/work`（工作目錄）、`<base>/sessions`。
pub struct Env(TempDir);

impl Env {
    pub fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-d182-").tempdir().unwrap();
        for dir in ["home/.ommd", "work", "sessions", "memory", "tmp"] {
            std::fs::create_dir_all(base.path().join(dir)).unwrap();
        }
        Self(base)
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }

    /// 工作目錄內的路徑（不要求檔案存在）。
    pub fn at_work(&self, name: &str) -> PathBuf {
        self.at(&format!("work/{name}"))
    }

    /// 寫入工作目錄內的檔案。
    pub fn put(&self, name: &str, text: &str) {
        std::fs::write(self.at("work").join(name), text).unwrap();
    }

    pub fn get(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.at("work").join(name)).ok()
    }

    fn vars(&self, port: u16, extra: &[(&'static str, String)]) -> Vec<(&'static str, String)> {
        let path = |rel: &str| self.at(rel).display().to_string();
        let mut vars = vec![
            ("PATH", std::env::var("PATH").unwrap_or_default()),
            ("HOME", path("home")),
            ("OMMD_SESSIONS_DIR", path("sessions")),
            ("OMMD_MEMORY_DIR", path("memory")),
            ("OMMD_TMPDIR", path("tmp")),
            ("OMMD_TRUST_WORKSPACE", "1".to_string()),
            ("OMMD_BASE_URL", format!("http://127.0.0.1:{port}")),
            ("OMMD_AUTH_TOKEN", "test-fake-token".to_string()),
            ("OMMD_MODEL", "moda".to_string()),
            ("NO_COLOR", "1".to_string()),
        ];
        vars.extend(extra.iter().cloned());
        vars
    }

    /// 同 [`Env::command`]，另加行程環境變數（SA-017 的 `OMMD_RESTRICTED` 等）。
    pub fn command_env(&self, args: &[&str], settings: Value, script: Vec<Vec<Call>>, extra: &[(&'static str, String)]) -> Run {
        self.write_settings(&settings);
        let (port, requests) = start_stub(script);
        let out = Command::new(BIN)
            .args(args)
            .env_clear()
            .envs(self.vars(port, extra))
            .current_dir(self.at("work"))
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        let run = Run { requests: requests.lock().unwrap().clone(), stdout: text(&out.stdout), stderr: text(&out.stderr) };
        assert!(out.status.success(), "{args:?}: {:?}\n{}", out.status.code(), run.stderr);
        run
    }

    /// 同 [`Env::command_env`]，但不要求結束碼為 0；回傳 `(run, 結束碼)`。
    pub fn command_status(&self, args: &[&str], settings: Value, script: Vec<Vec<Call>>, extra: &[(&'static str, String)]) -> (Run, Option<i32>) {
        self.write_settings(&settings);
        let (port, requests) = start_stub(script);
        let out = Command::new(BIN)
            .args(args)
            .env_clear()
            .envs(self.vars(port, extra))
            .current_dir(self.at("work"))
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        let run = Run { requests: requests.lock().unwrap().clone(), stdout: text(&out.stdout), stderr: text(&out.stderr) };
        (run, out.status.code())
    }

    fn write_settings(&self, settings: &Value) {
        std::fs::write(self.at("home/.ommd/settings.json"), settings.to_string()).unwrap();
    }

    /// 執行 `ommd <args>`；結束碼必須是 0。
    pub fn command(&self, args: &[&str], settings: Value, script: Vec<Vec<Call>>) -> Run {
        self.write_settings(&settings);
        let (port, requests) = start_stub(script);
        let out = Command::new(BIN)
            .args(args)
            .env_clear()
            .envs(self.vars(port, &[]))
            .current_dir(self.at("work"))
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        let run = Run { requests: requests.lock().unwrap().clone(), stdout: text(&out.stdout), stderr: text(&out.stderr) };
        assert!(out.status.success(), "{args:?}: {:?}\n{}", out.status.code(), run.stderr);
        run
    }

    /// `ommd <args> -p`。
    pub fn print(&self, args: &[&str], settings: Value, script: Vec<Vec<Call>>) -> Run {
        let args: Vec<&str> = args.iter().copied().chain(["-p", PROMPT]).collect();
        self.command(&args, settings, script)
    }

    /// v0.10.0 以前留下的會話：模型呼叫過 `fs` 並讀到內容。
    pub fn old_session(&self, id: &str) {
        let work = self.at("work").canonicalize().unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let record = json!({"id": id, "created_unix": now, "last_used_unix": now, "runs": 1, "cwd": work});
        std::fs::write(self.at("sessions").join(format!("{id}.json")), record.to_string()).unwrap();
        let entries = [
            json!({"type": "user", "text": "old question"}),
            json!({"type": "assistant", "text": "", "tool_calls": [
                {"id": "old-1", "name": "fs", "arguments": {"operation": "read", "path": "secret.txt"}}]}),
            json!({"type": "tool_result", "tool_call_id": "old-1", "content": "{\"content\":\"OLD-FS-CONTENT\"}"}),
            json!({"type": "assistant", "text": "old answer"}),
        ];
        let lines: String = entries.iter().map(|e| format!("{e}\n")).collect();
        std::fs::write(self.at("sessions").join(format!("{id}.messages.jsonl")), lines).unwrap();
    }

    /// 在 pty 以互動模式執行：送出 `prompt`，stub 收到後 `/exit`。回傳含 `prompt` 的請求與畫面輸出。
    pub fn interactive(&self, args: &[&str], settings: Value, prompt: &str) -> (Vec<Value>, String) {
        self.write_settings(&settings);
        let (port, requests) = start_stub(vec![]);
        let vars = self.vars(port, &[]);
        let mut pty = Pty::spawn(args, &vars, &self.at("work"));
        pty.wait("❯ ", |screen| screen.contains("❯ "));
        pty.send(&format!("{prompt}\r"));
        let sent = || -> Vec<Value> {
            requests.lock().unwrap().iter().filter(|r| r["messages"].to_string().contains(prompt)).cloned().collect()
        };
        pty.wait("模型請求與回覆", |screen| !sent().is_empty() && screen.contains("DONE"));
        pty.send("/exit\r");
        (sent(), pty.finish())
    }
}

struct Pty {
    master: i32,
    pid: i32,
    out: Vec<u8>,
}

impl Pty {
    fn spawn(args: &[&str], vars: &[(&str, String)], cwd: &std::path::Path) -> Self {
        let c = |s: &str| CString::new(s).unwrap();
        let argv_c: Vec<CString> = [BIN, "--interactive", "--prompt-suggestions", "false"].iter().chain(args).map(|a| c(a)).collect();
        let env_c: Vec<CString> = vars.iter().map(|(k, v)| c(&format!("{k}={v}"))).chain([c("TERM=xterm")]).collect();
        let cwd = c(&cwd.display().to_string());
        let ptrs = |list: &[CString]| list.iter().map(|s| s.as_ptr()).chain([std::ptr::null()]).collect::<Vec<_>>();
        let (argv, envp) = (ptrs(&argv_c), ptrs(&env_c));
        unsafe {
            let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
            assert!(master >= 0 && libc::grantpt(master) == 0 && libc::unlockpt(master) == 0);
            let mut name = [0 as libc::c_char; 128];
            assert_eq!(libc::ptsname_r(master, name.as_mut_ptr(), name.len()), 0);
            let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
            assert!(slave >= 0);
            let size = libc::winsize { ws_row: 40, ws_col: 200, ws_xpixel: 0, ws_ypixel: 0 };
            libc::ioctl(slave, libc::TIOCSWINSZ, &size);
            let pid = libc::fork();
            assert!(pid >= 0);
            if pid == 0 {
                libc::setsid();
                for fd in 0..3 {
                    libc::dup2(slave, fd);
                }
                libc::ioctl(0, libc::TIOCSCTTY, 0);
                libc::chdir(cwd.as_ptr());
                libc::execve(argv[0], argv.as_ptr(), envp.as_ptr());
                libc::_exit(127);
            }
            libc::close(slave);
            libc::fcntl(master, libc::F_SETFL, libc::fcntl(master, libc::F_GETFL) | libc::O_NONBLOCK);
            Self { master, pid, out: Vec::new() }
        }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    fn send(&self, text: &str) {
        unsafe { libc::write(self.master, text.as_ptr().cast(), text.len()) };
    }

    /// 讀目前可讀的輸出；子行程已結束時回 `false`。
    fn read(&mut self) -> bool {
        let mut buf = [0u8; 4096];
        loop {
            let n = unsafe { libc::read(self.master, buf.as_mut_ptr().cast(), buf.len()) };
            if n > 0 {
                self.out.extend_from_slice(&buf[..n as usize]);
                continue;
            }
            return n < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::WouldBlock;
        }
    }

    fn wait(&mut self, what: &str, done: impl Fn(&str) -> bool) {
        let start = Instant::now();
        loop {
            let alive = self.read();
            if done(&self.screen()) {
                return;
            }
            assert!(alive && start.elapsed() < Duration::from_secs(60), "等不到 {what}：{}", self.screen());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 等子行程自行結束（結束碼 0），回傳全部輸出。
    fn finish(mut self) -> String {
        let start = Instant::now();
        while self.read() && start.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let (mut status, mut done) = (0, 0);
        while done == 0 && start.elapsed() < Duration::from_secs(35) {
            done = unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) };
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(done == self.pid && libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0, "結束狀態 {status}：{}", self.screen());
        self.pid = 0;
        self.screen()
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        unsafe {
            if self.pid > 0 {
                libc::kill(self.pid, libc::SIGKILL);
                libc::waitpid(self.pid, std::ptr::null_mut(), 0);
            }
            libc::close(self.master);
        }
    }
}
