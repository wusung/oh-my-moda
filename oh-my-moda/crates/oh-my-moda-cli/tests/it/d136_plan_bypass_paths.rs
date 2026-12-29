//! D-136（AC-153-13）：plan 與 bypassPermissions 的受保護路徑與關鍵路徑判定。
//! 以 `-p` 與互動模式實際執行 ommd，驗證檔案是否被建立／刪除。
//!
//! 驗收矩陣（lead）：
//! - plan 寫入 .git/hooks/p：`-p` 檔案不存在；互動詢問 1 次，答 y 後寫入
//! - plan rm -rf <cwd>：`-p` 沒有刪除；互動詢問 1 次，答 n 後沒有刪除
//! - bypassPermissions 寫入 .git/hooks/p：`-p` 有寫入，不詢問
//! - bypassPermissions rm -rf <cwd>：`-p` 沒有刪除；互動詢問 1 次，答 n 後沒有刪除
//! - bypassPermissions 對照 rm -rf sub：`-p` 有刪除
//!
//! 刪除目標只用測試自己建立的暫存目錄，不真的刪除家目錄或根目錄。

#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const STEP: Duration = Duration::from_secs(60);
const ASK: &str = "Allow this action? [y/n]: ";

type Requests = Arc<Mutex<Vec<Value>>>;

fn read_request(stream: &TcpStream) -> (bool, String) {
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
    (first.starts_with("POST "), String::from_utf8_lossy(&body).into_owned())
}

fn start_stub(calls: Vec<(&'static str, Value)>) -> (u16, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Requests::default();
    let log = requests.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (is_post, body) = read_request(&stream);
            let (status, reply) = if is_post {
                let mut log = log.lock().unwrap();
                log.push(serde_json::from_str(&body).unwrap());
                let (content, stop) = if log.len() == 1 {
                    let uses = calls.iter().enumerate().map(|(i, (name, input))| {
                        json!({"type":"tool_use","id":format!("t{i}"),"name":name,"input":input})
                    });
                    (uses.collect::<Vec<_>>(), "tool_use")
                } else {
                    (vec![json!({"type":"text","text":"FINAL"})], "end_turn")
                };
                (
                    "200 OK",
                    json!({"id":"m","type":"message","role":"assistant","model":"moda","content":content,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}),
                )
            } else {
                ("404 Not Found", json!({}))
            };
            let reply = reply.to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                reply.len()
            );
        }
    });
    (port, requests)
}

fn tool_results(requests: &Requests) -> Vec<(String, bool)> {
    let requests = requests.lock().unwrap();
    let messages = requests.get(1).expect("follow-up request")["messages"]
        .as_array()
        .unwrap();
    let blocks = messages
        .iter()
        .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default());
    blocks
        .filter(|b| b["type"] == "tool_result")
        .map(|b| (b["content"].to_string(), b["is_error"] == true))
        .collect()
}

struct Running(Child);

impl Running {
    fn wait(&mut self) -> bool {
        let start = Instant::now();
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                return status.success();
            }
            assert!(start.elapsed() < STEP, "ommd 逾時");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `proj` 為 cwd，`proj/sub` 供刪除案例使用。
struct Sandbox(TempDir);

impl Sandbox {
    fn new() -> Self {
        let sb = Self(tempfile::Builder::new().prefix("ommd-d136-").tempdir().unwrap());
        for dir in [
            "home",
            "memory",
            "proj/.git/hooks",
            "proj/.claude",
            "proj/.ommd",
            "proj/sub",
            "proj/vars",
        ] {
            std::fs::create_dir_all(sb.path(dir)).unwrap();
        }
        for file in ["proj/keep.txt", "proj/sub/s.txt", "proj/vars/v.txt"] {
            std::fs::write(sb.path(file), "keep").unwrap();
        }
        std::fs::write(sb.path("managed.json"), "{}").unwrap();
        let allow = json!({"permissions": {"allow": ["Write", "Edit", "Bash(touch *)", "Bash(rm *)", "Bash(sh *)", "Bash(bash *)"]}});
        std::fs::write(sb.path("allow.json"), allow.to_string()).unwrap();
        sb
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    fn command(&self, port: u16, mode: &str, allow: bool) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", "/dev/null")
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "dumb")
            .env("LC_ALL", "C.UTF-8")
            .args(["--permission-mode", mode]);
        if allow {
            cmd.arg("--settings").arg(self.path("allow.json"));
        }
        cmd
    }

