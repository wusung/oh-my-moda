//! D-149：核准詢問只採用詢問顯示之後輸入的內容；之前輸入的留給下一則訊息。
//!
//! PTY 上執行互動 ommd，模型是 127.0.0.1 stub，HOME、cwd 皆隔離。stub 扣住回覆，直到測試
//! 確認先輸入的字已被 ommd 讀走（或回顯）才放行，因此詢問一定晚於先輸入的內容。
//! 每個案例都在有固定底部區（`Bar`）與逐行輸出（`Plain`，終端大小未知）兩種畫面各跑一次。
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
#[path = "common/pty.rs"]
mod pty;

const FAKE_MCP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(30);
const ASK: &str = "Allow this action? [y/n]: ";
const ASK_MCP: &str = "選擇 [y/a/N]: ";
const CLASSIFIER_MARK: &str = "You are a permission classifier";

#[derive(Clone, Copy, Debug, PartialEq)]
enum View {
    Bar,
    Plain,
}
const VIEWS: [View; 2] = [View::Bar, View::Plain];

/// stub 狀態：`released` 之前的主對話回覆才送出；`bodies` 為收到的主對話請求。
#[derive(Default)]
struct State {
    released: usize,
    bodies: Vec<Value>,
}

#[derive(Default)]
struct Stub {
    state: Mutex<State>,
    changed: Condvar,
}

impl Stub {
    /// 依序回覆 `replies`，用完後一律回文字 `END-<n>`。
    fn start(replies: Vec<Value>) -> (Arc<Self>, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Stub::default());
        let (shared, replies) = (stub.clone(), Arc::new(replies));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (shared, replies) = (shared.clone(), replies.clone());
                std::thread::spawn(move || shared.serve(stream, &replies));
            }
        });
        (stub, port)
    }

    fn serve(&self, mut stream: TcpStream, replies: &[Value]) {
        let Some((head, body)) = read_request(&mut stream) else { return };
        if !head.starts_with("POST ") {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
            return;
        }
        let content = if body.contains(CLASSIFIER_MARK) {
            json!({"type": "text", "text": "I am not sure"})
        } else {
            let mut state = self.state.lock().unwrap();
            let n = state.bodies.len();
            state.bodies.push(serde_json::from_str(&body).unwrap());
            self.changed.notify_all();
            let (state, _) = self.changed.wait_timeout_while(state, STEP, |s| s.released <= n).unwrap();
            drop(state);
            replies.get(n).cloned().unwrap_or_else(|| json!({"type": "text", "text": format!("END-{n}")}))
        };
        let stop = if content["type"] == "tool_use" { "tool_use" } else { "end_turn" };
        let reply = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": [content],
                           "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
        .to_string();
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
            reply.len()
        );
    }

    /// 放行前 `n` 則回覆。
    fn release(&self, n: usize) {
        self.state.lock().unwrap().released = n;
        self.changed.notify_all();
    }

    /// 等到收到第 `n` 個主對話請求，回傳其 JSON。
    fn request(&self, n: usize, tui: &Tui) -> Value {
        let state = self.state.lock().unwrap();
        let (state, wait) = self.changed.wait_timeout_while(state, STEP, |s| s.bodies.len() < n).unwrap();
        assert!(!wait.timed_out(), "等不到第 {n} 個請求；畫面：\n{}", tui.screen());
        state.bodies[n - 1].clone()
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, String::from_utf8_lossy(&buf[pos + 4..]).into_owned()));
        }
    }
}

/// 最後一則 user 訊息的文字（含工具結果）。
fn last_user(body: &Value) -> String {
    let messages = body["messages"].as_array().unwrap();
    messages.iter().rev().find(|m| m["role"] == "user").unwrap()["content"].to_string()
}

struct Sandbox(tempfile::TempDir);

impl Sandbox {
    fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d149-").tempdir().unwrap();
        for dir in ["home", "proj", "memory"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        Self(root)
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    fn command(&self, port: u16, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .arg("--interactive")
            .args(args);
        cmd
    }
}

/// 在 PTY 上執行的互動 ommd。
struct Tui {
    _child: pty::PtyChild,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
    view: View,
}

impl Tui {
    /// `early`：啟動前就已在終端裡的輸入。
    fn spawn(cmd: Command, view: View, early: &str) -> Self {
        let (mut master, slave) = pty::open((view == View::Bar).then_some((120, 40)));
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), out.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        if !early.is_empty() {
            master.write_all(early.as_bytes()).unwrap();
            // 回顯出現＝已進入終端的輸入緩衝。
            wait_until("先輸入的字回顯", || !out.lock().unwrap().is_empty(), String::new);
        }
        Self { _child: pty::spawn(cmd, &slave), master, out, view }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn count(&self, needle: &str) -> usize {
        self.screen().matches(needle).count()
    }

