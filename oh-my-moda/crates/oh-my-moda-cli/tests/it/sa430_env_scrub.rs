//! REQ-409 整合測試：`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` 子行程環境清理。
//!
//! 所有驗證皆走 `ommd -p` 實際行程＋本機 model stub（Bash 子行程經由
//! `sandbox::shell_command` → `scrub::apply`），不直接呼叫 `sensitive_command`。
//! 每項皆有只差一個條件的對照（scrub 1 vs 0/未設）。
//!
//! 注意：scrub 僅掃本行程環境快照（`std::env::vars()`）；此處經由本行程環境
//! 讓子行程繼承敏感變數，再驗證 `ommd` 啟動的 Bash 是否依開關清理。

use oh_my_moda_config::env::scrub;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SCRUB: &str = "CLAUDE_CODE_SUBPROCESS_ENV_SCRUB";

/// Bash 印出四個關鍵變數的命令（標籤即變數名，方便斷言）。
const ENV_CMD: &str = "printf 'NPM_TOKEN=%s;DB_PASSWORD=%s;ANTHROPIC_CUSTOM_HEADERS=%s;MY_PLAIN=%s' \"$NPM_TOKEN\" \"$DB_PASSWORD\" \"$ANTHROPIC_CUSTOM_HEADERS\" \"$MY_PLAIN\"";
/// OMMD 別名版：標籤即變數名。
const OMMD_ENV_CMD: &str = "printf 'OMMD_NPM_TOKEN=%s;OMMD_MY_PLAIN=%s' \"$OMMD_NPM_TOKEN\" \"$OMMD_MY_PLAIN\"";
const SENSITIVE: [&str; 3] = ["NPM_TOKEN", "DB_PASSWORD", "ANTHROPIC_CUSTOM_HEADERS"];
const ALL_KEYS: [&str; 4] = ["NPM_TOKEN", "DB_PASSWORD", "ANTHROPIC_CUSTOM_HEADERS", "MY_PLAIN"];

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

/// 在 `haystack` 尋找 `needle` 首次出現的位元組位置（比照 boot2_tool_loop）。
fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// 本機 model stub：依序回覆 `responses`（完整訊息 JSON 字串）；每個非 GET
/// 請求的內文皆記錄到 `requests`，供斷言工具結果內容。`GET /v1/models`
/// 回 404 且不佔用 script 回覆（比照 boot2_tool_loop）。
fn start_scripted_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    let mut responses = responses.into_iter();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            let mut content_length: Option<usize> = None;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if content_length.is_none() {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&buf[..pos]);
                                for line in headers.lines() {
                                    let lower = line.to_ascii_lowercase();
                                    if let Some(v) = lower.strip_prefix("content-length:") {
                                        content_length = v.trim().parse::<usize>().ok();
                                    }
                                }
                                if content_length.is_none() {
                                    content_length = Some(0);
                                }
                            }
                        }
                        if let Some(cl) = content_length {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                if buf.len() >= pos + 4 + cl {
                                    break;
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            let is_get = String::from_utf8_lossy(&buf).lines().next().map_or(false, |l| l.starts_with("GET "));
            if is_get {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let all = String::from_utf8_lossy(&buf);
            let body = all.split("\r\n\r\n").nth(1).unwrap_or("").trim().to_string();
            reqs.lock().unwrap().push(body);
            let resp_body = responses.next().unwrap_or_else(|| {
                r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"(script exhausted)"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#.to_string()
            });
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                resp_body.len(),
                resp_body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, requests)
}

fn bash_tool_use(command: &str) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {"command": command}}],
        "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn final_text(t: &str) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "text", "text": t}], "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

/// 建立 `--print` ommd 行程（stdin null、stdout/stderr 捕捉）。
fn ommd_print(home: &std::path::Path, memory: &std::path::Path, port: u16, scrub_value: &str) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.env_clear()
        .env("PATH", std::env::var("PATH").unwrap())
        .env("HOME", home)
        .env("OMMD_MEMORY_DIR", memory)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "moda")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env(SCRUB, scrub_value)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args(["--print", "執行 env 指令並回報", "--permission-prompts", "auto"]);
    cmd
}

/// 第二個模型請求（requests[1]）攜帶 Bash 的 tool_result；斷言其中的 stdout 內容。
fn tool_result_body(reqs: &[String]) -> String {
    reqs.get(1).cloned().unwrap_or_default()
}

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

