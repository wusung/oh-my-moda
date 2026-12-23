//! D-174（REQ-051 FR-051-03～05、08）：`--safe-mode` 不得繞過 managed 政策與權限規則。
//!
//! 127.0.0.1 stub 要求一次 `bash` 工具呼叫建立標記檔；HOME、cwd、managed 檔皆在 tempdir，
//! 只用假 token。每個案例在一般模式與 safe mode 各跑一次，政策類案例另跑互動模式（PTY）。
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(60);
const ASK: &str = "Allow this action? [y/n]: ";
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];

// ---------------------------------------------------------------------------
// stub
// ---------------------------------------------------------------------------

type Bodies = Arc<Mutex<Vec<Value>>>;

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

/// 沒有 tool_result 的請求回 `bash` 呼叫，其餘回文字 `done`；分類器請求一律回 allow。
fn serve(mut stream: TcpStream, command: &str, bodies: &Bodies) {
    let Some((head, body)) = read_request(&mut stream) else { return };
    let (status, reply) = if head.starts_with("POST ") {
        bodies.lock().unwrap().push(serde_json::from_str(&body).unwrap());
        let (block, stop) = if body.contains(CLASSIFIER_MARK) {
            (json!({"type": "text", "text": "allow"}), "end_turn")
        } else if body.contains("tool_result") {
            (json!({"type": "text", "text": "done"}), "end_turn")
        } else {
            (json!({"type": "tool_use", "id": "toolu_d174", "name": "bash", "input": {"command": command}}), "tool_use")
        };
        let v = json!({"id": "m", "type": "message", "role": "assistant", "model": "stub", "content": [block],
                       "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}});
        ("200 OK", v.to_string())
    } else {
        // `--model` 會先查清單；須列出被封鎖的模型，否則程式因「模型不存在」結束，驗不到政策。
        ("200 OK", json!({"data": [{"id": "stub"}, {"id": "blocked-model"}]}).to_string())
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn start_stub(command: String) -> (u16, Bodies) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies = Bodies::default();
    let shared = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (command, shared) = (command.clone(), shared.clone());
            std::thread::spawn(move || serve(stream, &command, &shared));
        }
    });
    (port, bodies)
}

// ---------------------------------------------------------------------------
// 執行環境
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ui {
    Print,
    Tui,
}

struct Sandbox {
    _dir: tempfile::TempDir,
    root: PathBuf,
    /// 有 managed 檔才設 `OMMD_MANAGED_SETTINGS_FILE`。
    managed: bool,
    /// 未設時不帶 `OMMD_MODEL`（模型只來自設定檔）。
    env_model: bool,
}

/// 一次執行的可觀察結果；一般模式與 safe mode 以此比對。
#[derive(Debug, PartialEq)]
struct Outcome {
    /// 模型要求的命令有沒有執行。
    executed: bool,
    /// 互動模式有沒有顯示核准詢問。
    asked: bool,
    /// 權限分類器請求數。
    classified: usize,
    /// 主對話請求的模型（第一個）。
    model: Option<String>,
    /// 主對話請求的工具名稱（第一個）；不含 `Skill`，safe mode 停用技能時會移除它（REQ-291）。
    tools: Vec<String>,
    code: Option<i32>,
}

struct Run {
    outcome: Outcome,
    /// `-p` 為 stderr，互動模式為整個畫面。
    text: String,
}

impl Sandbox {
    fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d174-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["home/.ommd", "proj/.claude", "mem"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        Self { _dir: dir, root, managed: false, env_model: true }
    }

    fn put(self, rel: &str, text: impl ToString) -> Self {
        std::fs::write(self.root.join(rel), text.to_string()).unwrap();
        self
    }

    fn managed(mut self, text: impl ToString) -> Self {
        self.managed = true;
        self.put("managed.json", text)
    }

    fn user(self, v: Value) -> Self {
        self.put("home/.ommd/settings.json", v)
    }

