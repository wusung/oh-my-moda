//! REQ-409 整合測試：`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` 子行程環境清理。
//!
//! 驗證：
//! - `scrub::enabled()` 開關（`1`/`true` 啟用，`0`/未設不啟用）。
//! - `sensitive_command` 建立的第三方子行程，在 scrub 啟用時不繼承敏感變數，
//!   未設/`0` 時照常繼承（AC-409-01）。
//! - ommd 自身行程仍以原始環境呼叫模型（FR-409-03；`model_request_uses_original_env`）。
//!
//! 注意：scrub 僅掃本行程環境快照（`std::env::vars()`），不會移除經 `cmd.env()`
//! 明確設入 `Command` 的值；故此處經由本行程環境讓子行程繼承敏感變數，再
//! 驗證 `sensitive_command` 是否依開關清理。會改本行程環境的測試開頭寫
//! `crate::isolated::isolated!();` 以子行程重跑，避免多執行緒 env 競爭。

use oh_my_moda_config::env::scrub;
use oh_my_moda_config::env::subprocess::sensitive_command;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SCRUB: &str = "CLAUDE_CODE_SUBPROCESS_ENV_SCRUB";
const PROXY: &str = "http://127.0.0.1:9";

/// 關鍵變數（用於 Fixture）：三個應被清理、一個（MY_PLAIN）應保留。
const KEYS: [&str; 4] = ["NPM_TOKEN", "DB_PASSWORD", "ANTHROPIC_CUSTOM_HEADERS", "MY_PLAIN"];
const FAKE: &str = "inherited-fake";

struct Fixture {
    root: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let fx = Self {
            root: tempfile::tempdir().unwrap(),
        };
        std::fs::create_dir_all(fx.home().join(".claude")).unwrap();
        std::fs::create_dir_all(fx.work()).unwrap();
        std::fs::write(fx.script(), fx.probe_script()).unwrap();
        fx
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn work(&self) -> PathBuf {
        self.root.path().join("work")
    }

    fn script(&self) -> PathBuf {
        self.root.path().join("probe.sh")
    }

    fn result(&self) -> PathBuf {
        self.root.path().join("result")
    }

    fn command_line(&self) -> String {
        format!("sh '{}'", self.script().display())
    }

    /// 探測腳本：針對每個 KEY 輸出 `present KEY` / `absent KEY`，不輸出任何變數值。
    fn probe_script(&self) -> String {
        let out = self.result().display().to_string();
        let mut s = String::from("{\n");
        for key in KEYS {
            s += &format!(
                "[ -n \"${{{key}+x}}\" ] && [ -n \"${key}\" ] && echo 'present {key}' || echo 'absent {key}'\n"
            );
        }
        s += &format!("echo done > '{out}.tmp.'$$\nmv '{out}.tmp.'$$ '{out}'\n");
        s
    }

    /// 乾淨環境的 ommd，帶一般變數與假金鑰；`scrub_value` 為 `Some("1")` / `Some("0")` / `None`。
    fn ommd(&self, port: u16, keys: &[(String, String)], scrub_value: Option<&str>) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.env_clear()
            .current_dir(self.work())
            .env("PATH", std::env::var("PATH").unwrap())
            .env("HOME", self.home().display().to_string())
            .env("HTTPS_PROXY", PROXY.to_string())
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("NO_PROXY", "127.0.0.1")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_MEMORY_DIR", self.root.path().join("memory"))
            .env("OMMD_SESSIONS_DIR", self.root.path().join("sessions"))
            .env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::null());
        for (k, v) in keys {
            cmd.env(k, v);
        }
        if let Some(v) = scrub_value {
            cmd.env(SCRUB, v);
        }
        cmd
    }

    fn settings(&self, value: Value) {
        std::fs::write(self.home().join(".claude/settings.json"), value.to_string()).unwrap();
    }

    fn probe(&self) -> Probe {
        let text = std::fs::read_to_string(self.result()).expect("探測腳本沒有執行");
        assert!(text.ends_with("done\n"), "探測腳本沒有跑完：{text}");
        let pick = |prefix: &str| {
            text.lines()
                .filter_map(|l| l.strip_prefix(prefix))
                .map(String::from)
                .collect()
        };
        Probe {
            present: pick("present "),
            absent: pick("absent "),
        }
    }

    /// scrub 啟用時：NPM_TOKEN／DB_PASSWORD／ANTHROPIC_CUSTOM_HEADERS 清除，MY_PLAIN 保留。
    fn assert_scrubbed(&self) {
        let probe = self.probe();
        assert_eq!(
            probe.absent,
            ["NPM_TOKEN", "DB_PASSWORD", "ANTHROPIC_CUSTOM_HEADERS"],
            "敏感變數應被子行程清理"
        );
        assert_eq!(probe.present, ["MY_PLAIN"], "一般變數應保留在子行程");
    }

    /// scrub 未設／0 時：四個變數皆應出現在子行程。
    fn assert_not_scrubbed(&self) {
        let probe = self.probe();
        assert_eq!(probe.absent, Vec::<String>::new(), "未開啟時不應清理任何變數");
        assert_eq!(
            probe.present,
            ["NPM_TOKEN", "DB_PASSWORD", "ANTHROPIC_CUSTOM_HEADERS", "MY_PLAIN"],
            "未開啟時四個變數皆應保留"
        );
    }
}

