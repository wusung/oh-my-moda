//! SA-184 / FR-184-07 — `OMMD_*` 改名的端對端驗證。
//!
//! 以本地 mock HTTP server 與隔離 HOME 驗證：
//!   1. `OMMD_BASE_URL` / `OMMD_AUTH_TOKEN` 生效（AC-184-01 / AC-184-02）
//!   2. 舊名（`ANTHROPIC_*`）後備＋每程序一次性警告、警告不含金鑰值（AC-184-01 / FR-184-06）
//!   3. wire 協議不變：`x-api-key` 與 `anthropic-version: 2023-06-01`（AC-184-06）
//!   4. `ommd --help` 與「no API key configured」訊息不含 `ANTHROPIC_`（AC-184-05）
//!   5. `~/.ommd/settings.json` 優先於 `~/.claude/settings.json`；
//!      `OMMD_SETTINGS_FILE` 最高優先、`OMD_SETTINGS_FILE` 為舊名後備＋警告（AC-184-04）
//!   6. `OMMD_DEFAULT_*_MODEL` 覆寫別名解析（含舊名後備＋警告）（AC-184-03）
//!
//! 全程不觸網、不使用真實金鑰。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(30);

#[derive(Clone, Default)]
struct Captured {
    /// 每個請求的 header 區塊（小寫）。
    headers: Arc<Mutex<Vec<String>>>,
    /// 每個請求的 body 原文。
    bodies: Arc<Mutex<Vec<String>>>,
}

impl Captured {
    fn header_block(&self, idx: usize) -> String {
        self.headers.lock().unwrap()[idx].clone()
    }
    fn body(&self, idx: usize) -> String {
        self.bodies.lock().unwrap()[idx].clone()
    }
    fn request_count(&self) -> usize {
        self.headers.lock().unwrap().len()
    }
}

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-sa184-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Mock Anthropic Messages API：記錄每個請求的 header/body，回覆固定 echo。
fn start_capturing_mock() -> (u16, Captured) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let captured = Captured::default();
    let sink = captured.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                            let headers = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            let content_length: usize = headers
                                .lines()
                                .find_map(|l| l.strip_prefix("content-length:"))
                                .and_then(|v| v.trim().parse().ok())
                                .unwrap_or(0);
                            if buf.len() >= pos + 4 + content_length {
                                break;
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            if buf.starts_with(b"GET ") {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                let body = String::from_utf8_lossy(&buf[pos + 4..]).to_string();
                sink.headers.lock().unwrap().push(headers);
                sink.bodies.lock().unwrap().push(body);
            }
            let payload = r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"hello"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                payload.len(),
                payload
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, captured)
}

/// 所有與 OMMD/OHM 改名相關的環境變數（新名＋舊名＋MODA_*），測試一律先清空。
const ALL_ENV_VARS: &[&str] = &[
    "OMMD_BASE_URL",
    "OMMD_AUTH_TOKEN",
    "OMMD_API_KEY",
    "OMMD_MODEL",
    "OMMD_DEFAULT_OPUS_MODEL",
    "OMMD_DEFAULT_SONNET_MODEL",
    "OMMD_DEFAULT_HAIKU_MODEL",
    "OMMD_SETTINGS_FILE",
    "OMMD_MANAGED_SETTINGS_FILE",
    "OMMD_SESSIONS_DIR",
    "OMMD_BASH_TIMEOUT_SECS",
    "OMMD_HISTORY_BUDGET",
    "OMMD_MAX_ITERATIONS",
    "OMMD_NO_PROGRESS_LIMIT",
    "OMMD_REMOTE_KEY",
    "OMMD_REMOTE_KEYS",
    "OMMD_REMOTE_BIND",
    "OMMD_NONINTERACTIVE",
    "OMMD_MEMORY_DIR",
    "OMMD_DEBUG",
    "OMMD_SKILL_NAME",
    "OMMD_SKILL_DIR",
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_MODEL",
    "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    "OMD_SETTINGS_FILE",
    "OMD_MANAGED_SETTINGS_FILE",
    "OMD_SESSIONS_DIR",
    "OMD_BASH_TIMEOUT_SECS",
    "OMD_HISTORY_BUDGET",
    "OMD_MAX_ITERATIONS",
    "OMD_NO_PROGRESS_LIMIT",
    "OMD_REMOTE_KEY",
    "OMD_REMOTE_KEYS",
    "OMD_REMOTE_BIND",
    "OMD_NONINTERACTIVE",
    "OMD_MEMORY_DIR",
    "OMD_DEBUG",
    "OMD_SKILL_NAME",
    "OMD_SKILL_DIR",
    "MODA_API_KEY",
    "MODA_ENDPOINT",
];