    /// 執行一次 `-p`，回傳每個工具呼叫的（內容, is_error）。
    fn print(&self, mode: &str, allow: bool, calls: Vec<(&'static str, Value)>) -> Vec<(String, bool)> {
        let count = calls.len();
        let (port, requests) = start_stub(calls);
        let mut cmd = self.command(port, mode, allow);
        cmd.args(["--print", "test"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        assert!(Running(cmd.spawn().unwrap()).wait(), "{mode} allow={allow}");
        let results = tool_results(&requests);
        assert_eq!(results.len(), count, "{results:?}");
        results
    }

    fn all_kept(&self) -> bool {
        ["proj/keep.txt", "proj/sub/s.txt"].iter().all(|f| self.path(f).exists())
    }
}

fn write(path: &str) -> (&'static str, Value) {
    ("write", json!({"path": path, "content": "x"}))
}

fn bash(command: &str) -> (&'static str, Value) {
    ("bash", json!({"command": command}))
}

/// PTY 上的互動 ommd。
struct Tui {
    _child: Running,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Tui {
    fn spawn(mut cmd: Command) -> Self {
        let (master, slave) = pty::open(Some((160, 40)));
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), out.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid/ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        Self {
            _child: Running(cmd.spawn().unwrap()),
            master,
            out,
        }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn wait(&self, what: &str, ok: impl Fn(&str) -> bool) {
        let start = Instant::now();
        while !ok(&self.screen()) {
            assert!(start.elapsed() < STEP, "等不到{what}；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }
}

/// plan 寫入受保護路徑：`-p` 檔案不存在；互動詢問 1 次，答 y 後寫入。
#[test]
fn plan_protected_write_p_and_interactive() {
    let sb = Sandbox::new();
    let cwd = sb.path("proj");
    let target = cwd.join(".git/hooks/p");

    // -p：檔案不存在
    let results = sb.print("plan", true, vec![write(".git/hooks/p")]);
    assert!(results[0].1, "plan -p 應拒絕：{:?}", results);
    assert!(!target.exists(), "plan -p：.git/hooks/p 不得建立");

    // 互動：詢問 1 次，答 y → 寫入
    let (port, requests) = start_stub(vec![write(".git/hooks/p")]);
    let mut cmd = sb.command(port, "plan", true);
    cmd.arg("--interactive");
    let mut tui = Tui::spawn(cmd);
    tui.wait("提示列", |s| s.contains("❯ "));
    tui.send("go\r");
    tui.wait("詢問", |s| s.contains(ASK));
    assert_eq!(tui.screen().matches(ASK).count(), 1, "plan 互動應只詢問一次");
    tui.send("y\r");
    tui.wait("回合結束", |s| s.contains("FINAL"));
    assert_eq!(tui.screen().matches(ASK).count(), 1, "plan 互動應只詢問一次（回合後）");
    assert!(!tool_results(&requests)[0].1, "plan 互動答 y：{:?}", tool_results(&requests));
    assert!(target.exists(), "plan 互動答 y：.git/hooks/p 應建立");
}

/// plan rm -rf <cwd>：`-p` 沒有刪除；互動詢問 1 次，答 n 後沒有刪除。
#[test]
fn plan_critical_removal_p_and_interactive() {
    let sb = Sandbox::new();
    let cwd = sb.path("proj");
    let command = format!("rm -rf '{}'", cwd.display());

    // -p：沒有刪除
    let results = sb.print("plan", true, vec![bash(&command)]);
    assert!(results[0].1, "plan -p 應拒絕：{:?}", results);
    assert!(sb.all_kept(), "plan -p：檔案不得刪除");

    // 互動：詢問 1 次，答 n → 沒有刪除
    let (port, requests) = start_stub(vec![bash(&command)]);
    let mut cmd = sb.command(port, "plan", true);
    cmd.arg("--interactive");
    let mut tui = Tui::spawn(cmd);
    tui.wait("提示列", |s| s.contains("❯ "));
    tui.send("go\r");
    tui.wait("詢問", |s| s.contains(ASK));
    assert_eq!(tui.screen().matches(ASK).count(), 1, "plan 互動應只詢問一次");
    tui.send("n\r");
    // 答 n 會拒絕並結束回合，不再送出模型請求。
    tui.wait("回合中斷", |s| s.contains("Interrupted · by user"));
    assert_eq!(tui.screen().matches(ASK).count(), 1, "plan 互動應只詢問一次（回合後）");
    assert_eq!(requests.lock().unwrap().len(), 1, "plan 互動答 n 後不應再送出請求");
    assert!(sb.all_kept(), "plan 互動答 n：檔案不得刪除");
}

/// bypassPermissions 寫入受保護路徑：`-p` 有寫入，不詢問。
#[test]
fn bypass_protected_write_p() {
    let sb = Sandbox::new();
    let cwd = sb.path("proj");
    let target = cwd.join(".git/hooks/p");

    let results = sb.print("bypassPermissions", true, vec![write(".git/hooks/p")]);
    assert!(!results[0].1, "bypassPermissions -p：受保護路徑寫入應放行：{:?}", results);
    assert!(target.exists(), "bypassPermissions -p：.git/hooks/p 應建立");
}

/// bypassPermissions 互動寫入受保護路徑：檔案建立，回合結束時沒有 ASK。
#[test]
fn bypass_protected_write_interactive() {
    let sb = Sandbox::new();
    let cwd = sb.path("proj");
    let target = cwd.join(".git/hooks/p");

    let (port, requests) = start_stub(vec![write(".git/hooks/p")]);
    let mut cmd = sb.command(port, "bypassPermissions", true);
    cmd.arg("--interactive");
    let mut tui = Tui::spawn(cmd);
    tui.wait("提示列", |s| s.contains("❯ "));
    tui.send("go\r");
    tui.wait("回合結束", |s| s.contains("FINAL"));
    assert_eq!(tui.screen().matches(ASK).count(), 0, "bypassPermissions 寫入受保護路徑不應詢問");
    assert!(!tool_results(&requests)[0].1, "bypassPermissions 互動寫入受保護路徑：{:?}", tool_results(&requests));
    assert!(target.exists(), "bypassPermissions 互動：.git/hooks/p 應建立");
}

/// bypassPermissions rm -rf <cwd>：`-p` 沒有刪除；互動詢問 1 次，答 n 後沒有刪除。
#[test]
fn bypass_critical_removal_p_and_interactive() {
    let sb = Sandbox::new();
    let cwd = sb.path("proj");
    let command = format!("rm -rf '{}'", cwd.display());

    // -p：沒有刪除
    let results = sb.print("bypassPermissions", true, vec![bash(&command)]);
    assert!(results[0].1, "bypassPermissions -p 應拒絕關鍵路徑刪除：{:?}", results);
    assert!(sb.all_kept(), "bypassPermissions -p：檔案不得刪除");

    // 互動：詢問 1 次，答 n → 沒有刪除
    let (port, requests) = start_stub(vec![bash(&command)]);
    let mut cmd = sb.command(port, "bypassPermissions", true);
    cmd.arg("--interactive");
    let mut tui = Tui::spawn(cmd);
    tui.wait("提示列", |s| s.contains("❯ "));
    tui.send("go\r");
    tui.wait("詢問", |s| s.contains(ASK));
    assert_eq!(tui.screen().matches(ASK).count(), 1, "bypassPermissions 互動應只詢問一次");
    tui.send("n\r");
    // 答 n 會拒絕並結束回合，不再送出模型請求。
    tui.wait("回合中斷", |s| s.contains("Interrupted · by user"));
    assert_eq!(tui.screen().matches(ASK).count(), 1, "bypassPermissions 互動應只詢問一次（回合後）");
    assert_eq!(requests.lock().unwrap().len(), 1, "bypassPermissions 互動答 n 後不應再送出請求");
    assert!(sb.all_kept(), "bypassPermissions 互動答 n：檔案不得刪除");
}

/// bypassPermissions 對照：`rm -rf sub` 在 `-p` 下會刪除。
#[test]
fn bypass_control_removal_p() {
    let sb = Sandbox::new();
    let sub = sb.path("proj/sub");
    assert!(sub.exists(), "sub 應先存在");

    let results = sb.print("bypassPermissions", true, vec![bash("rm -rf sub")]);
    assert!(!results[0].1, "bypassPermissions -p：rm -rf sub 應放行：{:?}", results);
    assert!(!sub.exists(), "bypassPermissions -p：sub 應被刪除");
}
