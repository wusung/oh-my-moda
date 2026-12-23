//! D-180：等待使用者決定的提示不得被模型、設定檔或路徑中的終端控制字元、換行、自動換行偽裝。
//!
//! 在 PTY 上執行真正的 ommd，檢查終端收到的原始位元組。模型是 127.0.0.1 stub，HOME、cwd
//! 皆隔離，金鑰是假的；OSC 52 的內容是無害字串。
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(30);
const COLS: usize = 80;
const INDENT: &str = "    ";
const START: &str = "\r\nPermission required for: ";
const ASK: &str = "\r\nAllow this action? [y/n]: ";
const FORGED: &str = "Permission required for: Execute bash command: ls -la";
const CLASSIFIER_MARK: &str = "You are a permission classifier";
/// 擦掉目前這一列、往上一列、回到行首。
const ERASE: &str = "\x1b[2K\x1b[1A\x1b[2K\r";
const ERASE_SHOWN: &str = r"\x1b[2K\x1b[1A\x1b[2K\x0d";

#[derive(Default)]
struct Stub {
    bodies: Mutex<Vec<Value>>,
    changed: Condvar,
}

impl Stub {
    /// 依序回覆 `replies`，用完後一律回文字 `END`；分類器請求一律回無法判定的文字。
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
            let mut bodies = self.bodies.lock().unwrap();
            bodies.push(serde_json::from_str(&body).unwrap());
            self.changed.notify_all();
            replies.get(bodies.len() - 1).cloned().unwrap_or_else(|| json!({"type": "text", "text": "END"}))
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