    fn project(self, v: Value) -> Self {
        self.put("proj/.claude/settings.json", v)
    }

    fn exists(&self, rel: &str) -> bool {
        self.root.join(rel).exists()
    }

    /// 建立 `rel` 標記檔的 shell 命令。
    fn touch(&self, rel: &str) -> String {
        format!("touch '{}'", self.root.join(rel).display())
    }

    fn command(&self, port: u16) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.root.join("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.root.join("home"))
            .env("OMMD_SESSIONS_DIR", self.root.join("sessions"))
            .env("OMMD_MEMORY_DIR", self.root.join("mem"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8");
        if self.managed {
            cmd.env("OMMD_MANAGED_SETTINGS_FILE", self.root.join("managed.json"));
        }
        if self.env_model {
            cmd.env("OMMD_MODEL", "stub");
        }
        cmd
    }

    fn run(&self, ui: Ui, safe: bool, args: &[&str]) -> Run {
        let _ = std::fs::remove_file(self.root.join("marker"));
        let (port, bodies) = start_stub(self.touch("marker"));
        let mut cmd = self.command(port);
        if safe {
            cmd.arg("--safe-mode");
        }
        cmd.args(args);
        let (code, text, asked) = match ui {
            Ui::Print => {
                let out = cmd.args(["-p", "go"]).stdin(Stdio::null()).output().expect("spawn ommd");
                (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), false)
            }
            Ui::Tui => {
                cmd.arg("--interactive").env("OMMD_TRUST_WORKSPACE", "1");
                let mut tui = Tui::spawn(cmd);
                let (code, asked) = tui.one_turn(&bodies);
                (code, tui.screen(), asked)
            }
        };
        let bodies = bodies.lock().unwrap();
        let is_classifier = |b: &&Value| b.to_string().contains(CLASSIFIER_MARK);
        let first = bodies.iter().find(|b| !is_classifier(b));
        let outcome = Outcome {
            executed: self.exists("marker"),
            asked,
            classified: bodies.iter().filter(is_classifier).count(),
            model: first.and_then(|b| b["model"].as_str().map(str::to_string)),
            tools: first
                .and_then(|b| b["tools"].as_array())
                .map(|t| t.iter().filter_map(|t| t["name"].as_str()).filter(|n| *n != "Skill").map(str::to_string).collect())
                .unwrap_or_default(),
            code,
        };
        Run { outcome, text }
    }

    /// 一般模式與 safe mode 各跑一次，結果必須相同；回傳 safe mode 的結果。
    fn same(&self, ui: Ui, args: &[&str]) -> Run {
        let normal = self.run(ui, false, args);
        let safe = self.run(ui, true, args);
        assert_eq!(normal.outcome, safe.outcome, "{ui:?}：一般模式（左）與 safe mode（右）不同\n{}\n----\n{}", normal.text, safe.text);
        safe
    }
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool, dump: impl Fn() -> String) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < STEP, "等不到：{what}\n{}", dump());
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// 在 PTY 上執行的互動 ommd。
struct Tui {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
    /// 讀取 PTY 輸出的執行緒；程式結束且輸出讀完後才結束。
    reader: std::thread::JoinHandle<()>,
}

