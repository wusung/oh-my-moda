//! SA-127（REQ-118）端到端驗收：設定檔中無法載入的 hook 逐一警告，不影響其他 hook。
//!
//! 假端點依序回覆「呼叫 Bash 建立標記檔」與結尾文字；標記檔是否存在＝Bash 是否執行。
//! HOME 與專案都是 tempdir，只用假 token。
#![cfg(unix)]

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
#[path = "common/pty.rs"]
mod pty;

const DEADLINE: Duration = Duration::from_secs(20);
const MARK: &str = "SA127-MARK";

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

/// 第 `i` 個模型請求的回覆：第一個呼叫 Bash 建立標記檔，之後都是文字。
fn reply(i: usize, marker: &Path) -> String {
    let (content, stop) = if i == 0 {
        let input = json!({"command": format!("touch {}", marker.display())});
        (json!([{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": input}]), "tool_use")
    } else {
        (json!([{"type": "text", "text": format!("reply-{i}")}]), "end_turn")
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
    code: Option<i32>,
    success: bool,
    stderr: String,
    /// Bash 是否執行（標記檔是否存在）。
    ran: bool,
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

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        let home = self.path("home");
        cmd.current_dir(self.path("work"))
            .env("HOME", &home)
            .env("OMMD_SESSIONS_DIR", home.join("sessions"))
            .env("OMMD_MEMORY_DIR", home.join("memory"))
            .env("OMMD_INTERRUPT_DIR", home.join("interrupts"))
            .env("OMMD_TMPDIR", self.path("tmp"))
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

    /// `ommd -p go <args>`，`vars` 為額外環境變數（例如 `OMMD_MANAGED_SETTINGS_FILE`）。
    fn print(&self, vars: &[(&str, &str)], args: &[&str]) -> Run {
        let mut cmd = self.command();
        for (k, v) in vars {
            cmd.env(k, v);
        }
        let out = cmd.args(["-p", "go"]).args(args).output().unwrap();
        Run {
            code: out.status.code(),
            success: out.status.success(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            ran: self.path("marker").exists(),
        }
    }

    /// 互動模式：依序送出訊息並等到對應的字串出現，回傳所有輸出。
    fn interactive(&self, args: &[&str], turns: &[(&str, &str)]) -> String {
        let (mut master, slave) = pty::open(None);
        let mut cmd = self.command();
        cmd.args(["-p", "go"]).args(args);
        let child = pty::spawn(cmd, &slave);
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
            screen().contains(what)
        };
        wait("❯ ");
        for (input, needle) in turns {
            master.write_all(format!("{input}\n").as_bytes()).unwrap();
            assert!(wait(needle), "等不到預期的畫面：{}", screen());
        }
        drop(child);
        screen()
    }
}

/// managed 設定：`UserPromptSubmit` 兩個 hook，一個正常 touch 標記，一個 `"command": 5`。
fn managed_two_hooks(mark: &Path) -> Value {
    json!({"hooks": {"UserPromptSubmit": [
        {"hooks": [{"command": format!("touch {}", mark.display())}]},
        {"hooks": [{"command": 5}]}
    ]}})
}

/// 正常的 Stop hook：touch 標記。
fn stop_touch(mark: &Path) -> Value {
    json!({"hooks": {"Stop": [{"hooks": [{"command": format!("touch {}", mark.display())}]}]}})
}

/// `command` 是數字的 PreToolUse hook（會導致 fail-closed）。
fn pre_tool_bad_command(mark: &Path) -> Value {
    json!({"hooks": {"PreToolUse": [{"hooks": [{"command": 5}]}]}})
}

/// managed 有 permissions 與壞掉的 PreToolUse hook。
fn managed_permissions_bad_hook(mark: &Path) -> Value {
    json!({
        "permissions": {"allow": ["Bash(touch *)"]},
        "hooks": {"PreToolUse": [{"hooks": [{"command": 5}]}]}
    })
}

/// 正常的 user PreToolUse hook：touch 標記。
fn pre_tool_good(mark: &Path) -> Value {
    json!({"hooks": {"PreToolUse": [{"hooks": [{"command": format!("touch {}", mark.display())}]}]}})
}

/// managed Stop hook 為指定命令（錯誤時路徑不存在）。
fn managed_stop_bad(command: &str) -> Value {
    json!({"hooks": {"Stop": [{"hooks": [{"command": command}]}]}})
}

/// 可執行的真實檔案。
fn real_executable(dir: &Path) -> PathBuf {
    let exe = dir.join("sa127-real.sh");
    std::fs::write(&exe, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&exe, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    exe
}

/// managed 的 UserPromptSubmit 有一個壞掉的 hook，另一個正常 hook 仍執行。
#[test]
fn a_broken_managed_hook_does_not_stop_the_others() {
    let env = Env::new();
    let mark = env.path("mark");
    let managed = env.put("managed.json", &managed_two_hooks(&mark));
    let run = env.print(&[("OMMD_MANAGED_SETTINGS_FILE", &managed)], &[]);
    assert!(run.success, "{}", run.stderr);
    assert!(run.ran, "正常的 hook 應執行：{}", run.stderr);
    assert!(mark.exists(), "正常的 hook 應建立標記檔：{}", run.stderr);
    let count = run.stderr.lines().filter(|l| l.contains("managed settings")).count();
    assert_eq!(count, 1, "應恰有一行 managed settings 警告：{}", run.stderr);
    assert!(run.stderr.contains(&managed), "{}", run.stderr);
    assert!(run.stderr.contains("hooks.UserPromptSubmit.0.hooks.1.command"), "{}", run.stderr);
    assert!(run.stderr.contains("必須是字串"), "{}", run.stderr);
}

/// 沒寫 `command`、事件的值是字串、群組不是物件三種，各自的位置與原因；
/// 同檔另一個事件的正常 hook 照常執行。
#[test]
fn each_kind_of_error_is_reported_with_its_place() {
    let env = Env::new();
    let mark = env.path("mark");
    let settings = json!({
        "hooks": {
            "PreToolUse": [{"hooks": [{"type": "command"}]}],
            "UserPromptSubmit": "x",
            "PostToolUse": [{"hooks": 5}],
            "Stop": [{"hooks": [{"command": format!("touch {}", mark.display())}]}]
        }
    });
    let user = env.user(&settings);
    let run = env.print(&[], &[]);
    assert!(run.success, "{}", run.stderr);
    assert!(run.ran, "Stop 的正常 hook 應執行：{}", run.stderr);
    assert!(mark.exists(), "Stop 的正常 hook 應建立標記檔：{}", run.stderr);
    assert!(run.stderr.contains("hooks.PreToolUse.0.hooks.0.command"), "{}", run.stderr);
    assert!(run.stderr.contains("缺少這個欄位"), "{}", run.stderr);
    assert!(run.stderr.contains("hooks.UserPromptSubmit：必須是陣列"), "{}", run.stderr);
    assert!(run.stderr.contains("hooks.PostToolUse.0：必須是物件"), "{}", run.stderr);
}

/// managed 的 Stop hook 為不存在的絕對路徑 → stderr 含 `找不到執行檔` 與檔案路徑，
/// 不含命令與參數；改成可執行的真實檔案 → 沒有這行。
#[test]
fn a_missing_program_is_reported_at_startup() {
    let env = Env::new();
    let managed = env.put("managed.json", &managed_stop_bad("/no/such/SENTINEL-127 ARG-127"));
    let run = env.print(&[("OMMD_MANAGED_SETTINGS_FILE", &managed)], &[]);
    assert!(run.success, "{}", run.stderr);
    assert!(run.stderr.contains("找不到執行檔"), "{}", run.stderr);
    assert!(run.stderr.contains(&managed), "{}", run.stderr);
    assert!(!run.stderr.contains("SENTINEL-127"), "{}", run.stderr);
    assert!(!run.stderr.contains("ARG-127"), "{}", run.stderr);

    // 對照：可執行的真實檔案，沒有這行。
    let env = Env::new();
    let exe = real_executable(env.path("bin"));
    let managed = env.put("managed.json", &managed_stop_bad(&exe.to_string_lossy()));
    let run = env.print(&[("OMMD_MANAGED_SETTINGS_FILE", &managed)], &[]);
    assert!(run.success, "{}", run.stderr);
    assert!(!run.stderr.contains("找不到執行檔"), "{}", run.stderr);
}

/// user 設定有同樣的錯 → 警告含 user 檔路徑，不含 `managed settings`。
#[test]
fn the_user_layer_is_not_called_managed() {
    let env = Env::new();
    let settings = json!({"hooks": {"PreToolUse": [{"hooks": [{"command": 5}]}]}});
    let user = env.user(&settings);
    let run = env.print(&[], &[]);
    assert!(run.success, "{}", run.stderr);
    assert!(run.stderr.contains(&user), "{}", run.stderr);
    assert!(run.stderr.contains("必須是字串"), "{}", run.stderr);
    assert!(!run.stderr.contains("managed settings"), "{}", run.stderr);
}

/// 互動模式中警告只顯示一次。
#[test]
fn the_interactive_mode_shows_it_once() {
    let env = Env::new();
    let settings = json!({"hooks": {"PreToolUse": [{"hooks": [{"command": 5}]}]}});
    env.user(&settings);
    let screen = env.interactive(&[], &[("go", "reply-1"), ("again", "reply-2"), ("more", "reply-3")]);
    let count = screen.lines().filter(|l| l.contains("必須是字串")).count();
    assert_eq!(count, 1, "互動模式警告只顯示一次：{}", screen);
}

/// managed 有 permissions 與 `command` 是數字的 PreToolUse hook → Bash 不執行，stderr 有 fail-closed。
/// 對照：把那個 hook 移到 Stop → 有執行。
#[test]
fn a_lost_pre_tool_use_hook_drops_the_permissions_of_that_file() {
    let env = Env::new();
    let mark = env.path("mark");
    let managed = env.put("managed.json", &managed_permissions_bad_hook(&mark));
    let run = env.print(&[("OMMD_MANAGED_SETTINGS_FILE", &managed)], &[]);
    assert!(run.success, "{}", run.stderr);
    assert!(!run.ran, "fail-closed 不得執行 Bash：{}", run.stderr);
    assert!(!mark.exists(), "fail-closed 不得建立標記檔：{}", run.stderr);
    assert!(run.stderr.contains("fail-closed"), "{}", run.stderr);

    // 對照：壞掉的 hook 移到 Stop，permissions 保留，Bash 執行。
    let env = Env::new();
    let mark = env.path("mark");
    let managed = env.put("managed.json", &json!({
        "permissions": {"allow": ["Bash(touch *)"]},
        "hooks": {"Stop": [{"hooks": [{"command": 5}]}]}
    }));
    let run = env.print(&[("OMMD_MANAGED_SETTINGS_FILE", &managed)], &[]);
    assert!(run.success, "{}", run.stderr);
    assert!(run.ran, "Stop 的錯誤不影響 permissions，Bash 應執行：{}", run.stderr);
    assert!(mark.exists(), "Bash 應建立標記檔：{}", run.stderr);
}