fn base_command(tag: &str) -> (Command, TempDir, TempDir, TempDir) {
    let home = isolated_dir(&format!("{tag}-home"));
    let sessions = isolated_dir(&format!("{tag}-sessions"));
    // cwd 必須與 HOME 分開：否則 ./.claude/settings.json（專案層）會等於
    // ~/.claude/settings.json，使用者層後備路徑永遠不會被觸發。
    let cwd = isolated_dir(&format!("{tag}-cwd"));
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .current_dir(&cwd);
    for var in ALL_ENV_VARS {
        cmd.env_remove(var);
    }
    // 個別測試需要 OMMD_SESSIONS_DIR 指向隔離目錄（上面先 remove 再設，保持一致）
    cmd.env("OMMD_SESSIONS_DIR", sessions.path());
    (cmd, home, sessions, cwd)
}

fn run_with_deadline(mut cmd: Command) -> Output {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let out = cmd.output();
        let _ = tx.send(out);
    });
    match rx.recv_timeout(DEADLINE) {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => panic!("failed to run ommd: {e}"),
        Err(_) => panic!("ommd did not exit within {DEADLINE:?}"),
    }
}

fn write_file(path: &Path, content: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).expect("create parent dir");
    std::fs::write(path, content).expect("write file");
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// AC-184-01 / AC-184-06：新名 `OMMD_BASE_URL` 生效；wire 協議不變。
#[test]
fn new_name_base_url_honored_and_wire_unchanged() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, _home, _sessions, _cwd) = base_command("new-base");
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "tok-new-name")
        .env("OMMD_MODEL", "moda")
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        out.status.success(),
        "expected success, stderr: {}",
        stderr(&out)
    );
    assert_eq!(cap.request_count(), 1, "expected exactly one API request");
    let headers = cap.header_block(0);
    // AC-184-06: wire 協議不變
    assert!(
        headers.contains("anthropic-version: 2023-06-01"),
        "headers: {headers}"
    );
    assert!(
        headers.contains("x-api-key: tok-new-name"),
        "headers: {headers}"
    );
}

/// AC-184-01：舊名 `ANTHROPIC_BASE_URL` 後備生效＋一次性警告；警告不含金鑰值。
#[test]
fn legacy_base_url_falls_back_with_single_warning() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, _home, _sessions, _cwd) = base_command("legacy-base");
    cmd.env("ANTHROPIC_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("ANTHROPIC_AUTH_TOKEN", "legacy-secret-token")
        .env("OMMD_MODEL", "moda")
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        out.status.success(),
        "expected success via legacy fallback, stderr: {}",
        stderr(&out)
    );
    let se = stderr(&out);
    assert_eq!(
        count_occurrences(&se, "偵測到舊版環境變數"),
        1,
        "legacy warning must fire exactly once per process, stderr: {se}"
    );
    assert!(
        !se.contains("legacy-secret-token"),
        "warning must not leak key material, stderr: {se}"
    );
    let headers = cap.header_block(0);
    assert!(
        headers.contains("x-api-key: legacy-secret-token"),
        "headers: {headers}"
    );
}

/// AC-184-01：新舊同設時以新名為準（舊名不得生效）。
#[test]
fn new_name_wins_over_legacy() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, _home, _sessions, _cwd) = base_command("new-wins");
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "tok-new-name")
        // 舊名指向不可達位址；若被採用會連線失敗
        .env("ANTHROPIC_BASE_URL", "http://127.0.0.1:1")
        .env("ANTHROPIC_AUTH_TOKEN", "legacy-secret-token")
        .env("OMMD_MODEL", "moda")
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        out.status.success(),
        "new name must win over legacy, stderr: {}",
        stderr(&out)
    );
    let headers = cap.header_block(0);
    assert!(
        headers.contains("x-api-key: tok-new-name"),
        "headers: {headers}"
    );
    assert!(
        !stderr(&out).contains("偵測到舊版環境變數"),
        "no legacy warning expected when new name is set, stderr: {}",
        stderr(&out)
    );
}