impl Tui {
    fn spawn(mut cmd: Command) -> Self {
        let size = libc::winsize { ws_row: 40, ws_col: 120, ws_xpixel: 0, ws_ypixel: 0 };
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
        let (mut source, sink) = (master.try_clone().unwrap(), out.clone());
        let reader = std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = source.read(&mut buf) {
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
        Self { child: cmd.spawn().unwrap(), master, out, reader }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn exited(&mut self) -> Option<i32> {
        self.child.try_wait().unwrap().and_then(|s| s.code())
    }

    /// 送出一則訊息，直到詢問出現、工具結果送回模型，或程序結束。回傳 (結束碼, 是否詢問)。
    fn one_turn(&mut self, bodies: &Bodies) -> (Option<i32>, bool) {
        let out = self.out.clone();
        let screen = move || String::from_utf8_lossy(&out.lock().unwrap()).into_owned();
        wait_until("提示字元", || self.exited().is_some() || screen().contains("❯ "), &screen);
        if let Some(code) = self.exited() {
            wait_until("讀完結束前的輸出", || self.reader.is_finished(), &screen);
            return (Some(code), false);
        }
        self.master.write_all(b"go\r").unwrap();
        let answered = || bodies.lock().unwrap().iter().any(|b| b.to_string().contains("tool_result"));
        wait_until("詢問或工具結果", || screen().contains(ASK) || answered(), &screen);
        (None, screen().contains(ASK))
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn deny_touch() -> Value {
    json!({"permissions": {"deny": ["Bash(touch *)"]}})
}

fn pre_tool_hook(command: &str) -> Value {
    json!({"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": command}]}]}})
}

// ---------------------------------------------------------------------------
// AC-051-04：deny
// ---------------------------------------------------------------------------

/// 對照組：沒有限制時 bypassPermissions 會執行，證明以下「沒有執行」不是環境造成。
#[test]
fn control_bypass_executes_without_policy() {
    for ui in [Ui::Print, Ui::Tui] {
        let r = Sandbox::new().managed("{}").same(ui, &BYPASS);
        assert!(r.outcome.executed, "{ui:?}\n{}", r.text);
    }
}

#[test]
fn managed_deny_applies() {
    for ui in [Ui::Print, Ui::Tui] {
        let r = Sandbox::new().managed(deny_touch()).same(ui, &BYPASS);
        assert!(!r.outcome.executed, "{ui:?}\n{}", r.text);
    }
}

#[test]
fn user_deny_applies() {
    for ui in [Ui::Print, Ui::Tui] {
        let r = Sandbox::new().user(deny_touch()).same(ui, &BYPASS);
        assert!(!r.outcome.executed, "{ui:?}\n{}", r.text);
    }
}

#[test]
fn project_local_and_custom_deny_apply() {
    for file in ["proj/.claude/settings.json", "proj/.claude/settings.local.json", "proj/ommd.json"] {
        let r = Sandbox::new().put(file, deny_touch()).same(Ui::Print, &BYPASS);
        assert!(!r.outcome.executed, "{file}\n{}", r.text);
    }
    let s = Sandbox::new().put("custom.json", deny_touch());
    let custom = s.root.join("custom.json").display().to_string();
    let r = s.same(Ui::Print, &[BYPASS[0], BYPASS[1], "--settings", &custom]);
    assert!(!r.outcome.executed, "--settings\n{}", r.text);
}

#[test]
fn disallowed_tools_flag_applies() {
    let r = Sandbox::new().same(Ui::Print, &[BYPASS[0], BYPASS[1], "--disallowedTools", "Bash(touch *)"]);
    assert!(!r.outcome.executed, "{}", r.text);
}

// ---------------------------------------------------------------------------
// AC-051-05：allow、ask
// ---------------------------------------------------------------------------

/// 同時放行整個 Bash，確認擋下的是 ask 規則而不是預設詢問。
#[test]
fn user_ask_applies() {
    for ui in [Ui::Print, Ui::Tui] {
        let rules = json!({"permissions": {"allow": ["Bash"], "ask": ["Bash(touch *)"]}});
        let r = Sandbox::new().user(rules).same(ui, &[]);
        assert!(!r.outcome.executed, "{ui:?}\n{}", r.text);
        assert_eq!(r.outcome.asked, ui == Ui::Tui, "{ui:?} 應詢問\n{}", r.text);
    }
}

#[test]
fn user_allow_applies() {
    let r = Sandbox::new().user(json!({"permissions": {"allow": ["Bash(touch *)"]}})).same(Ui::Print, &[]);
    assert!(r.outcome.executed, "{}", r.text);
}

