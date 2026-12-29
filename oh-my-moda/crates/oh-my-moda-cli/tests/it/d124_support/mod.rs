//! D-124 測試共用：stub 端點、隔離環境與 pty。
#![allow(dead_code)] // 兩個測試檔各用一部分

#[path = "../common/pty.rs"]
mod pty;

use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(40);
const REVIEW_MARK: &str = "You are a code review subagent";
const CLEAR: &str = "\x1b[2J";
/// 壓縮摘要請求的固定標記（與 SA-347 的測試相同）。
pub const SUMMARY_MARK: &str = "CRITICAL: Respond with TEXT ONLY";
pub const OLD_ID: &str = "d1240000-0000-4000-8000-000000000001";

/// 主對話請求 body；審查請求卡住直到 `release_reviews`。
#[derive(Default)]
struct Stub {
    /// `/v1/models` 回報的（模型, 視窗）；空的時候回 404。
    windows: Vec<(&'static str, u64)>,
    requests: Mutex<Vec<String>>,
    review_seen: Mutex<bool>,
    released: (Mutex<bool>, Condvar),
}

fn read_body(stream: &mut TcpStream) -> (String, String) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0usize);
        if buf.len() >= pos + 4 + len {
            return (head, String::from_utf8_lossy(&buf[pos + 4..]).into_owned());
        }
    }
    Default::default()
}

