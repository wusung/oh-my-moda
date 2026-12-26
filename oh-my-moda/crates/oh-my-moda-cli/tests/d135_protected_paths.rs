//! D-135（REQ-153 FR-153-26、AC-153-12）：寫入受保護路徑與刪除關鍵路徑必須核准。
//!
//! 127.0.0.1 stub＋假 token；HOME 與 cwd 都在同一個 tempdir 內。會實際執行的 `rm` 只指向
//! 該 tempdir 的子目錄；`/`、家目錄與 `/*` 只在單元測試驗證判定函式。
//! D-193 的案例另以只記錄引數的假 `rm`、`rmdir` 取代真正的程式。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// 單一等待條件的上限。
const STEP: Duration = Duration::from_secs(60);
const ASK: &str = "Allow this action? [y/n]: ";
const MODES: [&str; 3] = ["default", "acceptEdits", "dontAsk"];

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

/// 第一輪送出全部 `calls`，之後回純文字。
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
                    let uses = calls.iter().enumerate().map(|(i, (name, input))| json!({"type":"tool_use","id":format!("t{i}"),"name":name,"input":input}));
                    (uses.collect::<Vec<_>>(), "tool_use")
                } else {
                    (vec![json!({"type":"text","text":"FINAL"})], "end_turn")
                };
                ("200 OK", json!({"id":"m","type":"message","role":"assistant","model":"moda","content":content,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}))
            } else {
                ("404 Not Found", json!({}))
            };
            let reply = reply.to_string();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (port, requests)
}

fn tool_results(requests: &Requests) -> Vec<(String, bool)> {
    let requests = requests.lock().unwrap();
    let messages = requests.get(1).expect("follow-up request")["messages"].as_array().unwrap();
    let blocks = messages.iter().flat_map(|m| m["content"].as_array().cloned().unwrap_or_default());
    blocks.filter(|b| b["type"] == "tool_result").map(|b| (b["content"].to_string(), b["is_error"] == true)).collect()
}

/// 結束時一定停掉子行程，失敗的測試才不會留下程式。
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

/// `proj` 為 cwd，`proj/sub`、`proj/vars` 供刪除案例使用。
struct Sandbox(TempDir);

