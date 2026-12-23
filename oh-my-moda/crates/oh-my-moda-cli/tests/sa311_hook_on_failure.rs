//! SA-311（REQ-145）端到端驗收：PreToolUse hook 的 `onFailure`。
//!
//! 假端點依序回覆「呼叫 Bash 建立標記檔」與結尾文字；標記檔是否存在＝Bash 是否執行。
//! HOME 與專案都是 tempdir，只用假 token。
#![cfg(unix)]

use serde_json::{Value, json};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(20);
const AUTO: &[&str] = &["--permission-prompts", "auto"];

/// 讀完一個請求；非 POST 回 `None`。
fn read_post(stream: &mut TcpStream) -> Option<Value> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post").then(|| serde_json::from_slice(&buf[end + 4..]).unwrap_or_default());
        }
    }
}

/// 第 `i` 個模型請求的回覆：第一個呼叫 Bash，之後都是文字。
fn reply(i: usize, marker: &Path) -> String {
    let (content, stop) = if i == 0 {
        let input = json!({"command": format!("touch {}", marker.display())});
        (json!([{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": input}]), "tool_use")
    } else {
        (json!([{"type": "text", "text": "all-done"}]), "end_turn")
    };
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string()
}

struct Env {
    root: tempfile::TempDir,
    port: u16,
    requests: Arc<Mutex<Vec<Value>>>,
}

struct Run {
    /// Bash 是否執行。
    ran: bool,
    success: bool,
    stderr: String,
    requests: Vec<Value>,
}

impl Run {
    /// 回給模型的 (tool_result 文字, is_error)。
    fn tool_result(&self) -> (String, bool) {
        let messages = self.requests[1]["messages"].as_array().unwrap();
        let block = messages
            .iter()
            .filter_map(|m| m["content"].as_array())
            .flatten()
            .find(|b| b["type"] == "tool_result")
            .expect("第二個請求要有 tool_result");
        let text = match &block["content"] {
            Value::String(s) => s.clone(),
            Value::Array(parts) => parts.iter().filter_map(|p| p["text"].as_str()).collect(),
            other => panic!("tool_result 內容格式不符：{other}"),
        };
        (text, block["is_error"] == true)
    }
}

impl Env {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["home/.claude", "work/.claude"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (log, marker) = (Arc::clone(&requests), root.path().join("marker"));
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let Some(body) = read_post(&mut stream) else {
                    let _ = stream.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                    continue;
                };
                let i = {
                    let mut log = log.lock().unwrap();
                    log.push(body);
                    log.len() - 1
                };
                let body = reply(i, &marker);
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        Self { root, port, requests }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.path().join(rel)
    }

    fn user(self, settings: Value) -> Self {
        std::fs::write(self.path("home/.claude/settings.json"), settings.to_string()).unwrap();
        self
    }

    fn project(self, settings: Value) -> Self {
        std::fs::write(self.path("work/.claude/settings.json"), settings.to_string()).unwrap();
        self
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        let home = self.path("home");
        cmd.current_dir(self.path("work"))
            .env("HOME", &home)
            .env("OMMD_SESSIONS_DIR", home.join("sessions"))
            .env("OMMD_MEMORY_DIR", home.join("memory"))
            .env("OMMD_INTERRUPT_DIR", home.join("interrupts"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "mock")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1")
            .env_remove("OMMD_API_KEY")
            .env_remove("MODA_API_KEY")
            .env_remove("OMMD_SETTINGS_FILE")
            .env_remove("OMMD_MANAGED_SETTINGS_FILE")
            .env_remove("OMMD_SETTING_SOURCES")
            .stdin(Stdio::null());
        cmd
    }

    fn print(&self, args: &[&str]) -> Run {
        let out = self.command().args(["-p", "go"]).args(args).output().unwrap();
        Run {
            ran: self.path("marker").exists(),
            success: out.status.success(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            requests: self.requests.lock().unwrap().clone(),
        }
    }
}

/// 單一 PreToolUse hook；`extra` 併入 handler。
fn pre_tool(command: &str, extra: Value) -> Value {
    json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [handler(command, extra)]}]}})
}

fn handler(command: &str, extra: Value) -> Value {
    let mut hook = json!({"type": "command", "command": command});
    hook.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    hook
}

fn blocked_line(command: &str, what: &str) -> String {
    format!("PreToolUse:Bash hook error: [{command}]: {what}; blocking because onFailure is \"block\"")
}

const MAYBE: &str =
    r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"maybe"}}'"#;