struct Probe {
    present: Vec<String>,
    absent: Vec<String>,
}

fn fake(key: &str) -> String {
    format!("{FAKE}-{key}")
}

fn assert_success(out: &Output) {
    assert!(
        out.status.success(),
        "ommd 失敗：{:?}\nstdout: {}\nstderr: {}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 讀取一個 HTTP 請求的標頭（直到 `\r\n\r\n`，並確認內文已全部到達）。
fn read_head(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let n = stream.read(&mut tmp).unwrap_or(0);
        buf.extend_from_slice(&tmp[..n]);
        let all = String::from_utf8_lossy(&buf);
        let head = all.split("\r\n\r\n").next().unwrap_or("").to_string();
        let len: usize = head
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if n == 0 || (all.contains("\r\n\r\n") && buf.len() >= head.len() + 4 + len) {
            return head;
        }
    }
}

/// 本機 model stub：讀一個 HTTP 請求，回傳 script 下一個回覆；捕捉 x-api-key 做斷言用。
fn start_model(script: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let keys = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&keys);
    std::thread::spawn(move || {
        let mut script = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let head = read_head(&mut stream);
            let key = head
                .lines()
                .find_map(|l| l.strip_prefix("x-api-key: "))
                .map(|v| v.trim().to_string())
                .unwrap_or_default();
            seen.lock().unwrap().push(key);
            let body = script.next().unwrap_or_else(|| text("(script exhausted)"));
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
        }
    });
    (port, keys)
}

fn message(content: Value, stop_reason: &str) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [content], "stop_reason": stop_reason,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text(t: &str) -> String {
    message(json!({"type": "text", "text": t}), "end_turn")
}

fn tool_use(name: &str, input: Value) -> String {
    message(json!({"type": "tool_use", "id": "toolu_1", "name": name, "input": input}), "tool_use")
}

fn print_mode(cmd: &mut Command) -> &mut Command {
    cmd.args(["-p", "go", "--permission-mode", "dontAsk"])
}

// ---- 測試 ----

/// enabled() 開關：1／true 啟用，0 未啟用（單純函式，不碰 ommd 行程）。
#[test]
fn enabled_switch_matches_spec() {
    let previous = std::env::var(SCRUB).ok();
    unsafe { std::env::set_var(SCRUB, "1") };
    assert!(scrub::enabled(), "\"1\" 應啟用");
    unsafe { std::env::set_var(SCRUB, "true") };
    assert!(scrub::enabled(), "\"true\" 應啟用");
    unsafe { std::env::set_var(SCRUB, "0") };
    assert!(!scrub::enabled(), "\"0\" 不應啟用");
    unsafe { std::env::remove_var(SCRUB) };
    assert!(!scrub::enabled(), "未設不應啟用");
    if let Some(v) = previous.as_deref() {
        unsafe { std::env::set_var(SCRUB, v) };
    }
}