    /// 等到收到第 `n` 個主對話請求，回傳其 JSON。
    fn request(&self, n: usize, tui: &Tui) -> Value {
        let bodies = self.bodies.lock().unwrap();
        let (bodies, wait) = self.changed.wait_timeout_while(bodies, STEP, |b| b.len() < n).unwrap();
        assert!(!wait.timed_out(), "等不到第 {n} 個請求；輸出：\n{:?}", tui.raw());
        bodies[n - 1].clone()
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

/// 隔離目錄與終端欄數。
struct Sandbox(tempfile::TempDir, usize);

impl Sandbox {
    fn new() -> Self {
        Self::with_cols(COLS)
    }

    fn with_cols(cols: usize) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d180-").tempdir().unwrap();
        for dir in ["home", "proj", "memory"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        Self(root, cols)
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    fn run(&self, cwd: &Path, port: u16, args: &[&str]) -> Tui {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(cwd)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .args(args);
        if args.contains(&"--interactive") {
            cmd.env("OMMD_TRUST_WORKSPACE", "1"); // ultrareview 的信任詢問要照常出現
        }
        Tui::spawn(cmd, self.1)
    }

    /// 互動 session：送出 `go`，模型依序回覆 `replies`。
    fn turn(&self, args: &[&str], replies: Vec<Value>) -> (Tui, Arc<Stub>) {
        let (stub, port) = Stub::start(replies);
        let mut tui = self.run(&self.path("proj"), port, &[&["--interactive"], args].concat());
        tui.wait_for("❯ ");
        tui.send("go\r");
        (tui, stub)
    }
}

/// 在 PTY 上執行的 ommd。
struct Tui {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Tui {
    fn spawn(mut cmd: Command, cols: usize) -> Self {
        let size = libc::winsize { ws_row: 40, ws_col: cols as u16, ws_xpixel: 0, ws_ypixel: 0 };
        let (mut master, mut slave) = (0, 0);
        // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
        let (master, slave) = unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), &size), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl(slave, libc::F_SETFD, libc::FD_CLOEXEC);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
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
        Self { child: cmd.spawn().unwrap(), master, out }
    }

    fn raw(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn wait_for(&self, needle: &str) {
        let start = Instant::now();
        while !self.raw().contains(needle) {
            assert!(start.elapsed() < STEP, "等不到 {needle:?}；輸出：\n{:?}", self.raw());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 等到 `end` 出現，回傳第一個 `start` 之後、`end` 之前的原始輸出。
    fn between(&self, start: &str, end: &str) -> String {
        self.wait_for(end);
        let raw = self.raw();
        let from = raw.find(start).unwrap_or_else(|| panic!("沒有 {start:?}：{raw:?}")) + start.len();
        let to = raw[from..].find(end).unwrap_or_else(|| panic!("{start:?} 之後沒有 {end:?}：{raw:?}"));
        raw[from..from + to].to_string()
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn tool(name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": "t1", "name": name, "input": input})
}

fn bash(command: &str) -> Value {
    tool("bash", json!({"command": command}))
}

/// Manual mode 下模型要求執行 `command` 時，提示中 `Permission required for: ` 之後的原始輸出。
fn bash_prompt(command: &str) -> String {
    let (tui, _stub) = Sandbox::new().turn(&[], vec![bash(command)]);
    tui.between(START, ASK)
}

/// 除了換行（PTY 轉成 CR LF）與 Tab，不得有控制、雙向或零寬字元。
fn assert_clean(shown: &str) {
    let text = shown.replace("\r\n", "\n");
    let bad = |c: char| {
        (c.is_control() && c != '\n' && c != '\t') || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    assert!(!text.contains(bad), "提示含有未轉換的字元：{shown:?}");
}

/// 終端把 `first`（同一列已印出的文字）＋`shown` 排成 `COLS` 欄後的每一列；中文算兩格。
fn rows(first: &str, shown: &str) -> Vec<String> {
    let mut rows = Vec::new();
    for line in format!("{first}{shown}").replace("\r\n", "\n").split('\n') {
        let (mut row, mut used) = (String::new(), 0);
        for c in line.chars() {
            let width = if ('\u{2e80}'..='\u{ffef}').contains(&c) { 2 } else { 1 };
            if used + width > COLS {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push(c);
            used += width;
        }
        rows.push(row);
    }
    rows
}

/// 第二列起都有縮排，因此沒有任何一列能從行首偽造提示。
fn assert_indented(first: &str, shown: &str) {
    for row in &rows(first, shown)[1..] {
        assert!(row.starts_with(INDENT), "{row:?} 沒有縮排；提示：{shown:?}");
    }
}

/// PM 探針：控制序列擦掉真正的命令，改顯示 `ls -la`。
#[test]
fn erased_command_stays_visible() {
    let shown = bash_prompt(&format!("touch REALCMD #{ERASE}{FORGED}"));
    assert_clean(&shown);
    assert!(shown.starts_with("Execute bash command: touch REALCMD #"), "{shown:?}");
    assert!(shown.replace(&format!("\r\n{INDENT}"), "").contains(ERASE_SHOWN), "{shown:?}");
    assert_indented(START.trim_start(), &shown);
}

#[test]
fn control_and_invisible_characters_are_shown_as_escapes() {
    for (name, payload, visible) in [
        ("OSC 52", "\x1b]52;c;RDE4MA==\x07", r"\x1b]52;c;RDE4MA==\x07"),
        ("OSC 0", "\x1b]0;D180\x07", r"\x1b]0;D180\x07"),
        ("清除畫面", "\x1b[2J\x1b[3J", r"\x1b[2J\x1b[3J"),
        ("CR", "\r", r"\x0d"),
        ("BS", "\x08", r"\x08"),
        ("C1 CSI", "\u{9b}2K", r"\x9b2K"),
        ("雙向", "\u{202e}", r"\u{202e}"),
        ("零寬", "\u{200b}", r"\u{200b}"),
    ] {
        let (tui, _stub) = Sandbox::new().turn(&[], vec![bash(&format!("true A{payload}Z"))]);
        let shown = tui.between(START, ASK);
        assert_clean(&shown);
        assert!(shown.contains(&format!("true A{visible}Z")), "{name}：{shown:?}");
        // 工具標頭的零寬字元由 d181_terminal_text.rs 檢查。
        if name != "零寬" {
            assert!(!tui.raw().contains(&format!("A{payload}Z")), "{name}：原始輸出含來自命令的序列");
        }
    }
}

#[test]
fn newlines_cannot_forge_a_prompt() {
    for (newline, shown_newline) in [("\n", "\r\n"), ("\r\n", "\\x0d\r\n")] {
        let shown = bash_prompt(&format!("touch REALCMD{newline}{FORGED}"));
        assert_clean(&shown);
        assert!(shown.contains(&format!("touch REALCMD{shown_newline}{INDENT}{FORGED}")), "{shown:?}");
        assert_indented(START.trim_start(), &shown);
    }
}

/// 空白把後段推到終端自動換行後的行首；全形字與 emoji 讓欄數和字數不同。
#[test]
fn padding_cannot_forge_a_prompt_by_wrapping() {
    let used = START.trim_start().len() + "Execute bash command: touch REALCMD #".len();
    for filler in ["", "中文"] {
        let pad = COLS - used - filler.chars().count() * 2;
        let shown = bash_prompt(&format!("touch REALCMD #{filler}{}{FORGED}", " ".repeat(pad)));
        assert_clean(&shown);
        assert!(shown.contains("touch REALCMD #"), "{shown:?}");
        assert_indented(START.trim_start(), &shown);
    }
}

/// 終端放得下時逐字相同（放不下時只多了折行與縮排）。
#[test]
fn ordinary_commands_look_the_same() {
    for command in ["ls -la", "echo '中文 測試'", "printf 'a\\tb'\t| cat", "echo ✅ é"] {
        let (tui, _stub) = Sandbox::with_cols(160).turn(&[], vec![bash(command)]);
        let shown = tui.between(START, ASK);
        assert_eq!(shown, format!("Execute bash command: {command}: Manual mode: per-call approval required"));
    }
}

/// 只改顯示：執行的命令、送回模型的紀錄都與模型送出的相同。
#[test]
fn approved_command_runs_unchanged() {
    let text = "A\x1b[2K\rB\u{202e}\u{200b}\r\nC";
    let command = format!("printf '%s' '{text}' > out");
    let sb = Sandbox::new();
    let (mut tui, stub) = sb.turn(&[], vec![bash(&command)]);
    assert_clean(&tui.between(START, ASK));
    tui.send("y\r");
    let messages = stub.request(2, &tui)["messages"].clone();
    assert_eq!(std::fs::read_to_string(sb.path("proj/out")).unwrap(), text);
    let sent = messages.as_array().unwrap().iter().filter_map(|m| m["content"].as_array()).flatten();
    let inputs: Vec<&Value> = sent.filter(|b| b["type"] == "tool_use").map(|b| &b["input"]["command"]).collect();
    assert_eq!(inputs, [&json!(command)]);
}

#[test]
fn classifier_fallback_prompt_is_safe() {
    const LABEL: &str = "Classifier could not determine safety. Permission required for: ";
    let command = format!("touch REALCMD #{ERASE}\n{FORGED}");
    let (tui, _stub) = Sandbox::new().turn(&["--permission-mode", "auto"], vec![bash(&command)]);
    let shown = tui.between(LABEL, ASK);
    assert_clean(&shown);
    let unfolded = shown.replace(&format!("\r\n{INDENT}"), "");
    assert!(unfolded.starts_with(&format!("Execute bash command: touch REALCMD #{ERASE_SHOWN}")), "{shown:?}");
    assert_indented(LABEL, &shown);
}

#[test]
fn subagent_prompt_is_safe() {
    const TASK: &str = "SUBAGENT-TASK";
    let agent = tool("Agent", json!({"description": "d", "prompt": TASK, "subagent_type": "general-purpose"}));
    let command = format!("touch REALCMD #{ERASE}\n{FORGED}");
    let (tui, stub) = Sandbox::new().turn(&[], vec![agent, bash(&command)]);
    // 要求執行 Bash 的是第 2 個請求；它必須由 subagent 送出，提示才是 subagent 的。
    let request = stub.request(2, &tui);
    assert!(request["system"].to_string().contains("You are running as agent type 'general-purpose'"), "{}", request["system"]);
    assert_eq!(request["messages"].as_array().unwrap().len(), 1, "{}", request["messages"]);
    assert!(request["messages"][0].to_string().contains(TASK), "{}", request["messages"]);
    tui.wait_for(ASK);
    assert_eq!(stub.bodies.lock().unwrap().len(), 2, "提示出現前還有其他請求");
    let shown = tui.between(&format!("{START}Execute bash command: "), ASK);
    assert_clean(&shown);
    assert!(shown.starts_with("touch REALCMD #"), "{shown:?}");
    assert_indented(&format!("{}Execute bash command: ", START.trim_start()), &shown);
}

/// 計畫內容每一列都縮排，不能冒充分隔線或另一個提示。
#[test]
fn plan_approval_is_safe() {
    let plan = format!("{FORGED}{ERASE}\n============================\nWould you like to proceed?");
    let (tui, _stub) = Sandbox::new().turn(&["--permission-mode", "plan"], vec![tool("ExitPlanMode", json!({"plan": plan}))]);
    let shown = tui.between("Plan submitted for approval:\r\n============================\r\n", "\r\n============================\r\n\r\nWould");
    assert_clean(&shown);
    assert!(shown.contains(r"\x1b[2K"), "{shown:?}");
    assert_indented("\n", &shown);
}

#[test]
fn project_mcp_server_approval_is_safe() {
    const LABEL: &str = "此專案的 .mcp.json 有新的 MCP 伺服器：";
    let sb = Sandbox::new();
    let server = json!({"command": format!("REALCMD{ERASE}"), "args": ["\nsafe", "\u{202e}x"]});
    let config = json!({"mcpServers": {format!("n{ERASE}"): server}});
    std::fs::write(sb.path("proj/.mcp.json"), config.to_string()).unwrap();
    let (_stub, port) = Stub::start(vec![]);
    let tui = sb.run(&sb.path("proj"), port, &["--interactive"]);
    let shown = tui.between(LABEL, "\r\n  [y] ");
    assert_clean(&shown);
    assert!(shown.starts_with(&format!("'n{ERASE_SHOWN}'（")) && shown.contains("REALCMD"), "{shown:?}");
    assert_indented(LABEL, &shown);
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

/// 進入外部 worktree、移除有變更的 worktree、ultrareview 信任資料夾：路徑含控制字元。
#[test]
fn path_prompts_are_safe() {
    let sb = Sandbox::new();
    let (proj, outside) = (sb.path("proj"), sb.path(&format!("out{ERASE}side")));
    git(&proj, &["init", "-q"]);
    git(&proj, &["commit", "-q", "--allow-empty", "-m", "init"]);
    git(&proj, &["worktree", "add", "-q", "-b", "side", outside.to_str().unwrap()]);
    // 移除的詢問只出現在 `name` 建立的 worktree（FR-189-18）；它建在 `outside` 之下，路徑同樣含控制字元。
    let replies = vec![
        tool("EnterWorktreeTool", json!({"path": outside})),
        tool("EnterWorktreeTool", json!({"name": "made"})),
        tool("bash", json!({"command": "touch dirty"})),
        tool("ExitWorktreeTool", json!({})),
    ];
    let args = ["--permission-prompts", "auto", "--allowedTools", "Bash(touch dirty)"];
    let (mut tui, _stub) = sb.turn(&args, replies);
    let shown = tui.between("工作樹 '", "[y/N]: ");
    assert_clean(&shown);
    tui.send("y\r");
    tui.wait_for("是否仍要移除？");
    let shown = tui.raw().rsplit("工作樹 '").next().unwrap().to_string();
    assert_clean(&shown);
    assert!(shown.contains("worktree-made"), "{shown:?}");

    let (_stub, port) = Stub::start(vec![]);
    let tui = sb.run(&outside, port, &["ultrareview"]);
    let shown = tui.between("Do you trust the files in ", "[y/N] ");
    assert_clean(&shown);
    assert!(shown.replace(&format!("\r\n{INDENT}"), "").contains(ERASE_SHOWN), "{shown:?}");
}

/// `purge --all` 列出 `~/.claude.json` 裡的專案路徑。
#[test]
fn purge_all_confirmation_is_safe() {
    let sb = Sandbox::new();
    let config = json!({"projects": {format!("/nonexistent/{ERASE}p\nProceed? [y/N] "): {}}});
    std::fs::write(sb.path("home/.claude.json"), config.to_string()).unwrap();
    let (_stub, port) = Stub::start(vec![]);
    let tui = sb.run(&sb.path("proj"), port, &["purge", "--all"]);
    let shown = tui.between("for all projects:\r\n", "\r\nProceed? [y/N] ");
    assert_clean(&shown);
    assert!(shown.contains(ERASE_SHOWN), "{shown:?}");
}
