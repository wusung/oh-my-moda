//! SA-047：真正的 `--remote-control` 伺服器與 `--remote-control-client` 對接，模型為本機 stub。
#![cfg(unix)]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) const KEY: &str = "sa047-fake-key";
pub(crate) const WAIT: Duration = Duration::from_secs(30);
/// 提示含這些字串時，stub 改變回覆。
pub(crate) const FAIL: &str = "SA047-FAIL";
pub(crate) const SLOW: &str = "SA047-SLOW";
const CALL_BASH: &str = "SA047-CALL-BASH";

pub(crate) type Requests = Arc<Mutex<Vec<Value>>>;

/// 本機模型端點（OpenAI 相容協定）；記錄每個 POST 的本文。
fn start_stub(bash_command: String) -> (String, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let log = Requests::default();
    let requests = Arc::clone(&log);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (log, bash_command) = (Arc::clone(&log), bash_command.clone());
            std::thread::spawn(move || serve_model(stream, &log, &bash_command));
        }
    });
    (url, requests)
}

fn serve_model(mut stream: TcpStream, log: &Requests, bash_command: &str) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut first, mut len) = (String::new(), 0);
    reader.read_line(&mut first).unwrap_or(0);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; len];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    let (status, reply) = if first.starts_with("POST ") {
        let request: Value = serde_json::from_slice(&body).unwrap();
        log.lock().unwrap().push(request.clone());
        model_reply(&request, bash_command)
    } else {
        ("404 Not Found", json!({}))
    };
    let reply = reply.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nx-should-retry: false\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn model_reply(request: &Value, bash_command: &str) -> (&'static str, Value) {
    let messages = request["messages"].to_string();
    // 失敗的訊息會留在對話中（SA-395），之後的 `second-input` 要能成功。
    if messages.contains(FAIL) && !messages.contains("second-input") {
        return ("400 Bad Request", json!({"error": {"type": "invalid_request_error", "message": "stub-failure"}}));
    }
    if messages.contains(SLOW) {
        std::thread::sleep(Duration::from_secs(2));
    }
    let (message, finish) = if messages.contains(CALL_BASH) && !messages.contains("call_1") {
        let function = json!({"name": "Bash", "arguments": json!({"command": bash_command}).to_string()});
        (json!({"role": "assistant", "content": null, "tool_calls": [{"id": "call_1", "type": "function", "function": function}]}), "tool_calls")
    } else {
        let input = if messages.contains("second-input") { "second" } else { "first" };
        (json!({"role": "assistant", "content": format!("{input} line 1\n\n{input} line 3")}), "stop")
    };
    ("200 OK", json!({"choices": [{"message": message, "finish_reason": finish}]}))
}

struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(crate) struct Fixture {
    pub(crate) dir: tempfile::TempDir,
    pub(crate) addr: String,
    /// 模型 stub 的位址。
    pub(crate) url: String,
    pub(crate) requests: Requests,
    server: Kill,
}

pub(crate) fn ommd(dir: &tempfile::TempDir) -> Command {
    for d in ["home", "proj", "tmp"] {
        std::fs::create_dir_all(dir.path().join(d)).unwrap();
    }
    let managed = dir.path().join("managed.json");
    std::fs::write(&managed, "{}").unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.env_clear()
        .current_dir(dir.path().join("proj"))
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", dir.path().join("home"))
        .env("OMMD_TMPDIR", dir.path().join("tmp"))
        .env("TMPDIR", dir.path().join("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", managed)
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda")
        .env("CLAUDE_CODE_MAX_RETRIES", "1")
        .env("LC_ALL", "C.UTF-8");
    cmd
}

/// 本測試專屬的迴路位址 `127.a.b.c`（整個 127/8 都是迴路）。其他測試只用 `127.0.0.1`，不會搶到同一個埠。
pub(crate) fn unique_loopback() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = std::process::id().wrapping_mul(2_654_435_761).wrapping_add(NEXT.fetch_add(1, Ordering::SeqCst));
    format!("127.{}.{}.{}", 1 + (n >> 16) % 254, (n >> 8) % 256, 1 + n % 254)
}

fn spawn_server(dir: &tempfile::TempDir, url: &str, addr: &str) -> Kill {
    let mut cmd = ommd(dir);
    cmd.arg("--remote-control")
        .env("OMMD_BASE_URL", url)
        .env("OMMD_AUTH_TOKEN", "sa047-fake-token")
        .env("OMMD_REMOTE_KEYS", KEY)
        .env("OMMD_REMOTE_BIND", addr)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(dir.path().join("server.err")).unwrap());
    Kill(cmd.spawn().unwrap())
}

