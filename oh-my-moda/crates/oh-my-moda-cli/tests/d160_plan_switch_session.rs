//! D-160：以實際執行檔驗證會話中切換權限模式（互動模式走 PTY，另測 `-p`）。
//!
//! 本機 stub 依序回覆指定的工具呼叫；以 bash 命令要建立的檔案是否存在判定有沒有執行。
//! HOME、cwd 皆隔離，不使用真實憑證。
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(20);
const PROMPT: &str = "> ";
const ASK: &str = "Allow this action? [y/n]: ";
const SELECT: &str = "Select option: ";
const DONE: &str = "D160-DONE";
const BYPASS: &str = "bypassPermissions";

type Bodies = Arc<Mutex<Vec<String>>>;

struct Sandbox {
    root: TempDir,
    port: u16,
    /// 模型收到的請求內容，依序。
    bodies: Bodies,
}

impl Sandbox {
    /// 模型依序呼叫 `tools`（`bash` 會建立標記檔），最後回 `DONE`。
    fn new(tools: &[&'static str]) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d160-").tempdir().unwrap();
        for dir in ["home", "proj"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let marker = root.path().join("proj/executed.txt");
        let calls = tools
            .iter()
            .map(|t| match *t {
                "bash" => ("bash", json!({"command": format!("touch {}", marker.display())})),
                other => (other, json!({"plan": "1. x"})),
            })
            .collect();
        let bodies = Bodies::default();
        let port = start_stub(calls, bodies.clone());
        Self { root, port, bodies }
    }

    fn marker(&self) -> PathBuf {
        self.root.path().join("proj/executed.txt")
    }

    fn executed(&self) -> bool {
        self.marker().exists()
    }

    fn last_body(&self) -> String {
        self.bodies.lock().unwrap().last().cloned().unwrap_or_default()
    }

    fn command(&self, mode: Option<&str>) -> Command {
        let root = self.root.path();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(root.join("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", root.join("home"))
            .env("OMD_SESSIONS_DIR", root.join("sessions"))
            .env("OMMD_MEMORY_DIR", root.join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_MODEL", "stub")
            .env("ANTHROPIC_AUTH_TOKEN", "test-fake-token")
            .env("TERM", "xterm-256color")
            .env("NO_COLOR", "1");
        if let Some(mode) = mode {
            cmd.args(["--permission-mode", mode]);
        }
        cmd
    }
}

fn start_stub(calls: Vec<(&'static str, Value)>, bodies: Bodies) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &calls, &bodies);
        }
    });
    port
}

fn serve(stream: TcpStream, calls: &[(&'static str, Value)], bodies: &Bodies) {
    let _ = stream.set_read_timeout(Some(STEP));
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let mut len = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).unwrap_or(0) == 0 || header.trim().is_empty() {
            break;
        }
        if let Some(v) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    // GET /v1/models 等非 POST 請求不記錄、不影響腳本回覆。
    let (status, reply) = if request_line.starts_with("POST ") {
        ("200 OK", reply_for(&String::from_utf8_lossy(&body), calls, bodies))
    } else {
        ("404 Not Found", "{}".to_string())
    };
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn reply_for(body: &str, calls: &[(&'static str, Value)], bodies: &Bodies) -> String {
    let mut bodies = bodies.lock().unwrap();
    let turn = bodies.len();
    bodies.push(body.to_string());
    let (block, stop) = match calls.get(turn) {
        Some((name, input)) => (
            json!({"type": "tool_use", "id": format!("toolu_{turn}"), "name": name, "input": input}),
            "tool_use",
        ),
        None => (json!({"type": "text", "text": DONE}), "end_turn"),
    };
    json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [block], "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

/// 測試結束（含失敗）時一定收掉子程序。
struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Pty {
    master: File,
    /// 尚未比對過的輸出。
    pending: String,
    _child: Kill,
}

impl Pty {
    fn spawn(mut cmd: Command) -> Self {
        let (master, slave) = open_pty();
        cmd.arg("--interactive")
            .stdin(Stdio::from(slave.try_clone().unwrap()))
            .stdout(Stdio::from(slave.try_clone().unwrap()))
            .stderr(Stdio::from(slave));
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = Kill(cmd.spawn().expect("spawn ommd"));
        let mut pty = Self { master, pending: String::new(), _child: child };
        pty.wait_for(&[PROMPT]);
        pty
    }

    fn send(&mut self, line: &str) {
        self.master.write_all(format!("{line}\r").as_bytes()).unwrap();
    }

    /// 送出斜線指令，等到預期輸出與下一個提示符。
    fn slash(&mut self, command: &str, expected: &str) {
        self.send(command);
        self.wait_for(&[expected]);
        self.wait_for(&[PROMPT]);
    }

    /// 等到任一 `needles` 出現，丟棄它以前的輸出並回傳它；逾時即失敗。
    fn wait_for<'a>(&mut self, needles: &[&'a str]) -> &'a str {
        let start = Instant::now();
        loop {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = self.master.read(&mut buf) {
                self.pending.push_str(&String::from_utf8_lossy(&buf[..n]));
            }
            let first = needles.iter().filter_map(|n| self.pending.find(n).map(|at| (at, *n))).min();
            if let Some((at, hit)) = first {
                self.pending.drain(..at + hit.len());
                return hit;
            }
            assert!(start.elapsed() < STEP, "等不到 {needles:?}；輸出：{:?}", self.pending);
            let mut pfd = libc::pollfd { fd: self.master.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            unsafe { libc::poll(&mut pfd, 1, 50) };
        }
    }

    /// 送一則訊息直到模型結束。核准選項答 `option`，逐次審批一律答 n；回傳依序出現的詢問。
    fn talk(&mut self, option: &str) -> Vec<&'static str> {
        self.send("go");
        let mut asked = Vec::new();
        loop {
            match self.wait_for(&[SELECT, ASK, DONE]) {
                SELECT => {
                    asked.push(SELECT);
                    self.send(option);
                }
                ASK => {
                    asked.push(ASK);
                    self.send("n");
                }
                _ => break,
            }
        }
        self.wait_for(&[PROMPT]);
        asked
    }
}

/// 開一組 PTY，回傳 (master, slave)。從端名稱用可重入的 `ptsname_r`（測試並行）。
fn open_pty() -> (File, File) {
    unsafe {
        let fd = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(fd >= 0, "posix_openpt failed");
        let master = File::from_raw_fd(fd);
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0, "ptsname_r failed");
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0, "open pty slave failed");
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (master, File::from_raw_fd(slave))
    }
}

#[test]
fn d160_2_plan_blocks_bash_in_a_session_started_with_bypass() {
    for command in ["/plan", "/permission-mode plan"] {
        let sb = Sandbox::new(&["bash"]);
        let mut pty = Pty::spawn(sb.command(Some(BYPASS)));
        pty.slash(command, "lan");
        pty.talk("");
        assert!(!sb.executed(), "{command} 之後 bash 不得執行");
    }
}

#[test]
fn d160_3_leaving_plan_asks_before_bash() {
    let sb = Sandbox::new(&["bash"]);
    let mut pty = Pty::spawn(sb.command(Some(BYPASS)));
    pty.slash("/plan", "Enabled plan mode");
    pty.slash("/plan", "Exited plan mode");
    assert_eq!(pty.talk(""), [ASK], "離開 plan 後須逐次審批");
    assert!(!sb.executed(), "答 n 不得執行");
}

#[test]
fn d160_6_bypass_session_runs_bash_without_asking() {
    let sb = Sandbox::new(&["bash"]);
    let mut pty = Pty::spawn(sb.command(Some(BYPASS)));
    assert!(pty.talk("").is_empty());
    assert!(sb.executed());
}

#[test]
fn d160_7_bypass_option_is_invalid_when_not_offered() {
    for option in ["3", "accept-bypass"] {
        let sb = Sandbox::new(&["ExitPlanMode", "bash"]);
        let mut pty = Pty::spawn(sb.command(None));
        pty.slash("/plan", "Enabled plan mode");
        let asked = pty.talk(option);
        assert_eq!(asked.first(), Some(&SELECT), "須出現核准選項");
        assert!(!sb.executed(), "選項 {option} 無效，bash 不得執行");
        pty.slash("/permission-mode", "Current permission mode: Plan");
    }
}

#[test]
fn d160_7_bypass_option_works_when_started_with_bypass() {
    for option in ["3", "accept-bypass"] {
        let sb = Sandbox::new(&["ExitPlanMode", "bash"]);
        let mut pty = Pty::spawn(sb.command(Some(BYPASS)));
        pty.slash("/plan", "Enabled plan mode");
        assert_eq!(pty.talk(option), [SELECT]);
        assert!(sb.executed(), "選項 {option} 核准後 bash 直接執行");
    }
}

#[test]
fn d160_7_accept_manual_asks_before_bash() {
    let sb = Sandbox::new(&["ExitPlanMode", "bash"]);
    let mut pty = Pty::spawn(sb.command(None));
    pty.slash("/plan", "Enabled plan mode");
    assert_eq!(pty.talk("2"), [SELECT, ASK]);
    assert!(!sb.executed(), "答 n 不得執行");
    pty.slash("/permission-mode", "Current permission mode: Manual");
}

#[test]
fn d160_9_print_mode_stays_in_plan_without_waiting_for_input() {
    let sb = Sandbox::new(&["ExitPlanMode", "bash"]);
    // stdin 接著不關閉的 pipe：若等待輸入就會逾時。
    let mut child = Kill(
        sb.command(Some("plan"))
            .args(["-p", "go"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn ommd"),
    );
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break status;
        }
        assert!(start.elapsed() < STEP, "-p 不得等待輸入");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success());
    assert_eq!(sb.bodies.lock().unwrap().len(), 3, "ExitPlanMode、bash、最後回覆");
    assert!(sb.last_body().contains("keep_planning"), "ExitPlanMode 須執行：{}", sb.last_body());
    assert!(!sb.executed(), "bash 不得執行");
}