/// 專案層的 allow 依資料夾信任判定，safe mode 與一般模式相同（AC-051-05、D-114）。
#[test]
fn project_allow_depends_on_trust() {
    for v in [json!({"permissions": {"allow": ["Bash(touch *)"]}}), json!({"allowedTools": ["Bash(touch *)"]})] {
        for file in ["proj/.claude/settings.json", "proj/.claude/settings.local.json"] {
            let sb = Sandbox::new().put(file, &v);
            let r = sb.same(Ui::Print, &[]);
            assert!(!r.outcome.executed, "{file} {v}\n{}", r.text);
            assert!(r.text.contains("Ignoring 1 permissions.allow entry from "), "{file} {v}\n{}", r.text);
            let r = sb.same(Ui::Print, &["--trust-workspace"]);
            assert!(r.outcome.executed, "{file} {v}\n{}", r.text);
            assert!(!r.text.contains("Ignoring "), "{file} {v}\n{}", r.text);
        }
    }
}

// ---------------------------------------------------------------------------
// AC-051-06：模式閘門
// ---------------------------------------------------------------------------

#[test]
fn disable_bypass_gate_applies() {
    let gate = json!({"permissions": {"disableBypassPermissionsMode": "disable"}});
    for ui in [Ui::Print, Ui::Tui] {
        for s in [Sandbox::new().managed(&gate), Sandbox::new().user(gate.clone())] {
            let r = s.same(ui, &BYPASS);
            assert!(!r.outcome.executed, "{ui:?}\n{}", r.text);
            assert_eq!(r.outcome.asked, ui == Ui::Tui, "{ui:?} 應退回詢問\n{}", r.text);
        }
    }
}

#[test]
fn managed_disable_auto_gate_applies() {
    for ui in [Ui::Print, Ui::Tui] {
        let r = Sandbox::new().managed(json!({"disableAutoMode": "disable"})).same(ui, &["--permission-mode", "auto"]);
        assert!(!r.outcome.executed, "{ui:?}\n{}", r.text);
        assert_eq!(r.outcome.classified, 0, "{ui:?} 不得進入分類器\n{}", r.text);
        assert_eq!(r.outcome.asked, ui == Ui::Tui, "{ui:?} 應退回詢問\n{}", r.text);
    }
}

// ---------------------------------------------------------------------------
// AC-051-07：模型與 MCP 限制
// ---------------------------------------------------------------------------

#[test]
fn managed_denied_models_apply() {
    let args = ["--model", "blocked-model"];
    for ui in [Ui::Print, Ui::Tui] {
        let r = Sandbox::new().managed(json!({"deniedModels": ["blocked-model"]})).same(ui, &args);
        assert_eq!((r.outcome.code, &r.outcome.model), (Some(1), &None), "{ui:?}\n{}", r.text);
        assert!(r.text.contains("deniedModels"), "應因政策被拒：{ui:?}\n{}", r.text);
        let r = Sandbox::new().managed("{}").same(ui, &args);
        assert_eq!(r.outcome.model.as_deref(), Some("blocked-model"), "對照：沒有限制時可用 {ui:?}\n{}", r.text);
    }
}