/// ommd 自身行程仍以原始環境呼叫模型（本行程環境不被 scrub 動到，假端點收到原始金鑰）。
#[test]
fn model_request_uses_original_env() {
    let fx = fixture::Fixture::new();
    let (port, sent) = fx.start_model(vec![fixture::text("ok")]);
    assert_success(&fx.print_mode(port, &[("OMMD_API_KEY".to_string(), "fake-ommd-key".to_string())], Some("1")).output().unwrap());
    let sent = sent.lock().unwrap();
    // scrub 僅清理子行程環境，不影響 ommd 自身行程；模型請求應帶原始 OMMD_AUTH_TOKEN（test-fake-token）。
    assert!(
        !sent.is_empty() && sent.iter().all(|k| k == "test-fake-token"),
        "模型請求應帶原始 OMMD_AUTH_TOKEN（未被 scrub 動到）：{sent:?}"
    );
}

/// AC-409-01：`ommd -p` 啟動的 Bash 子行程，scrub 時 NPM_TOKEN／DB_PASSWORD／
/// ANTHROPIC_CUSTOM_HEADERS 被清除，MY_PLAIN 保留；對照 scrub=0 四者皆在。
#[test]
fn ac409_01_bash_env_scrub_via_ommd() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".claude")).unwrap();
    std::fs::write(home.path().join(".claude/settings.json"), "{}").unwrap();
    let memory = tempfile::tempdir().unwrap();

    // scrub=1：敏感變數移除，MY_PLAIN 保留。
    {
        let script = vec![bash_tool_use(ENV_CMD), final_text("done")];
        let (port, requests) = start_scripted_mock(script);
        let mut cmd = ommd_print(home.path(), memory.path(), port, "1");
        cmd.env("NPM_TOKEN", "secret-token")
            .env("DB_PASSWORD", "secret-pw")
            .env("ANTHROPIC_CUSTOM_HEADERS", "x: h")
            .env("MY_PLAIN", "keep-me");
        let output = cmd.output().expect("spawn ommd");
        assert!(
            output.status.success(),
            "ommd(scrub=1) 失敗：{}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let body = tool_result_body(&requests.lock().unwrap());
        // 敏感值不得洩漏（scrub 後變數為空值，shell 僅輸出 `NPM_TOKEN=` 變數名，
        // 實際 secret 值應不出現在 body 中）。
        assert!(
            !body.contains("NPM_TOKEN=secret-token"),
            "NPM_TOKEN secret 應被子行程清除：{body}"
        );
        assert!(
            !body.contains("DB_PASSWORD=secret-pw"),
            "DB_PASSWORD secret 應被子行程清除：{body}"
        );
        assert!(
            !body.contains("ANTHROPIC_CUSTOM_HEADERS=x: h"),
            "ANTHROPIC_CUSTOM_HEADERS secret 應被子行程清除：{body}"
        );
        assert!(
            body.contains("MY_PLAIN=keep-me"),
            "MY_PLAIN 應保留在子行程：{body}"
        );
    }

    // 對照：scrub=0 → 四者皆在（含實際 secret 值）。
    {
        let script = vec![bash_tool_use(ENV_CMD), final_text("done")];
        let (port, requests) = start_scripted_mock(script);
        let mut cmd = ommd_print(home.path(), memory.path(), port, "0");
        cmd.env("NPM_TOKEN", "secret-token")
            .env("DB_PASSWORD", "secret-pw")
            .env("ANTHROPIC_CUSTOM_HEADERS", "x: h")
            .env("MY_PLAIN", "keep-me");
        let output = cmd.output().expect("spawn ommd");
        assert!(
            output.status.success(),
            "ommd(scrub=0) 失敗：{}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let body = tool_result_body(&requests.lock().unwrap());
        assert!(
            body.contains("NPM_TOKEN=secret-token")
                && body.contains("DB_PASSWORD=secret-pw")
                && body.contains("ANTHROPIC_CUSTOM_HEADERS=x: h")
                && body.contains("MY_PLAIN=keep-me"),
            "scrub=0 時四者皆應繼承：{body}"
        );
    }
}

/// AC-409-02：`OMMD_*` 別名與其對應名稱同等處理（走 `ommd -p` 實際行程）。
#[test]
fn ac409_02_ommd_alias_same_handling_via_ommd() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".claude")).unwrap();
    std::fs::write(home.path().join(".claude/settings.json"), "{}").unwrap();
    let memory = tempfile::tempdir().unwrap();

    // scrub=1：OMMD_NPM_TOKEN 移除，OMMD_MY_PLAIN 保留。
    {
        let script = vec![bash_tool_use(OMMD_ENV_CMD), final_text("done")];
        let (port, requests) = start_scripted_mock(script);
        let mut cmd = ommd_print(home.path(), memory.path(), port, "1");
        cmd.env("OMMD_NPM_TOKEN", "secret-token").env("OMMD_MY_PLAIN", "keep-me");
        let output = cmd.output().expect("spawn ommd");
        assert!(
            output.status.success(),
            "ommd(OMMD scrub=1) 失敗：{}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let body = tool_result_body(&requests.lock().unwrap());
        assert!(
            !body.contains("OMMD_NPM_TOKEN=secret-token"),
            "OMMD_NPM_TOKEN 別名 secret 應被子行程清除：{body}"
        );
        assert!(
            body.contains("OMMD_MY_PLAIN=keep-me"),
            "OMMD_MY_PLAIN 別名應保留：{body}"
        );
    }

    // 對照：scrub=0 → 兩者皆在。
    {
        let script = vec![bash_tool_use(OMMD_ENV_CMD), final_text("done")];
        let (port, requests) = start_scripted_mock(script);
        let mut cmd = ommd_print(home.path(), memory.path(), port, "0");
        cmd.env("OMMD_NPM_TOKEN", "secret-token").env("OMMD_MY_PLAIN", "keep-me");
        let output = cmd.output().expect("spawn ommd");
        assert!(
            output.status.success(),
            "ommd(OMMD scrub=0) 失敗：{}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let body = tool_result_body(&requests.lock().unwrap());
        assert!(
            body.contains("OMMD_NPM_TOKEN=secret-token") && body.contains("OMMD_MY_PLAIN=keep-me"),
            "scrub=0 時 OMMD 別名皆應保留：{body}"
        );
    }
}

/// AC-409-05：Linux 上 scrub 啟用時，Bash 在獨立 PID namespace，看不到 ommd
/// 外部行程的 /proc/<pid>；對照 scrub=0 看得到。非 Linux 僅清環境（本測試在
/// 非 Linux 上僅驗證不退回，即 Bash 仍可執行）。
#[test]
fn ac409_05_bash_pid_namespace_via_ommd() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".claude")).unwrap();
    std::fs::write(home.path().join(".claude/settings.json"), "{}").unwrap();
    let memory = tempfile::tempdir().unwrap();
    let my_pid = std::process::id();
    let cmd = format!("test -d /proc/{my_pid} && echo visible || echo hidden");

    // scrub=1：PID namespace 內看不到外部 my_pid。
    {
        let script = vec![bash_tool_use(&cmd), final_text("done")];
        let (port, requests) = start_scripted_mock(script);
        let output = ommd_print(home.path(), memory.path(), port, "1").output().expect("spawn ommd");
        assert!(
            output.status.success(),
            "ommd(pid scrub=1) 失敗：{}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let body = tool_result_body(&requests.lock().unwrap());
        assert!(
            body.contains("hidden"),
            "scrub 啟用時 Bash 應在獨立 PID namespace，看不到 /proc/{my_pid}：{body}"
        );
    }

    // 對照：scrub=0 → 看得到 /proc/<my_pid>。
    {
        let script = vec![bash_tool_use(&cmd), final_text("done")];
        let (port, requests) = start_scripted_mock(script);
        let output = ommd_print(home.path(), memory.path(), port, "0").output().expect("spawn ommd");
        assert!(
            output.status.success(),
            "ommd(pid scrub=0) 失敗：{}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let body = tool_result_body(&requests.lock().unwrap());
        assert!(
            body.contains("visible"),
            "scrub=0 時 Bash 應看得到 /proc/{my_pid}：{body}"
        );
    }
}

fn assert_success(out: &std::process::Output) {
    assert!(
        out.status.success(),
        "ommd 失敗：{:?}\nstdout: {}\nstderr: {}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// --- 下方為既有 Fixture 與模組（與模型請求原始環境的測試共用） ---

mod fixture {
    //! 現有 `start_model` / `text` / `probe` 等輔助，供 `model_request_uses_original_env` 使用。
    //! 保留與本檔新增測試無關的既有行為，不刪除。

    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::process::{Command, Stdio};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    use std::path::{Path, PathBuf};

    pub struct Fixture {
        pub root: tempfile::TempDir,
    }

    impl Fixture {
        pub fn new() -> Self {
            let fx = Self { root: tempfile::tempdir().unwrap() };
            std::fs::create_dir_all(fx.home().join(".claude")).unwrap();
            std::fs::create_dir_all(fx.work()).unwrap();
            std::fs::write(fx.script(), fx.probe_script()).unwrap();
            fx
        }
        pub fn home(&self) -> PathBuf { self.root.path().join("home") }
        pub fn work(&self) -> PathBuf { self.root.path().join("work") }
        pub fn script(&self) -> PathBuf { self.root.path().join("probe.sh") }
        pub fn result(&self) -> PathBuf { self.root.path().join("result") }
        pub fn command_line(&self) -> String { format!("sh '{}'", self.script().display()) }
        pub fn probe_script(&self) -> String {
            let out = self.result().display().to_string();
            let mut s = String::from("{\n");
            for key in super::ALL_KEYS {
                s += &format!(
                    "[ -n \"${{{key}+x}}\" ] && [ -n \"${key}\" ] && echo 'present {key}' || echo 'absent {key}'\n"
                );
            }
            s += &format!("echo done > '{out}.tmp.'$$\nmv '{out}.tmp.'$$ '{out}'\n");
            s
        }
        pub fn ommd(&self, port: u16, keys: &[(String, String)], scrub_value: Option<&str>) -> Command {
            let mut cmd = Command::new(BIN);
            cmd.env_clear()
                .current_dir(self.work())
                .env("PATH", std::env::var("PATH").unwrap())
                .env("HOME", self.home().display().to_string())
                .env("HTTPS_PROXY", "http://127.0.0.1:9")
                .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
                .env("NO_PROXY", "127.0.0.1")
                .env("OMMD_MODEL", "moda")
                .env("OMMD_MEMORY_DIR", self.root.path().join("memory"))
                .env("OMMD_SESSIONS_DIR", self.root.path().join("sessions"))
                .env("LC_ALL", "C.UTF-8")
                .env("OMMD_AUTH_TOKEN", "test-fake-token")
                .env("OMMD_TRUST_WORKSPACE", "1")
                .stdin(Stdio::null());
            for (k, v) in keys {
                cmd.env(k, v);
            }
            if let Some(v) = scrub_value {
                cmd.env(SCRUB, v);
            }
            cmd
        }
        pub fn settings(&self, value: Value) {
            std::fs::write(self.home().join(".claude/settings.json"), value.to_string()).unwrap();
        }
        pub fn probe(&self) -> Probe {
            let text = std::fs::read_to_string(self.result()).expect("探測腳本沒有執行");
            assert!(text.ends_with("done\n"), "探測腳本沒有跑完：{text}");
            let pick = |prefix: &str| {
                text.lines()
                    .filter_map(|l| l.strip_prefix(prefix))
                    .map(String::from)
                    .collect()
            };
            Probe { present: pick("present "), absent: pick("absent ") }
        }
        pub fn print_mode(&self, port: u16, keys: &[(String, String)], scrub_value: Option<&str>) -> Command {
            let mut cmd = self.ommd(port, keys, scrub_value);
            cmd.args(["-p", "go", "--permission-mode", "dontAsk"]);
            cmd
        }
        pub fn start_model(&self, script: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let keys = Arc::new(Mutex::new(Vec::new()));
            let seen = Arc::clone(&keys);
            let mut script = script.into_iter();
            std::thread::spawn(move || {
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
                    let body = script.next().unwrap_or_else(|| super::final_text("(script exhausted)"));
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
    }

    pub struct Probe {
        pub present: Vec<String>,
        pub absent: Vec<String>,
    }

    pub fn text(t: &str) -> String {
        super::message(super::json!({"type": "text", "text": t}), "end_turn")
    }
}

fn message(content: Value, stop_reason: &str) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [content], "stop_reason": stop_reason,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}