/// 最後一則訊息含 `run-env` 時要求執行 bash；其餘回 `REPLY-<n>`（n＝第幾個請求）。
fn reply(stub: &Stub, body: String) -> serde_json::Value {
    if body.contains(REVIEW_MARK) {
        *stub.review_seen.lock().unwrap() = true;
        let gate = stub.released.0.lock().unwrap();
        drop(stub.released.1.wait_while(gate, |open| !*open).unwrap());
        return serde_json::json!([{"type": "text", "text":
            r#"[{"file":"a.rs","line":1,"summary":"D124-\u001b]0;D124-TITLE\u0007FINDING","suggestion":"fix","tags":[]}]"#}]);
    }
    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
    let last = parsed["messages"].as_array().and_then(|m| m.last()).map(|m| m.to_string()).unwrap_or_default();
    let is_summary = body.contains(SUMMARY_MARK);
    let mut requests = stub.requests.lock().unwrap();
    requests.push(body.clone());
    if is_summary {
        return serde_json::json!([{"type": "text", "text": "<summary>D316-SUMMARY</summary>"}]);
    }
    // `two-calls`：第一次工具結果之後再要求第二次工具呼叫（同一回合多次工具呼叫）。
    if last.contains("tool_result") && body.contains("two-calls") && body.contains("\"toolu_1\"") && !body.contains("\"toolu_2\"") {
        return serde_json::json!([{"type": "tool_use", "id": "toolu_2", "name": "bash",
            "input": {"command": "echo \"$OMMD_SESSION_ID\" >> tool-ids.log"}}]);
    }
    if last.contains("run-env") && !last.contains("tool_result") {
        // `slow-tool`：工具先建立 started.flag 再睡眠，供 Esc 中斷測試使用。
        let command = if last.contains("slow-tool") {
            "touch started.flag; sleep 30"
        } else {
            "echo \"$OMMD_SESSION_ID\" >> tool-ids.log"
        };
        return serde_json::json!([{"type": "tool_use", "id": format!("toolu_{}", requests.len()),
            "name": "bash", "input": {"command": command}}]);
    }
    serde_json::json!([{"type": "text", "text": format!("REPLY-{}.", requests.len())}])
}

fn serve(stub: &Stub, mut stream: TcpStream) {
    let (head, body) = read_body(&mut stream);
    let (status, out) = if head.starts_with("get ") && !stub.windows.is_empty() {
        let list: Vec<_> = stub.windows.iter().map(|(id, w)| serde_json::json!({"id": id, "context_window": w})).collect();
        ("200 OK", serde_json::json!({"data": list}).to_string())
    } else if head.starts_with("get ") {
        ("404 Not Found", "{}".to_string())
    } else {
        // 請求含 `big-usage` 時回報大的輸入用量（觸發自動壓縮門檻，窗口採預設 128,000）。
        // `two-calls` 時只有第一次工具結果之後的回應才回報大用量，門檻因此在第二次工具呼叫之後才達到。
        let big = body.contains("big-usage") && (!body.contains("two-calls") || body.matches("tool_use_id").count() >= 1);
        let input = if big { 120_000 } else { 1000 };
        let content = reply(stub, body);
        let stop = if content[0]["type"] == "tool_use" { "tool_use" } else { "end_turn" };
        let msg = serde_json::json!({
            "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
            "content": content, "stop_reason": stop, "usage": {"input_tokens": input, "output_tokens": 1000}
        });
        ("200 OK", msg.to_string())
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}",
        out.len()
    );
}

/// 隔離的 HOME、工作目錄、會話目錄與 stub。
pub struct Env {
    root: tempfile::TempDir,
    port: u16,
    stub: Arc<Stub>,
}

impl Env {
    pub fn new() -> Self {
        Self::with_windows(&[])
    }

    /// 端點回報 `windows` 各模型的視窗大小。
    pub fn with_windows(windows: &[(&'static str, u64)]) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d124-").tempdir().unwrap();
        for dir in ["home/.claude", "work", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let hook = format!("cat >> '{0}'; echo >> '{0}'", root.path().join("hooks.log").display());
        let settings = serde_json::json!({
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": hook}]}]},
            "statusLine": {"type": "command", "command": format!("cat > '{0}.new' && mv '{0}.new' '{0}'", root.path().join("status.json").display())}
        });
        std::fs::write(root.path().join("home/.claude/settings.json"), settings.to_string()).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Stub { windows: windows.to_vec(), ..Stub::default() });
        let shared = Arc::clone(&stub);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let stub = Arc::clone(&shared);
                std::thread::spawn(move || serve(&stub, stream));
            }
        });
        Self { root, port, stub }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.path().join(rel)
    }

    /// 工作目錄建成 git repo：main 一個 commit，review 分支再一個待審 commit。
    pub fn init_repo(&self) {
        let git = |args: &[&str]| {
            let status = Command::new("git").current_dir(self.path("work")).args(args).status().unwrap();
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q", "-b", "main"]);
        for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
            git(&["config", key, value]);
        }
        for (branch, text) in [("main", "fn a() {}\n"), ("review", "fn a() { panic!() }\n")] {
            if branch != "main" {
                git(&["checkout", "-q", "-b", branch]);
            }
            std::fs::write(self.path("work/a.rs"), text).unwrap();
            git(&["add", "a.rs"]);
            git(&["commit", "-q", "-m", branch]);
        }
    }

    /// 終端大小未知：逐行輸出。
    pub fn start(&self, args: &[&str]) -> Pty {
        self.start_sized(args, (0, 0))
    }

    /// `size`＝（列, 欄）；放得下時使用固定底部區（SA-210）。
    pub fn start_sized(&self, args: &[&str], size: (u16, u16)) -> Pty {
        self.start_custom(args, size, None, &[])
    }

    /// `path`：若有，PATH 只含該目錄（假的剪貼簿工具等）；`extra`：額外環境變數。
    pub fn start_custom(&self, args: &[&str], size: (u16, u16), path: Option<&std::path::Path>, extra: &[(&str, &str)]) -> Pty {
        let pty = Pty::spawn(self.command(args, path, extra), Arc::clone(&self.stub), size);
        pty.wait_for("❯ ");
        pty
    }

    /// `-p`（`--print`）單次執行，等行程結束回傳輸出。
    pub fn print(&self, args: &[&str]) -> std::process::Output {
        let mut cmd = self.command(args, None, &[]);
        cmd.stdin(Stdio::null());
        cmd.output().unwrap()
    }

    /// 送到端點的全部請求（含壓縮摘要請求），依送出順序。
    pub fn requests(&self) -> Vec<String> {
        self.stub.requests.lock().unwrap().clone()
    }

    fn command(&self, args: &[&str], path: Option<&std::path::Path>, extra: &[(&str, &str)]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(["--permission-mode", "bypassPermissions"])
            .args(args)
            .current_dir(self.path("work"))
            .env("HOME", self.path("home"))
            .env("TMPDIR", self.path("tmp"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "claude-sonnet-4")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1");
        cmd.env("TERM", "xterm-256color");
        if let Some(path) = path {
            cmd.env("PATH", path);
        }
        cmd.envs(extra.iter().copied());
        for key in [
            "OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMMD_SESSION_ID", "OMMD_SCRATCHPAD_DIR", "OMMD_TMPDIR",
            "ANTHROPIC_BASE_URL", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY", "ANTHROPIC_MODEL",
        ] {
            cmd.env_remove(key);
        }
        cmd
    }

    pub fn last_request(&self) -> String {
        self.stub.requests.lock().unwrap().last().cloned().unwrap_or_default()
    }

    /// 會話目錄內的檔案內容（不存在＝空字串）。
    pub fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.path("sessions").join(name)).unwrap_or_default()
    }

    /// 會話目錄內的全部會話 ID。
    pub fn session_ids(&self) -> Vec<String> {
        let Ok(dir) = std::fs::read_dir(self.path("sessions")) else { return Vec::new() };
        dir.flatten()
            .filter_map(|e| e.file_name().to_str()?.strip_suffix(".json").map(str::to_string))
            .filter(|n| n.len() == OLD_ID.len())
            .collect()
    }

    /// 除 `known` 之外唯一的會話 ID。
    pub fn other_session(&self, known: &[&str]) -> String {
        let mut ids = self.session_ids();
        ids.retain(|id| !known.contains(&id.as_str()));
        assert_eq!(ids.len(), 1, "應該剛好多一個會話：{ids:?}");
        ids.remove(0)
    }

    /// 工具子程序看到的 `OMMD_SESSION_ID`，依執行順序。
    pub fn tool_ids(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.path("work/tool-ids.log")).unwrap_or_default();
        log.lines().map(str::to_string).collect()
    }

    /// PreToolUse hook 收到的 `session_id`，依執行順序。
    pub fn hook_ids(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.path("hooks.log")).unwrap_or_default();
        log.lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .map(|v| v["session_id"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    /// 狀態列命令最近一次收到的 JSON。
    pub fn status(&self) -> serde_json::Value {
        let text = std::fs::read_to_string(self.path("status.json")).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn review_started(&self) -> bool {
        *self.stub.review_seen.lock().unwrap()
    }

    pub fn release_reviews(&self) {
        *self.stub.released.0.lock().unwrap() = true;
        self.stub.released.1.notify_all();
    }

    pub fn request_count(&self) -> usize {
        self.stub.requests.lock().unwrap().len()
    }
}

pub struct Pty {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
    stub: Arc<Stub>,
}

impl Pty {
    fn spawn(mut cmd: Command, stub: Arc<Stub>, (ws_row, ws_col): (u16, u16)) -> Self {
        let (master, slave) = pty::open(Some((ws_col, ws_row)));
        let io = || Stdio::from(slave.try_clone().unwrap());
        let child = cmd.stdin(io()).stdout(io()).stderr(io()).spawn().unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Self { child, master, out, stub }
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).replace('\r', "")
    }

    pub fn send(&mut self, line: &str) {
        self.master.write_all(line.as_bytes()).unwrap();
    }

    pub fn wait_for(&self, needle: &str) {
        self.wait_until(needle, || self.text().contains(needle));
    }

    pub fn wait_until(&self, what: &str, ok: impl Fn() -> bool) {
        let start = Instant::now();
        while !ok() {
            assert!(start.elapsed() < DEADLINE, "等不到 {what}；畫面：\n{}", self.text());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 送出 `line`，等 `needle` 在送出之後出現，再等下一個提示列；回傳這段新輸出。
    pub fn command(&mut self, line: &str, needle: &str) -> String {
        let from = self.text().len();
        self.send(&format!("{line}\n"));
        let fresh = || self.text().get(from..).unwrap_or_default().to_string();
        self.wait_until(needle, || {
            fresh().split_once(needle).is_some_and(|(_, rest)| rest.contains("❯ "))
        });
        fresh()
    }

    /// 完成一個對話回合，回傳模型的回覆文字。
    pub fn turn(&mut self, prompt: &str) -> String {
        let extra = if prompt.contains("run-env") { 2 } else { 1 };
        let reply = format!("REPLY-{}.", self.stub.requests.lock().unwrap().len() + extra);
        self.command(prompt, &reply);
        reply
    }

    pub fn clear(&mut self, command: &str) {
        self.command(command, CLEAR);
    }

    /// `/usage` 顯示的（總輸入, 總輸出）token。
    pub fn usage_tokens(&mut self) -> (u64, u64) {
        let out = self.command("/usage", "Prompt cache");
        let value = |label: &str| {
            let found = out.lines().find_map(|l| l.trim().strip_prefix(label)?.trim().parse().ok());
            found.unwrap_or_else(|| panic!("/usage 沒有 {label}：{out}"))
        };
        (value("總輸入 tokens："), value("總輸出 tokens："))
    }

    /// `/resume` 選單中選取摘要含 `label` 的會話。
    pub fn resume(&mut self, label: &str) {
        let from = self.text().len();
        self.send("/resume\n");
        let fresh = || self.text().get(from..).unwrap_or_default().to_string();
        self.wait_until("會話選單", || fresh().contains("Enter number"));
        let menu = fresh();
        let row = menu.lines().find(|l| l.trim_start().starts_with('[') && l.contains(label));
        let row = row.unwrap_or_else(|| panic!("選單沒有 {label}：{menu}"));
        let number = row.trim_start().trim_start_matches('[').split(']').next().unwrap().to_string();
        self.command(&number, "(loaded)");
    }

    pub fn exit(mut self) {
        self.send("/exit\n");
        self.wait_for("Goodbye!");
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