/// AC-184-04：`~/.ommd/settings.json` 優先於 `~/.claude/settings.json`；
/// `model.api_key`（settings）優先於環境變數（AC-184-02）。
#[test]
fn ommd_settings_file_preferred_over_claude_settings() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, home, _sessions, _cwd) = base_command("ommd-wins");
    write_file(
        &home.path().join(".ommd/settings.json"),
        &format!(
            r#"{{"model": {{"name": "mock-model", "endpoint": "http://127.0.0.1:{port}", "api_key": "ommd-file-key"}}}}"#
        ),
    );
    write_file(
        &home.path().join(".claude/settings.json"),
        r#"{"model": {"name": "mock-model", "endpoint": "http://127.0.0.1:1", "api_key": "claude-file-key"}}"#,
    );
    // 環境變數金鑰也應輸給 settings 的 model.api_key
    cmd.env("OMMD_AUTH_TOKEN", "env-token-should-lose")
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        out.status.success(),
        "expected success, stderr: {}",
        stderr(&out)
    );
    let headers = cap.header_block(0);
    assert!(
        headers.contains("x-api-key: ommd-file-key"),
        "~/.ommd/settings.json must win over ~/.claude/settings.json and env: {headers}"
    );
}

/// AC-184-04：僅有 `~/.claude/settings.json` 時仍可讀（後備），且印出一次性警告。
#[test]
fn claude_settings_fallback_reads_and_warns_once() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, home, _sessions, _cwd) = base_command("claude-fallback");
    write_file(
        &home.path().join(".claude/settings.json"),
        &format!(
            r#"{{"model": {{"name": "mock-model", "endpoint": "http://127.0.0.1:{port}", "api_key": "claude-file-key"}}}}"#
        ),
    );
    cmd.arg("--print").arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        out.status.success(),
        "expected success, stderr: {}",
        stderr(&out)
    );
    let headers = cap.header_block(0);
    assert!(
        headers.contains("x-api-key: claude-file-key"),
        "headers: {headers}"
    );
    let se = stderr(&out);
    assert_eq!(
        count_occurrences(&se, "~/.claude/settings.json"),
        1,
        "claude fallback warning must fire exactly once, stderr: {se}"
    );
}

/// AC-184-04：`OMMD_SETTINGS_FILE` 為最高優先（覆蓋兩個 user 層檔案）。
#[test]
fn ommd_settings_file_env_wins_over_user_files() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, home, _sessions, _cwd) = base_command("explicit-wins");
    let explicit = home.path().join("explicit-settings.json");
    write_file(
        &explicit,
        &format!(
            r#"{{"model": {{"name": "mock-model", "endpoint": "http://127.0.0.1:{port}", "api_key": "explicit-file-key"}}}}"#
        ),
    );
    write_file(
        &home.path().join(".ommd/settings.json"),
        r#"{"model": {"name": "mock-model", "endpoint": "http://127.0.0.1:1", "api_key": "ommd-file-key"}}"#,
    );
    write_file(
        &home.path().join(".claude/settings.json"),
        r#"{"model": {"name": "mock-model", "endpoint": "http://127.0.0.1:1", "api_key": "claude-file-key"}}"#,
    );
    cmd.env("OMMD_SETTINGS_FILE", &explicit)
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        out.status.success(),
        "expected success, stderr: {}",
        stderr(&out)
    );
    let headers = cap.header_block(0);
    assert!(
        headers.contains("x-api-key: explicit-file-key"),
        "OMMD_SETTINGS_FILE must win over user-level settings: {headers}"
    );
}

/// AC-184-04 / AC-184-08：舊名 `OMD_SETTINGS_FILE` 後備＋一次性警告。
#[test]
fn legacy_omd_settings_file_falls_back_with_warning() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, home, _sessions, _cwd) = base_command("legacy-settings");
    let legacy = home.path().join("legacy-settings.json");
    write_file(
        &legacy,
        &format!(
            r#"{{"model": {{"name": "mock-model", "endpoint": "http://127.0.0.1:{port}", "api_key": "legacy-file-key"}}}}"#
        ),
    );
    cmd.env("OMD_SETTINGS_FILE", &legacy)
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        out.status.success(),
        "expected success via legacy OMD_SETTINGS_FILE, stderr: {}",
        stderr(&out)
    );
    let headers = cap.header_block(0);
    assert!(
        headers.contains("x-api-key: legacy-file-key"),
        "headers: {headers}"
    );
    assert_eq!(
        count_occurrences(&stderr(&out), "偵測到舊版環境變數"),
        1,
        "legacy OMD_SETTINGS_FILE must trigger exactly one warning, stderr: {}",
        stderr(&out)
    );
}