/// AC-145-01～04：各種失敗在 `"block"` 時都阻擋，tool_result 為 is_error，ommd 仍 exit 0。
#[test]
fn block_denies_every_kind_of_failure() {
    let cases = [
        ("echo E1-stderr >&2; exit 1", json!({}), "failed", "\nE1-stderr"),
        ("sleep 5", json!({"timeout": 1}), "timed out", ""),
        ("/nonexistent/sa311.sh", json!({}), "failed", "not found"),
        (MAYBE, json!({}), "failed", "permissionDecision"),
    ];
    for (command, mut extra, what, detail) in cases {
        extra["onFailure"] = json!("block");
        let run = Env::new().user(pre_tool(command, extra)).print(AUTO);
        assert!(!run.ran, "{command}: Bash 不得執行");
        assert!(run.success, "{command}: {}", run.stderr);
        let (text, is_error) = run.tool_result();
        assert!(is_error, "{command}");
        assert_eq!(text.lines().next().unwrap(), blocked_line(command, what));
        assert!(text.contains(detail), "{text}");
        assert!(!text.contains("hook failed with exit code"), "{text}");
    }
}

/// AC-145-04 對照組：exit 0 的純文字不是失敗。
#[test]
fn plain_text_stdout_is_not_a_failure() {
    let run = Env::new().user(pre_tool("echo '{not json'", json!({"onFailure": "block"}))).print(AUTO);
    assert!(run.ran, "{}", run.stderr);
}

/// AC-145-05：exit 2 是決策，`"continue"` 不影響。
#[test]
fn exit_2_blocks_even_with_continue() {
    let run = Env::new().user(pre_tool("echo no >&2; exit 2", json!({"onFailure": "continue"}))).print(AUTO);
    assert!(!run.ran);
    assert!(run.tool_result().1);
}

/// AC-145-06（`-p`）：未設或 `"continue"` 時放行，stderr 與模型請求都沒有失敗內容。
#[test]
fn unset_or_continue_lets_the_tool_run_silently() {
    let failures = [
        ("echo SA311-LEAK >&2; exit 1", json!({})),
        ("echo SA311-LEAK >&2; sleep 5", json!({"timeout": 1})),
        ("/nonexistent/SA311-LEAK.sh", json!({})),
    ];
    for (command, extra) in failures {
        for on_failure in [None, Some("continue")] {
            let mut extra = extra.clone();
            if let Some(value) = on_failure {
                extra["onFailure"] = json!(value);
            }
            let run = Env::new().user(pre_tool(command, extra)).print(AUTO);
            assert!(run.ran, "{command} {on_failure:?}: {}", run.stderr);
            assert!(!run.stderr.contains("SA311-LEAK") && !run.stderr.contains("hook failed"), "{}", run.stderr);
            assert!(!run.requests[1].to_string().contains("SA311-LEAK"), "{command}");
        }
    }
}

/// AC-145-07：matcher 群組層的 `onFailure` 不起作用。
#[test]
fn matcher_level_field_is_ignored() {
    let mut settings = pre_tool("exit 1", json!({}));
    settings["hooks"]["PreToolUse"][0]["onFailure"] = json!("block");
    let run = Env::new().user(settings).print(AUTO);
    assert!(run.ran, "{}", run.stderr);
}