/// AC-409-01：第三方子行程繼承本行程環境中的敏感變數時，scrub 啟用應移除它們，
/// 未設/`0` 時照常繼承；非敏感變數（MY_PLAIN）始終保留。
#[test]
fn bash_env_scrub_matches_scrub_switch() {
    crate::isolated::isolated!();
    unsafe {
        std::env::set_var("NPM_TOKEN", "secret-token");
        std::env::set_var("DB_PASSWORD", "secret-pw");
        std::env::set_var("ANTHROPIC_CUSTOM_HEADERS", "x: h");
        std::env::set_var("MY_PLAIN", "keep-me");
    }

    /// 讓 sensitive_command 建立的子行程印出繼承的 env（分號分隔）。
    fn child_env() -> String {
        let out = sensitive_command("sh")
            .arg("-c")
            .arg("printf 'NPM=%s;DB=%s;ACH=%s;PLAIN=%s' \"$NPM_TOKEN\" \"$DB_PASSWORD\" \"$ANTHROPIC_CUSTOM_HEADERS\" \"$MY_PLAIN\"")
            .output()
            .expect("sh 執行失敗");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    // scrub 未設：全部保留。
    unsafe { std::env::remove_var(SCRUB) };
    let out = child_env();
    assert!(out.contains("NPM=secret-token"), "未設時 NPM_TOKEN 應繼承：{out}");
    assert!(out.contains("DB=secret-pw"), "未設時 DB_PASSWORD 應繼承：{out}");
    assert!(out.contains("ACH=x: h"), "未設時 ANTHROPIC_CUSTOM_HEADERS 應繼承：{out}");
    assert!(out.contains("PLAIN=keep-me"), "未設時 MY_PLAIN 應保留：{out}");

    // scrub=0：全部保留。
    unsafe { std::env::set_var(SCRUB, "0") };
    let out = child_env();
    assert!(out.contains("NPM=secret-token"), "scrub=0 時 NPM_TOKEN 應繼承：{out}");
    assert!(out.contains("DB=secret-pw"), "scrub=0 時 DB_PASSWORD 應繼承：{out}");
    assert!(out.contains("ACH=x: h"), "scrub=0 時 ANTHROPIC_CUSTOM_HEADERS 應繼承：{out}");
    assert!(out.contains("PLAIN=keep-me"), "scrub=0 時 MY_PLAIN 應保留：{out}");

    // scrub=1：敏感變數移除，MY_PLAIN 保留。
    unsafe { std::env::set_var(SCRUB, "1") };
    let out = child_env();
    assert!(!out.contains("NPM=secret-token"), "scrub 啟用時 NPM_TOKEN 應被移除：{out}");
    assert!(!out.contains("DB=secret-pw"), "scrub 啟用時 DB_PASSWORD 應被移除：{out}");
    assert!(!out.contains("ACH=x: h"), "scrub 啟用時 ANTHROPIC_CUSTOM_HEADERS 應被移除：{out}");
    assert!(out.contains("PLAIN=keep-me"), "scrub 啟用時 MY_PLAIN 應保留：{out}");

    unsafe {
        std::env::remove_var(SCRUB);
        std::env::remove_var("NPM_TOKEN");
        std::env::remove_var("DB_PASSWORD");
        std::env::remove_var("ANTHROPIC_CUSTOM_HEADERS");
        std::env::remove_var("MY_PLAIN");
    }
}

/// ommd 自身行程仍以原始環境呼叫模型（本行程環境不被 scrub 動到，假端點收到原始金鑰）。
#[test]
fn model_request_uses_original_env() {
    let fx = Fixture::new();
    let (port, sent) = start_model(vec![text("ok")]);
    assert_success(&print_mode(&mut fx.ommd(port, &[("OMMD_API_KEY".to_string(), fake("OMMD_API_KEY"))], Some("1"))).output().unwrap());
    let sent = sent.lock().unwrap();
    assert!(!sent.is_empty() && sent.iter().all(|k| *k == fake("OMMD_API_KEY")), "模型請求應帶原始 OMMD_API_KEY");
}