/// AC-184-02：環境變數金鑰用於認證 header（無 settings 檔時）。
#[test]
fn ommd_auth_token_env_used_for_auth_header() {
    let (port, cap) = start_capturing_mock();
    let (mut cmd, _home, _sessions, _cwd) = base_command("env-token");
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "tok-from-env")
        .env("OMMD_MODEL", "moda")
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let headers = cap.header_block(0);
    assert!(
        headers.contains("x-api-key: tok-from-env"),
        "headers: {headers}"
    );
}

/// AC-184-03：`OMMD_DEFAULT_SONNET_MODEL` 覆寫別名解析；舊名 `ANTHROPIC_DEFAULT_SONNET_MODEL` 後備＋警告。
#[test]
fn default_sonnet_model_alias_override_and_legacy_fallback() {
    // 新名
    let (port, cap) = start_capturing_mock();
    let (mut cmd, _home, _sessions, _cwd) = base_command("alias-new");
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "tok")
        .env("OMMD_MODEL", "sonnet")
        .env("OMMD_DEFAULT_SONNET_MODEL", "test-sonnet-alias-id")
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    assert!(
        cap.body(0).contains("test-sonnet-alias-id"),
        "request body must carry overridden alias model id, body: {}",
        cap.body(0)
    );

    // 舊名後備
    let (port, cap) = start_capturing_mock();
    let (mut cmd, _home, _sessions, _cwd) = base_command("alias-legacy");
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "tok")
        .env("OMMD_MODEL", "sonnet")
        .env("ANTHROPIC_DEFAULT_SONNET_MODEL", "legacy-sonnet-alias-id")
        .arg("--print")
        .arg("hello");
    let out = run_with_deadline(cmd);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    assert!(
        cap.body(0).contains("legacy-sonnet-alias-id"),
        "request body must carry legacy alias model id, body: {}",
        cap.body(0)
    );
    assert!(
        count_occurrences(&stderr(&out), "偵測到舊版環境變數") >= 1,
        "legacy alias fallback must warn, stderr: {}",
        stderr(&out)
    );
}

/// AC-184-05：`--help` 輸出不含 `ANTHROPIC_`。
#[test]
fn help_output_has_no_anthropic() {
    let mut cmd = Command::new(BIN);
    cmd.arg("--help");
    for var in ALL_ENV_VARS {
        cmd.env_remove(var);
    }
    let out = run_with_deadline(cmd);
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let so = stdout(&out);
    assert!(
        !so.contains("ANTHROPIC_"),
        "--help must not mention ANTHROPIC_*; got:\n{so}"
    );
    // 例外：REQ-196 AC-196-08／FR-196-06（PM 2026-12-20 Redo 範圍 2）要求 `--max-turns` 說明列出過渡舊名 OMD_MAX_ITERATIONS。
    let so = so.replace("OMD_MAX_ITERATIONS", "");
    assert!(
        !so.contains("OMD_"),
        "--help must not mention legacy OMD_* names; got:\n{so}"
    );
}

/// AC-184-05：「no API key configured」訊息不含 `ANTHROPIC_`。
#[test]
fn missing_api_key_message_has_no_anthropic() {
    let (mut cmd, _home, _sessions, _cwd) = base_command("no-key");
    cmd.arg("--print").arg("hello");
    let out = run_with_deadline(cmd);
    assert!(
        !out.status.success(),
        "expected failure without any credentials"
    );
    let se = stderr(&out);
    assert!(
        se.contains("no API key configured"),
        "expected missing-key error, stderr: {se}"
    );
    assert!(!se.contains("ANTHROPIC_"), "stderr leaks ANTHROPIC_: {se}");
    assert!(
        se.contains("OMMD_AUTH_TOKEN"),
        "stderr should point at OMMD_* names: {se}"
    );
}