impl Fixture {
    pub(crate) fn start() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-sa047-").tempdir().unwrap();
        let (url, requests) = start_stub(format!("touch {}", dir.path().join("proj/EXECUTED").display()));
        let addr = {
            let listener = TcpListener::bind(format!("{}:0", unique_loopback())).unwrap();
            listener.local_addr().unwrap().to_string()
        };
        let server = spawn_server(&dir, &url, &addr);
        let mut fixture = Self { dir, addr, url, requests, server };
        fixture.wait_ready();
        fixture
    }

    pub(crate) fn stop(&mut self) {
        self.server.0.kill().unwrap();
        self.server.0.wait().unwrap();
    }

    /// 結束伺服器，再於同一位址啟動新的。
    pub(crate) fn restart(&mut self) {
        self.stop();
        self.server = spawn_server(&self.dir, &self.url, &self.addr);
        self.wait_ready();
    }

    fn wait_ready(&mut self) {
        let limit = Instant::now() + WAIT;
        loop {
            // 伺服器行程已結束就立刻失敗，不把別的行程當成啟動成功。
            if let Some(status) = self.server.0.try_wait().unwrap() {
                panic!("伺服器已結束（{status}）：{}", self.server_stderr());
            }
            if TcpStream::connect(&self.addr).is_ok() {
                break;
            }
            assert!(Instant::now() < limit, "伺服器沒有啟動：{}", self.server_stderr());
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn server_stderr(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("server.err")).unwrap_or_default()
    }

    fn client(&self, addr: &str, args: &[&str]) -> Command {
        let mut cmd = ommd(&self.dir);
        cmd.args(["--remote-control-client", addr]).args(args).env("OMMD_REMOTE_KEY", KEY);
        cmd
    }

    /// `--remote-control-client <ADDR> -p <prompt>`。
    fn print(&self, prompt: &str) -> Output {
        let out = assert_cmd::Command::from_std(self.client(&self.addr, &["-p", prompt])).timeout(WAIT).output().unwrap();
        eprintln!("client: {out:?}\nserver: {}", self.server_stderr());
        out
    }

    pub(crate) fn interactive(&self) -> Interactive {
        self.interactive_via(&self.addr)
    }

    /// 經由 `addr`（例如測試用的中繼）連到伺服器。
    pub(crate) fn interactive_via(&self, addr: &str) -> Interactive {
        let mut cmd = self.client(addr, &[]);
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().unwrap();
        let (tx, lines) = channel();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        std::thread::spawn(move || stdout.lines().map_while(Result::ok).try_for_each(|l| tx.send(l)));
        let stdin = child.stdin.take().unwrap();
        let mut client = Interactive { stdin, lines, child: Kill(child) };
        assert_eq!(client.next_line(), CONNECTED);
        client
    }

    fn executed(&self) -> bool {
        self.dir.path().join("proj/EXECUTED").exists()
    }

    fn prompts_received(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

pub(crate) struct Interactive {
    stdin: ChildStdin,
    lines: Receiver<String>,
    child: Kill,
}

impl Interactive {
    pub(crate) fn send(&mut self, input: &str) {
        self.stdin.write_all(format!("{input}\n").as_bytes()).unwrap();
    }

    pub(crate) fn next_line(&mut self) -> String {
        self.lines.recv_timeout(WAIT).expect("用戶端沒有印出回覆")
    }

    /// 之後 stderr 的每一行；只能呼叫一次。
    pub(crate) fn notices(&mut self) -> Receiver<String> {
        let (tx, notices) = channel();
        let stderr = BufReader::new(self.child.0.stderr.take().unwrap());
        std::thread::spawn(move || stderr.lines().map_while(Result::ok).try_for_each(|l| tx.send(l)));
        notices
    }

    /// 等用戶端自行結束；標準輸入保持開啟。
    pub(crate) fn wait_exit(&mut self) -> std::process::ExitStatus {
        let limit = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.child.0.try_wait().unwrap() {
                return status;
            }
            assert!(Instant::now() < limit, "用戶端沒有結束");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

const CONNECTED: &str = "Connected to remote control session: default";

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// AC-047-03：一般訊息的多行回覆完整送達。
#[test]
fn message_reply_reaches_the_client() {
    let f = Fixture::start();
    let out = f.print("hi");
    assert_eq!(text(&out.stdout), format!("{CONNECTED}\nfirst line 1\n\nfirst line 3\n"));
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn slash_command_reply_reaches_the_client() {
    let f = Fixture::start();
    let out = f.print("/help");
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Available slash commands:\n") && stdout.contains("  /usage - "), "{stdout}");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(f.prompts_received(), 0);
}

/// 錯誤訊息送達，`-p` 不以 0 結束；同一伺服器仍可繼續使用。
#[test]
fn model_error_reaches_the_client() {
    let f = Fixture::start();
    let out = f.print(FAIL);
    assert!(text(&out.stdout).contains("Error: "), "{}", text(&out.stdout));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(f.print("hi").status.code(), Some(0));
}

/// 每則回覆在送出下一個輸入之前就完整顯示；錯誤之後同一連線可以繼續。
#[test]
fn consecutive_inputs_each_get_their_whole_reply() {
    let f = Fixture::start();
    let mut client = f.interactive();
    client.send("hi");
    assert_eq!([client.next_line(), client.next_line(), client.next_line()], ["first line 1", "", "first line 3"]);
    client.send(FAIL);
    assert!(client.next_line().starts_with("Error: "));
    client.send("/help");
    while !client.next_line().starts_with("  /usage - ") {}
    client.send("second-input");
    assert_eq!([client.next_line(), client.next_line(), client.next_line()], ["second line 1", "", "second line 3"]);
    drop(client.stdin);
    assert!(client.child.0.wait().unwrap().success());
}

/// 用戶端在回覆途中離開，不影響伺服器服務其他連線。
#[test]
fn client_disconnect_mid_reply_leaves_the_server_usable() {
    let f = Fixture::start();
    let mut client = f.interactive();
    client.send(SLOW);
    let limit = Instant::now() + WAIT;
    while f.prompts_received() == 0 {
        assert!(Instant::now() < limit, "模型沒有收到請求：{}", f.server_stderr());
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(client);
    assert_eq!(f.print("hi").status.code(), Some(0));
}

/// 伺服器在回覆途中結束：互動模式提示後正常結束。
#[test]
fn server_exit_mid_reply_is_reported() {
    let mut f = Fixture::start();
    let mut client = f.interactive();
    client.send(SLOW);
    let limit = Instant::now() + WAIT;
    while f.prompts_received() == 0 {
        assert!(Instant::now() < limit, "模型沒有收到請求：{}", f.server_stderr());
        std::thread::sleep(Duration::from_millis(20));
    }
    f.server.0.kill().unwrap();
    f.server.0.wait().unwrap();
    let mut stderr = String::new();
    client.child.0.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    assert!(stderr.contains("Remote control server disconnected"), "{stderr}");
    assert!(client.child.0.wait().unwrap().success());
}

/// `-p` 沒收到完整回覆就斷線時不得視為成功。
#[test]
fn print_mode_fails_when_the_reply_is_cut_short() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        stream.write_all(b"OK default\n").unwrap();
        reader.read_line(&mut line).unwrap();
        stream.write_all(b"partial\n").unwrap();
    });
    let dir = tempfile::tempdir().unwrap();
    let mut cmd = ommd(&dir);
    cmd.args(["--remote-control-client", &addr, "-p", "hi"]).env("OMMD_REMOTE_KEY", KEY);
    let out = assert_cmd::Command::from_std(cmd).timeout(WAIT).output().unwrap();
    assert_eq!(text(&out.stdout), format!("{CONNECTED}\npartial\n"));
    assert!(text(&out.stderr).contains("disconnected before the reply was complete"), "{}", text(&out.stderr));
    assert_eq!(out.status.code(), Some(1));
}

/// AC-047-05：請求不帶任何工具；模型仍要求執行 Bash 時也不會執行。
#[test]
fn remote_session_has_no_tools() {
    let f = Fixture::start();
    f.print(CALL_BASH);
    let requests = f.requests.lock().unwrap().clone();
    // 第二個請求帶著 Bash 呼叫的結果，證明模型的工具呼叫確實送達伺服器。
    assert!(requests.len() >= 2 && requests[1]["messages"].to_string().contains("call_1"), "{requests:?}");
    for request in &requests {
        assert_eq!(request["tools"].as_array().map_or(0, Vec::len), 0, "{}", request["tools"]);
    }
    assert!(!f.executed());
}

/// AC-047-05：斜線指令不得成為執行命令的途徑。
#[test]
fn slash_commands_cannot_execute_or_change_the_host() {
    let f = Fixture::start();
    let run = format!("/run touch {}", f.dir.path().join("proj/EXECUTED").display());
    for input in [run.as_str(), "/skill any", "/config", "/statusline touch EXECUTED"] {
        let out = f.print(input);
        assert!(text(&out.stdout).contains("is not available over remote control"), "{}", text(&out.stdout));
        assert_eq!(out.status.code(), Some(1));
    }
    assert!(!f.executed());
    assert_eq!(f.prompts_received(), 0);
}

/// D-281：遠端 `/context` 不得讀取主機上的會話紀錄；本機的 `/context` 不受影響。
#[test]
fn remote_context_does_not_read_local_sessions() {
    let f = Fixture::start();
    let sessions = f.dir.path().join("home/.moda/sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let id = "11111111-1111-4111-8111-111111111111";
    let record = json!({"id": id, "created_unix": 1, "last_used_unix": 1, "runs": 1, "name": null});
    std::fs::write(sessions.join(format!("{id}.json")), record.to_string()).unwrap();
    let entry = json!({"type": "user", "text": "LOCAL-SECRET"}).to_string();
    std::fs::write(sessions.join(format!("{id}.messages.jsonl")), entry + "\n").unwrap();
    let mut local = ommd(&f.dir);
    local.args(["context", "all"]);
    let local = assert_cmd::Command::from_std(local).timeout(WAIT).output().unwrap();
    assert!(text(&local.stdout).contains("• 對話歷史: "), "對照：本機讀得到這份會話：{local:?}");
    let sent = f.prompts_received();
    for input in ["/context", "/context all"] {
        let out = f.print(input);
        let stdout = text(&out.stdout);
        assert_eq!(stdout, format!("{CONNECTED}\nError: /context is not available over remote control; run it in a local ommd session.\n"));
        assert!(!text(&out.stderr).contains("LOCAL-SECRET"));
        assert_eq!(out.status.code(), Some(1));
    }
    assert_eq!(f.prompts_received(), sent, "遠端指令沒有送給模型");
}