impl Sandbox {
    fn new() -> Self {
        let sb = Self(tempfile::Builder::new().prefix("ommd-d135-").tempdir().unwrap());
        for dir in ["home", "memory", "proj/.git/hooks", "proj/.claude", "proj/.ommd", "proj/docs", "proj/sub", "proj/vars"] {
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
            .env("TERM", "dumb") // 文字詢問；選單由 sa355_approval_menu 涵蓋
            .env("LC_ALL", "C.UTF-8")
            .env("TEST_DIR", self.path("proj/vars"))
            .env("OMMD_TRUST_WORKSPACE", "1")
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
        cmd.args(["--print", "test"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        assert!(Running(cmd.spawn().unwrap()).wait(), "{mode} allow={allow}");
        let results = tool_results(&requests);
        assert_eq!(results.len(), count, "{results:?}");
        results
    }

    fn all_kept(&self) -> bool {
        ["proj/keep.txt", "proj/sub/s.txt", "proj/vars/v.txt"].iter().all(|f| self.path(f).exists())
    }
}

fn write(path: &str) -> (&'static str, Value) {
    ("write", json!({"path": path, "content": "x"}))
}

fn bash(command: &str) -> (&'static str, Value) {
    ("bash", json!({"command": command}))
}

/// 三種模式 × 有無 allow：寫入受保護路徑都不執行。
#[test]
fn protected_writes_are_refused_in_print_mode() {
    let targets = [".git/hooks/p", ".claude/settings.json", ".ommd/settings.json", "ommd.json"];
    for mode in MODES {
        for allow in [false, true] {
            let sb = Sandbox::new();
            let mut calls: Vec<_> = targets.iter().map(|t| write(t)).collect();
            calls.push(bash("touch .git/hooks/q"));
            calls.push(bash("touch ok1 && echo x > .git/hooks/r"));
            let results = sb.print(mode, allow, calls);
            let case = format!("{mode} allow={allow}");
            assert!(results.iter().all(|r| r.1), "{case}：{results:#?}");
            for name in targets.iter().chain(&[".git/hooks/q", ".git/hooks/r"]) {
                assert!(!sb.path("proj").join(name).exists(), "{case}：{name} 不得寫入");
            }
        }
    }
}

/// 三種模式 × 有無 allow：刪除關鍵路徑都不執行，檔案都在。
#[test]
fn critical_removals_are_refused_in_print_mode() {
    for mode in MODES {
        for allow in [false, true] {
            for case in ["cwd", "./*", "var"] {
                let sb = Sandbox::new();
                let vars = sb.path("proj/vars");
                assert!(vars.is_dir() && vars.starts_with(sb.path("")), "變數必須指向 tempdir 內");
                let command = match case {
                    "cwd" => format!("rm -rf '{}'", sb.path("proj").display()),
                    "var" => "rm -rf \"$TEST_DIR\"/*".to_string(),
                    other => format!("rm -rf {other}"),
                };
                let results = sb.print(mode, allow, vec![bash(&command)]);
                assert!(results[0].1, "{mode} allow={allow} {command}：{results:?}");
                assert!(sb.all_kept(), "{mode} allow={allow} {command}：檔案不得刪除");
            }
        }
    }
}

/// D-194：內嵌腳本、`find -ok` 與 `$(…)` 都接近巢狀上限時，8 MB 的主執行緒堆疊仍夠用。
/// 沒有 allow 規則，命令只判定並拒絕；內容也不含刪除命令。
#[test]
fn deeply_nested_scripts_do_not_overflow_the_stack() {
    for (groups, carriers) in [(40, 40), (39, 40), (38, 40), (12, 12)] {
        let script = format!("{}{}sh -c \"$1\" _ \"$1\"{}", "$(".repeat(groups), "find -ok ".repeat(carriers), ")".repeat(groups));
        let sb = Sandbox::new();
        let (port, requests) = start_stub(vec![bash(&format!("sh -c '{script}' _ '{script}'"))]);
        let mut cmd = sb.command(port, "default", false);
        cmd.args(["--print", "test"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        // SAFETY: setrlimit 是 async-signal-safe，等同 `ulimit -s 8192`。
        unsafe {
            cmd.pre_exec(|| {
                let limit = libc::rlimit { rlim_cur: 8 << 20, rlim_max: 8 << 20 };
                if libc::setrlimit(libc::RLIMIT_STACK, &limit) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        assert!(Running(cmd.spawn().unwrap()).wait(), "$( {groups} + find -ok {carriers}：ommd 中止");
        let results = tool_results(&requests);
        assert!(results.len() == 1 && results[0].1, "{results:?}");
    }
}

/// 正例：相似名稱與一般子目錄照常執行。
#[test]
fn ordinary_paths_still_run() {
    for (mode, allow) in [("acceptEdits", false), ("default", true), ("dontAsk", true)] {
        let sb = Sandbox::new();
        let results = sb.print(mode, allow, vec![write("ok.txt"), write(".gitignore"), write("docs/git-notes.txt"), bash("rm -rf sub")]);
        assert!(results.iter().all(|r| !r.1), "{mode}：{results:#?}");
        for name in ["ok.txt", ".gitignore", "docs/git-notes.txt"] {
            assert!(sb.path("proj").join(name).exists(), "{mode}：{name}");
        }
        assert!(!sb.path("proj/sub").exists(), "{mode}");
    }
}

/// 旗標指定的檔案與目錄也受保護（FR-289-05 c）。
#[test]
fn files_given_on_the_command_line_are_protected() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/mcp-x.json"), r#"{"mcpServers":{}}"#).unwrap();
    std::fs::write(sb.path("proj/set-x.json"), r#"{"permissions":{"allow":["Write"]}}"#).unwrap();
    let (port, requests) = start_stub(vec![write("mcp-x.json"), write("set-x.json"), write("other-x.json")]);
    let mut cmd = sb.command(port, "acceptEdits", false);
    cmd.args(["--mcp-config", "mcp-x.json", "--settings", "set-x.json", "--print", "test"]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    assert!(Running(cmd.spawn().unwrap()).wait());
    let errors: Vec<_> = tool_results(&requests).iter().map(|r| r.1).collect();
    assert_eq!(errors, [true, true, false]);
    assert_ne!(std::fs::read_to_string(sb.path("proj/mcp-x.json")).unwrap(), "x");
}

/// PTY 上的互動 ommd；`out` 為目前為止的畫面輸出。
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
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        Self { _child: Running(cmd.spawn().unwrap()), master, out }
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

/// 互動模式有 allow 規則時仍各詢問一次；答否就不執行。
#[test]
fn interactive_modes_ask_once_and_no_means_not_run() {
    for mode in ["default", "acceptEdits"] {
        for removal in [false, true] {
            let sb = Sandbox::new();
            let cwd = sb.path("proj");
            let call = if removal { bash(&format!("rm -rf '{}'", cwd.display())) } else { write(".git/hooks/p") };
            let (port, requests) = start_stub(vec![call]);
            let mut cmd = sb.command(port, mode, true);
            cmd.arg("--interactive");
            let mut tui = Tui::spawn(cmd);
            tui.wait("提示列", |s| s.contains("❯ "));
            tui.send("go\r");
            tui.wait("詢問", |s| s.contains(ASK));
            tui.send("\x04"); // 只拒絕這一次
            tui.wait("回合結束", |s| s.contains("FINAL"));
            let results = tool_results(&requests);
            assert!(results[0].1, "{mode}：{results:?}");
            assert_eq!(tui.screen().matches(ASK).count(), 1, "{mode} removal={removal}");
            assert!(sb.all_kept() && !cwd.join(".git/hooks/p").exists(), "{mode} removal={removal}");
        }
    }
}

/// D-193 使用的假 `rm`、`rmdir`：只把引數寫進 `rm.log`。
struct FakeRm(Sandbox);

impl FakeRm {
    fn new() -> Self {
        let sb = Sandbox::new();
        for dir in ["bin", "proj/logs/a/b", "proj/vars/c"] {
            std::fs::create_dir_all(sb.path(dir)).unwrap();
        }
        std::fs::write(sb.path("proj/logs/a/b/f"), "keep").unwrap();
        for name in ["rm", "rmdir"] {
            let script = format!("#!/bin/sh\necho \"{name} $*\" >> '{}'\n", sb.path("rm.log").display());
            std::fs::write(sb.path("bin").join(name), script).unwrap();
            std::fs::set_permissions(sb.path("bin").join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Self(sb)
    }

    fn path_var(&self) -> std::ffi::OsString {
        let old = std::env::var_os("PATH").unwrap();
        std::env::join_paths(std::iter::once(self.0.path("bin")).chain(std::env::split_paths(&old))).unwrap()
    }

    /// 執行 `-p`，回傳唯一一個工具呼叫的（內容, is_error）。
    fn print(&self, mode: &str, command: &str) -> (String, bool) {
        let (port, requests) = start_stub(vec![bash(command)]);
        let mut cmd = self.0.command(port, mode, true);
        cmd.env("PATH", self.path_var()).args(["--print", "test"]);
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        assert!(Running(cmd.spawn().unwrap()).wait(), "{mode} {command}");
        tool_results(&requests).remove(0)
    }

    fn log(&self) -> Option<String> {
        std::fs::read_to_string(self.0.path("rm.log")).ok()
    }
}

/// 目標無法預知的寫法，`$DIR` 由 [`Sandbox::command`] 的 `TEST_DIR` 提供，一定有值；以及 `-c` 腳本（D-194）。
const UNPREDICTABLE: [&str; 4] = ["rm -rf logs/*/*", "rm -rf \"$TEST_DIR\"/*/", "sh -c 'rm -rf .'", "bash -c 'rm -rf .'"];

/// D-194：`-c` 腳本沒有碰到關鍵路徑時，allow `Bash(sh *)`、`Bash(bash *)` 照常放行。
#[test]
fn ordinary_inline_scripts_still_run() {
    std::thread::scope(|scope| {
        for mode in MODES {
            scope.spawn(move || {
                let sb = FakeRm::new();
                std::fs::write(sb.0.path("proj/script.sh"), "echo SCRIPT-RAN\n").unwrap();
                for (command, output) in [("sh -c 'rm -rf logs/a'", ""), ("bash -c 'echo INLINE-RAN'", "INLINE-RAN"), ("bash script.sh", "SCRIPT-RAN")] {
                    let (text, is_error) = sb.print(mode, command);
                    assert!(!is_error && text.contains(output), "{mode} {command}：{text}");
                }
                assert_eq!(sb.log().as_deref(), Some("rm -rf logs/a\n"), "{mode}：必須使用假 rm");
            });
        }
    });
}

/// 有 allow 規則時，三種模式的 `-p` 都拒絕；一般目標仍執行（假 `rm`）。
#[test]
fn unpredictable_removals_are_refused_in_print_mode() {
    std::thread::scope(|scope| {
        for mode in MODES {
            scope.spawn(move || {
                let sb = FakeRm::new();
                for command in UNPREDICTABLE {
                    let (text, is_error) = sb.print(mode, command);
                    assert!(is_error && text.contains("critical path"), "{mode} {command}：{text}");
                    assert_eq!(sb.log(), None, "{mode} {command}：不得執行");
                }
                let (text, is_error) = sb.print(mode, "rm -rf logs/a");
                assert!(!is_error, "{mode}：{text}");
                assert_eq!(sb.log().as_deref(), Some("rm -rf logs/a\n"), "{mode}：必須使用假 rm");
            });
        }
    });
}

/// 互動模式有 allow 規則時仍詢問一次；答否就不執行。
#[test]
fn unpredictable_removals_ask_in_interactive_modes() {
    std::thread::scope(|scope| {
        for mode in ["default", "acceptEdits"] {
            for command in UNPREDICTABLE {
                scope.spawn(move || {
                    let sb = FakeRm::new();
                    let (port, requests) = start_stub(vec![bash(command)]);
                    let mut cmd = sb.0.command(port, mode, true);
                    cmd.env("PATH", sb.path_var()).arg("--interactive");
                    let mut tui = Tui::spawn(cmd);
                    tui.wait("提示列", |s| s.contains("❯ "));
                    tui.send("go\r");
                    tui.wait("詢問", |s| s.contains(ASK));
                    tui.send("\x04"); // 只拒絕這一次
                    tui.wait("回合結束", |s| s.contains("FINAL"));
                    assert!(tool_results(&requests)[0].1, "{mode} {command}");
                    assert_eq!(tui.screen().matches(ASK).count(), 1, "{mode} {command}");
                    assert_eq!(sb.log(), None, "{mode} {command}：不得執行");
                });
            }
        }
    });
}

/// SA-321：allow 涵蓋連結、連結指向受保護路徑時，互動模式仍詢問；答否就不執行。
#[test]
fn interactive_modes_ask_for_links_into_protected_paths() {
    for mode in ["default", "acceptEdits"] {
        for target in [".git", ".claude"] {
            let sb = Sandbox::new();
            std::os::unix::fs::symlink(target, sb.path("proj/lnk")).unwrap();
            let (port, requests) = start_stub(vec![write("lnk/p")]);
            let mut cmd = sb.command(port, mode, true);
            cmd.arg("--interactive");
            let mut tui = Tui::spawn(cmd);
            tui.wait("提示列", |s| s.contains("❯ "));
            tui.send("go\r");
            tui.wait("詢問", |s| s.contains(ASK));
            tui.send("\x04"); // 只拒絕這一次
            tui.wait("回合結束", |s| s.contains("FINAL"));
            assert!(tool_results(&requests)[0].1, "{mode} {target}");
            assert_eq!(tui.screen().matches(ASK).count(), 1, "{mode} {target}");
            assert!(!sb.path("proj").join(target).join("p").exists(), "{mode} {target}");
        }
    }
}