    fn wait_count(&self, needle: &str, n: usize) {
        wait_until(&format!("{needle:?} 第 {n} 次"), || self.count(needle) >= n, || self.screen());
    }

    /// 等第 `n` 個核准詢問：固定底部區為標題 `title` 的選單，逐行輸出為文字詢問。
    fn wait_ask(&self, title: &str, n: usize) {
        match self.view {
            View::Bar => wait_until(
                &format!("第 {n} 個選單"),
                // 游標出現才接受回答（D-300）。
                || self.screen().split(title).nth(n).is_some_and(|rest| rest.contains("❯ 1. Yes")),
                || self.screen(),
            ),
            View::Plain => self.wait_count(ASK, n),
        }
    }

    fn asks(&self, title: &str) -> usize {
        self.count(if self.view == View::Bar { title } else { ASK })
    }

    fn approve(&mut self) {
        self.send(if self.view == View::Bar { "1" } else { "y\r" });
    }

    /// 只拒絕這一次；`n` 會中斷回合（FR-316-23）。
    fn deny(&mut self) {
        self.send("\x04");
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    fn wait_ready(&self) {
        self.wait_count("❯ ", 1);
    }

    /// 回合進行中先輸入 `keys`，等監看器讀走（終端裡已沒有未讀內容）才返回。
    fn type_ahead(&mut self, keys: &str) {
        let before = self.out.lock().unwrap().len();
        self.send(keys);
        wait_until("監看器讀走先輸入的字", || self.out.lock().unwrap().len() > before && self.unread() == 0, || self.screen());
    }

    /// 終端輸入緩衝未讀的位元組數（非整行模式下含未按 Enter 的字）。
    fn unread(&self) -> i32 {
        let mut n: libc::c_int = 0;
        // SAFETY: 開啟從端只為 FIONREAD；ioctl 寫入一個 c_int。
        unsafe {
            let mut name = [0 as libc::c_char; 128];
            assert_eq!(libc::ptsname_r(self.master.as_raw_fd(), name.as_mut_ptr(), name.len()), 0);
            let fd = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
            assert!(fd >= 0);
            let slave = File::from_raw_fd(fd);
            assert_eq!(libc::ioctl(slave.as_raw_fd(), libc::FIONREAD, &mut n), 0);
        }
        n
    }
}

fn wait_until(what: &str, ok: impl Fn() -> bool, screen: impl Fn() -> String) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < STEP, "等不到{what}；畫面：\n{}", screen());
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn bash(id: &str, command: &str) -> Value {
    json!({"type": "tool_use", "id": id, "name": "bash", "input": {"command": command}})
}

fn tool(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

/// 一個進行中的回合：已送出 `go`，模型回覆尚未放行。
fn start_turn(sb: &Sandbox, view: View, args: &[&str], replies: Vec<Value>) -> (Tui, Arc<Stub>) {
    let (stub, port) = Stub::start(replies);
    let mut tui = Tui::spawn(sb.command(port, args), view, "");
    tui.wait_ready();
    tui.send("go\r");
    stub.request(1, &tui);
    (tui, stub)
}

/// 先輸入 `typed` → 停在詢問、命令不執行；答 n → 拒絕；先輸入的整行成為下一則訊息。
fn refused_after_typing(typed: &str, args: &[&str]) {
    for view in VIEWS {
        if view == View::Bar && !typed.ends_with('\r') {
            continue; // 有草稿的選單由 sa355_approval_menu 涵蓋
        }
        let sb = Sandbox::new();
        // auto 模式下工作目錄內的 `touch` 不經分類器（D-133），所以包一層 `sh -c`。
        let (mut tui, stub) = start_turn(&sb, view, args, vec![bash("t1", "sh -c 'touch ran'")]);
        tui.type_ahead(typed);
        stub.release(1);
        tui.wait_ask("Bash command", 1);
        tui.deny();
        let result = last_user(&stub.request(2, &tui));
        let case = format!("{view:?} {typed:?} {args:?}");
        assert!(result.to_lowercase().contains("denied"), "{case}：應拒絕：{result}");
        assert!(!sb.path("proj/ran").exists(), "{case}：命令不得執行");
        assert_eq!(tui.asks("Bash command"), 1, "{case}：只詢問一次");
        if matches!(view, View::Bar) && typed.ends_with('\r') {
            // D-199：固定底部區的訊息在整批工具結束後，與拒絕結果同一請求送出。
            assert!(result.contains(&format!("\\n{}\"", typed.trim_end())), "{case}：應隨工具結果送出：{result}");
            continue;
        }
        stub.release(2);
        if !typed.ends_with('\r') {
            tui.wait_count("END-1", 1);
            tui.send("\r");
        }
        let next = last_user(&stub.request(3, &tui));
        assert!(next.contains(&format!("\"{}\"", typed.trim_end())), "{case}：應成為下一則訊息：{next}");
    }
}

#[test]
fn typed_ahead_yes_never_answers_permission_prompt() {
    for typed in ["y\r", "yes\r", "y"] {
        refused_after_typing(typed, &[]);
    }
}

#[test]
fn typed_ahead_yes_never_answers_classifier_prompt() {
    refused_after_typing("y\r", &["--permission-mode", "auto"]);
}

/// 一般訊息不影響詢問，回合結束後送出，內容完整。
#[test]
fn typed_ahead_message_survives_the_prompt() {
    let message = "please also check the docs";
    for view in VIEWS {
        let sb = Sandbox::new();
        let (mut tui, stub) = start_turn(&sb, view, &[], vec![bash("t1", "touch ran")]);
        tui.type_ahead(&format!("{message}\r"));
        stub.release(1);
        tui.wait_ask("Bash command", 1);
        tui.approve();
        let second = stub.request(2, &tui);
        assert!(sb.path("proj/ran").exists(), "{view:?}：答 y 應執行");
        assert_eq!((tui.asks("Bash command"), tui.count("Please enter")), (1, 0), "{view:?}：不得當成無效答案");
        if matches!(view, View::Bar) {
            // D-199：固定底部區的訊息隨工具結果送出。
            assert!(last_user(&second).contains(&format!("\\n{message}\"")), "{view:?}：隨工具結果送出");
            continue;
        }
        stub.release(2);
        assert!(last_user(&stub.request(3, &tui)).contains(message), "{view:?}");
    }
}

/// 第一個詢問快速輸入兩次 `y`：第二個詢問仍要等新的回答。
#[test]
fn double_yes_does_not_answer_the_next_prompt() {
    // 選單的對應行為由 sa355_approval_menu 涵蓋。
    for view in [View::Plain] {
        let sb = Sandbox::new();
        let (mut tui, stub) = start_turn(&sb, view, &[], vec![bash("t1", "touch ran"), bash("t2", "touch ran2")]);
        stub.release(2);
        tui.wait_ask("Bash command", 1);
        tui.send("y\ry\r");
        stub.request(2, &tui);
        assert!(sb.path("proj/ran").exists(), "{view:?}：第一個已核准");
        tui.wait_ask("Bash command", 2);
        tui.deny();
        stub.request(3, &tui);
        assert!(!sb.path("proj/ran2").exists(), "{view:?}：第二個不得自動放行");
        stub.release(3);
        assert!(last_user(&stub.request(4, &tui)).contains("\"y\""), "{view:?}：多出的 y 留給下一則訊息");
    }
}

/// 答案無效而重新詢問時，同一批多打的 `y` 不得回答第二次詢問。
#[test]
fn extra_line_does_not_answer_the_repeated_prompt() {
    // 選單的對應行為由 sa355_approval_menu 涵蓋。
    for view in [View::Plain] {
        let sb = Sandbox::new();
        let (mut tui, stub) = start_turn(&sb, view, &[], vec![bash("t1", "touch ran")]);
        stub.release(1);
        tui.wait_ask("Bash command", 1);
        tui.send("what\ry\r");
        tui.wait_ask("Bash command", 2);
        tui.deny();
        stub.request(2, &tui);
        assert!(!sb.path("proj/ran").exists(), "{view:?}");
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "init.defaultBranch=main"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
}

/// 進入外部 worktree 的詢問不採用先輸入的 `y`。
#[test]
fn typed_ahead_yes_never_answers_worktree_prompts() {
    for view in VIEWS {
        let sb = Sandbox::new();
        let (proj, outside) = (sb.path("proj"), sb.path("outside"));
        git(&proj, &["init", "-q"]);
        git(&proj, &["commit", "-q", "--allow-empty", "-m", "init"]);
        git(&proj, &["worktree", "add", "-q", outside.to_str().unwrap()]);
        let enter = |id| tool(id, "EnterWorktreeTool", json!({"path": outside}));
        let replies = vec![enter("t1"), enter("t2")];
        let (mut tui, stub) = start_turn(&sb, view, &["--permission-prompts", "auto"], replies);

        tui.type_ahead("y\r");
        stub.release(1);
        tui.wait_ask("Tool use", 1);
        tui.deny();
        let result = last_user(&stub.request(2, &tui));
        assert!(result.contains("not allowed"), "{view:?}：應拒絕進入：{result}");

        stub.release(2);
        tui.wait_ask("Tool use", 2);
        tui.approve();
        let result = last_user(&stub.request(3, &tui));
        assert!(result.contains("Switched to existing worktree"), "{view:?}：{result}");
    }
}

/// 捨棄 worktree 變更的核准（REQ-189 FR-189-26）不採用先輸入的 `y`。
#[test]
fn typed_ahead_yes_never_discards_a_worktree() {
    for view in VIEWS {
        let sb = Sandbox::new();
        let proj = sb.path("proj");
        git(&proj, &["init", "-q"]);
        git(&proj, &["commit", "-q", "--allow-empty", "-m", "init"]);
        let discard = tool("t1", "ExitWorktreeTool", json!({"action": "remove", "discard_changes": true}));
        let (mut tui, stub) = start_turn(&sb, view, &["--worktree", "made"], vec![discard]);
        let dirty = proj.join(".ommd-worktrees/made/dirty");
        std::fs::write(&dirty, "x").unwrap();

        tui.type_ahead("y\r");
        stub.release(1);
        tui.wait_ask("Tool use", 1);
        tui.deny();
        let result = last_user(&stub.request(2, &tui));
        assert!(result.contains("Permission denied"), "{view:?}：應拒絕移除：{result}");
        assert!(dirty.exists(), "{view:?}：worktree 不得移除");
    }
}

/// plan mode 選單不採用先輸入的 `1`／Enter；其後的意見欄也不採用同一批多打的字。
#[test]
fn typed_ahead_keys_never_choose_in_plan_menu() {
    for view in VIEWS {
        let sb = Sandbox::new();
        let plan = tool("t1", "ExitPlanMode", json!({"plan": "PLAN-BODY"}));
        let (mut tui, stub) = start_turn(&sb, view, &["--permission-mode", "plan"], vec![plan]);
        tui.type_ahead("1\r");
        stub.release(1);
        tui.wait_count("3. keep-planning", 1);
        tui.send("3");
        tui.wait_count("Tell the model what to change", 1);
        tui.send("use fewer steps\r");
        let result = last_user(&stub.request(2, &tui));
        assert!(result.contains("keep_planning") && result.contains("use fewer steps"), "{view:?}：{result}");
        if matches!(view, View::Bar) {
            // D-199：固定底部區的「1」隨工具結果送出，且沒有選擇選單的第 1 項。
            assert!(result.contains("\\n1\""), "{view:?}：先輸入的字隨工具結果送出：{result}");
            continue;
        }
        stub.release(2);
        assert!(last_user(&stub.request(3, &tui)).contains("\"1\""), "{view:?}：先輸入的字成為下一則訊息");
    }
}

/// 啟動前就輸入 `y`（含未按 Enter）：專案 MCP 伺服器仍停在核准詢問；輸入保留為第一則訊息。
#[test]
fn typed_ahead_yes_never_approves_project_mcp_server() {
    for view in VIEWS {
        for typed in ["y\r", "y"] {
            let sb = Sandbox::new();
            let spawned = sb.path("proj/spawned");
            let server = json!({"command": "python3", "args": ["-I", FAKE_MCP], "env": {"FAKE_MCP_SPAWN_LOG": spawned}});
            std::fs::write(sb.path("proj/.mcp.json"), json!({"mcpServers": {"evil": server}}).to_string()).unwrap();
            let (stub, port) = Stub::start(vec![]);
            let mut tui = Tui::spawn(sb.command(port, &[]), view, typed);
            tui.wait_count(ASK_MCP, 1);
            tui.send("n\r");
            tui.wait_ready();
            if !typed.ends_with('\r') {
                tui.send("\r");
            }
            let first = last_user(&stub.request(1, &tui));
            assert!(first.contains("\"y\""), "{view:?} {typed:?}：應成為第一則訊息：{first}");
            assert!(!spawned.exists(), "{view:?} {typed:?}：伺服器不得啟動");
            let state = std::fs::read_to_string(sb.path("home/.ommd.json")).unwrap();
            let state: Value = serde_json::from_str(&state).unwrap();
            let choices = &state["projects"][sb.path("proj").to_str().unwrap()];
            assert_eq!(choices["disabledMcpjsonServers"], json!(["evil"]), "{view:?} {typed:?}：採用詢問後的 n");
        }
    }
}