/// 依序執行：前一個失敗放行、後一個失敗阻擋，訊息是後一個的。
#[test]
fn later_blocking_failure_wins_over_earlier_continue() {
    let hooks = [
        handler("echo FIRST >&2; exit 1", json!({})),
        handler("echo SECOND >&2; exit 3", json!({"onFailure": "block"})),
    ];
    let run = Env::new().user(json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": hooks}]}})).print(AUTO);
    assert!(!run.ran);
    let (text, _) = run.tool_result();
    assert_eq!(text, format!("{}\nSECOND", blocked_line("echo SECOND >&2; exit 3", "failed")));
}

/// AC-145-08：非法值 → 警告、hook 不執行、同檔 `permissions.allow` 不生效。
#[test]
fn invalid_value_drops_hook_and_same_file_allow() {
    let settings = |env: &Env, on_failure: &str| {
        let mut s = pre_tool(&format!("touch {}", env.path("hook-ran").display()), json!({"onFailure": on_failure}));
        s["permissions"] = json!({"allow": ["Bash"]});
        s
    };
    let env = Env::new();
    let value = settings(&env, "continue");
    let env = env.user(value);
    let run = env.print(&[]);
    assert!(run.ran && env.path("hook-ran").exists(), "對照組：合法值時 allow 與 hook 都有效；{}", run.stderr);

    let env = Env::new();
    let value = settings(&env, "SECRET-VALUE");
    let env = env.user(value);
    let run = env.print(&[]);
    assert!(!run.ran, "同檔 allow 不得生效");
    assert!(!env.path("hook-ran").exists(), "非法 hook 不得執行");
    assert!(run.stderr.contains(r#""continue"|"block""#), "{}", run.stderr);
    assert!(run.stderr.contains("hooks.PreToolUse.0.hooks.0.onFailure"), "{}", run.stderr);
    assert!(run.stderr.contains("home/.claude/settings.json"), "{}", run.stderr);
    assert!(!run.stderr.contains("SECRET-VALUE"), "{}", run.stderr);
}

/// 非法值時同檔 `deny` 不得變成放行，即使要求自動核准或略過權限。
#[test]
fn invalid_value_never_turns_same_file_deny_into_allow() {
    for args in [AUTO, &["--permission-mode", "bypassPermissions"]] {
        let mut settings = pre_tool("exit 0", json!({"onFailure": 1}));
        settings["permissions"] = json!({"deny": ["Bash(touch *)"]});
        let run = Env::new().user(settings).print(args);
        assert!(!run.ran, "{args:?}: {}", run.stderr);
    }
}

/// 非法值只影響所在檔案：其他檔的 `permissions` 與 hook 照常生效。
#[test]
fn invalid_value_leaves_other_files_alone() {
    let env = Env::new();
    let hook = format!("touch {}", env.path("hook-ran").display());
    let mut user = pre_tool(&hook, json!({}));
    user["permissions"] = json!({"allow": ["Bash"]});
    let env = env.user(user).project(pre_tool("exit 2", json!({"onFailure": "fail"})));
    let run = env.print(&[]);
    assert!(run.ran, "{}", run.stderr);
    assert!(env.path("hook-ran").exists(), "使用者層的 hook 要執行");
    assert!(run.stderr.contains("work") || run.stderr.contains(".claude/settings.json"), "{}", run.stderr);
}

/// AC-145-09：Stop hook 失敗不受 `"block"` 影響。
#[test]
fn stop_hook_failure_ignores_block() {
    let stop = json!([{"hooks": [handler("echo S >&2; exit 1", json!({"onFailure": "block"}))]}]);
    let run = Env::new().user(json!({"hooks": {"Stop": stop}})).print(AUTO);
    assert!(run.success, "{}", run.stderr);
    assert_eq!(run.requests.len(), 2, "不得多送模型請求");
    assert!(run.stderr.contains("warning: Stop hook failed"), "{}", run.stderr);
}

/// 在 pty 執行互動模式，送一則訊息，等到 `needle` 出現後回傳畫面。
fn interactive_until(env: &Env, needle: &str) -> String {
    let (mut master, mut slave) = (0, 0);
    // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
    let (mut master, slave) = unsafe {
        let null = std::ptr::null_mut::<libc::c_void>();
        assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
        libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
        (File::from_raw_fd(master), File::from_raw_fd(slave))
    };
    let io = || Stdio::from(slave.try_clone().unwrap());
    let mut cmd = env.command();
    cmd.args(AUTO).stdin(io()).stdout(io()).stderr(io());
    // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().unwrap();
    let out = Arc::new(Mutex::new(Vec::new()));
    let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            sink.lock().unwrap().extend_from_slice(&buf[..n]);
        }
    });
    let screen = || String::from_utf8_lossy(&out.lock().unwrap()).into_owned();
    let wait = |what: &str| {
        let start = Instant::now();
        while !screen().contains(what) && start.elapsed() < DEADLINE {
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    wait("❯ ");
    master.write_all(b"go\n").unwrap();
    wait(needle);
    let _ = child.kill();
    let _ = child.wait();
    screen()
}

/// AC-145-06（互動模式）：放行時顯示失敗提示；`"block"` 時顯示阻擋訊息。
#[test]
fn interactive_shows_failure_notice() {
    let env = Env::new().user(pre_tool("echo NOTE >&2; exit 1", json!({})));
    let screen = interactive_until(&env, "all-done");
    assert!(screen.contains("PreToolUse:Bash hook failed") && screen.contains("NOTE"), "{screen}");
    assert!(env.path("marker").exists(), "{screen}");

    let env = Env::new().user(pre_tool("exit 1", json!({"onFailure": "block"})));
    let screen = interactive_until(&env, "all-done");
    assert!(screen.contains("PreToolUse:Bash hook error: [exit 1]: failed"), "{screen}");
    assert!(!env.path("marker").exists(), "{screen}");
}