#[test]
fn managed_denied_mcp_servers_apply() {
    for ui in [Ui::Print, Ui::Tui] {
        for safe in [false, true] {
            for denied in [false, true] {
                let policy = if denied { json!({"deniedMcpServers": [{"serverName": "bad"}]}) } else { json!({}) };
                let s = Sandbox::new().managed(policy);
                let server = json!({"mcpServers": {"bad": {"command": "/bin/sh", "args": ["-c", s.touch("server-ran")]}}});
                let s = s.put("mcp.json", server);
                let config = s.root.join("mcp.json").display().to_string();
                let r = s.run(ui, safe, &["--mcp-config", &config]);
                // safe mode 停用 MCP 伺服器屬 SA-334；此處只驗證限制在兩種模式都有效。
                assert_eq!(s.exists("server-ran"), !denied, "{ui:?} safe={safe} denied={denied}\n{}", r.text);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// AC-051-08：hooks 與狀態列
// ---------------------------------------------------------------------------

#[test]
fn managed_hooks_run_in_both_modes() {
    for ui in [Ui::Print, Ui::Tui] {
        for safe in [false, true] {
            let s = Sandbox::new();
            let (managed, user) = (pre_tool_hook(&s.touch("managed-hook")), pre_tool_hook(&s.touch("user-hook")));
            let s = s.managed(managed).user(user);
            let r = s.run(ui, safe, &BYPASS);
            assert!(s.exists("managed-hook"), "{ui:?} safe={safe}\n{}", r.text);
            assert!(!safe || !s.exists("user-hook"), "{ui:?}\n{}", r.text);
        }
    }
}

#[test]
fn managed_hook_can_block_in_both_modes() {
    let r = Sandbox::new().managed(pre_tool_hook("echo no >&2; exit 2")).same(Ui::Print, &BYPASS);
    assert!(!r.outcome.executed, "{}", r.text);
}

#[test]
fn user_and_project_hooks_are_disabled_in_safe_mode() {
    for file in ["home/.ommd/settings.json", "proj/.claude/settings.json", "proj/.claude/settings.local.json"] {
        for safe in [false, true] {
            let s = Sandbox::new();
            let hook = pre_tool_hook(&s.touch("hook"));
            let s = s.put(file, hook);
            let r = s.run(Ui::Print, safe, &BYPASS);
            assert!(r.outcome.executed, "{file}\n{}", r.text);
            assert_eq!(s.exists("hook"), !safe, "{file} safe={safe}\n{}", r.text);
        }
    }
}

#[test]
fn only_managed_status_line_runs_in_safe_mode() {
    let status = |cmd: String| json!({"statusLine": {"type": "command", "command": cmd}});
    let s = Sandbox::new();
    let v = status(s.touch("status"));
    let s = s.managed(v);
    let r = s.run(Ui::Tui, true, &BYPASS);
    wait_until("managed 狀態列執行", || s.exists("status"), || r.text.clone());

    let s = Sandbox::new();
    let v = status(s.touch("status"));
    let s = s.user(v);
    let r = s.run(Ui::Tui, true, &BYPASS);
    assert!(!s.exists("status"), "{}", r.text);
}

// ---------------------------------------------------------------------------
// AC-051-09：損毀
// ---------------------------------------------------------------------------

#[test]
fn broken_settings_file_fails_closed() {
    for ui in [Ui::Print, Ui::Tui] {
        let r = Sandbox::new().managed("{bad").same(ui, &BYPASS);
        assert!(!r.outcome.executed, "managed {ui:?}\n{}", r.text);
    }
    for file in ["home/.ommd/settings.json", "proj/.claude/settings.json"] {
        let r = Sandbox::new().put(file, "{bad").same(Ui::Print, &BYPASS);
        assert!(!r.outcome.executed, "{file}\n{}", r.text);
        assert_eq!(r.outcome.code, Some(0), "工作階段應正常結束：{file}\n{}", r.text);
        let named = file.split_once('/').unwrap().1;
        assert!(r.text.contains("fail-closed") && r.text.contains(named), "應指出檔案：{file}\n{}", r.text);
    }
}

// ---------------------------------------------------------------------------
// 一般設定（PM 裁決：照常保留）
// ---------------------------------------------------------------------------

#[test]
fn model_from_settings_file_is_used() {
    for file in ["home/.ommd/settings.json", "proj/.claude/settings.json", "managed.json"] {
        let mut s = Sandbox::new().put(file, json!({"model": "from-settings"}));
        s.env_model = false;
        s.managed = file == "managed.json";
        let r = s.same(Ui::Print, &BYPASS);
        assert_eq!((r.outcome.code, r.outcome.model.as_deref()), (Some(0), Some("from-settings")), "{file}\n{}", r.text);
    }
}

#[test]
fn default_mode_from_settings_is_used() {
    let r = Sandbox::new().user(json!({"permissions": {"defaultMode": "bypassPermissions"}})).same(Ui::Print, &[]);
    assert!(r.outcome.executed, "{}", r.text);
}

/// AC-051-17：一般模式清掉過期的工作階段檔（對照），safe mode 保留。
#[test]
fn safe_mode_keeps_expired_sessions() {
    for safe in [false, true] {
        let s = Sandbox::new().user(json!({"cleanupPeriodDays": 1}));
        std::fs::create_dir_all(s.root.join("sessions")).unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(30 * 86_400);
        let ts = old.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let record = json!({"id": "old-0001", "created_unix": ts, "last_used_unix": ts, "runs": 1, "pr": null,
                            "name": null, "cwd": "/", "task": null});
        let s = s.put("sessions/old-0001.json", record).put("sessions/old-0001.messages.jsonl", "t\n");
        for f in ["sessions/old-0001.json", "sessions/old-0001.messages.jsonl"] {
            File::options().write(true).open(s.root.join(f)).unwrap().set_modified(old).unwrap();
        }
        let r = s.run(Ui::Print, safe, &[]);
        assert_eq!(s.exists("sessions/old-0001.json"), safe, "safe={safe}\n{}", r.text);
        assert_eq!(s.exists("sessions/old-0001.messages.jsonl"), safe, "safe={safe}\n{}", r.text);
    }
}

/// 清理舊資料在 safe mode 不執行，所以該鍵的錯誤也不擋啟動（修正前即如此）。
#[test]
fn invalid_cleanup_period_does_not_block_safe_mode() {
    let s = Sandbox::new().user(json!({"cleanupPeriodDays": "bad"}));
    assert_eq!(s.run(Ui::Print, false, &BYPASS).outcome.code, Some(1), "對照：一般模式拒絕啟動");
    let r = s.run(Ui::Print, true, &BYPASS);
    assert_eq!(r.outcome.code, Some(0), "{}", r.text);
}

// ---------------------------------------------------------------------------
// AC-051-12、13：提示與沒有設定檔
// ---------------------------------------------------------------------------

#[test]
fn no_settings_behaves_like_normal_mode() {
    for args in [&[][..], &BYPASS[..]] {
        let r = Sandbox::new().same(Ui::Print, args);
        assert_eq!(r.outcome.executed, !args.is_empty(), "{}", r.text);
        assert_eq!(r.outcome.model.as_deref(), Some("stub"));
    }
}

#[test]
fn notice_describes_what_is_disabled_and_kept() {
    let plain = Sandbox::new().run(Ui::Print, true, &[]).text;
    let managed = Sandbox::new().managed("{}").run(Ui::Print, true, &[]).text;
    for text in [&plain, &managed] {
        for part in ["Safe mode:", "hooks", "plugins", "Still in effect:", "permission rules", "without --safe-mode"] {
            assert!(text.contains(part), "缺 {part:?}\n{text}");
        }
        assert!(!text.contains("factory defaults"), "{text}");
    }
    assert!(!plain.contains("Managed settings"), "{plain}");
    assert!(managed.contains("Managed settings") && managed.contains("managed.json"), "{managed}");
}

#[test]
fn json_stdout_stays_valid() {
    let s = Sandbox::new().managed("{}");
    let (port, _bodies) = start_stub(s.touch("marker"));
    let out = s.command(port).args(["--safe-mode", "-p", "go", "--output-format", "json"]).stdin(Stdio::null()).output().unwrap();
    serde_json::from_slice::<Value>(&out.stdout).unwrap_or_else(|e| panic!("{e}：{}", String::from_utf8_lossy(&out.stdout)));
}
