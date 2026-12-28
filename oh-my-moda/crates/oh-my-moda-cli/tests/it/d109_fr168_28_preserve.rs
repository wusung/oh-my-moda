//! D-109 CLI 驗收：斷線重送與斷線保留（AC-168-35/36/38/39）。
//!
//! 用本機 SSE stub 模擬串流中斷，驗證 `-p` 與互動模式的輸出與結束碼。
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
#[path = "common/pty.rs"]
mod pty;

const DEADLINE: Duration = Duration::from_secs(25);

/// 非 POST 請求（例如 GET /v1/models）回空清單，不計入請求數。
fn answer_get(stream: &mut TcpStream) {
    let _ = stream.write_all(
        b"HTTP/1.1 200 X\r\ncontent-type: application/json\r\ncontent-length: 11\r\nconnection: close\r\n\r\n{\"data\":[]}",
    );
}

/// SSE stub：第一次連線送部分文字後斷線；之後的連線送 `text B` 並正常結束。
/// `include_block_stop` 為 true 時第一個文字區塊會收到 `content_block_stop`（已完成，
/// 斷線後不重送，走斷線保留）；為 false 時不送（PartialText，連線中斷可重送）。
struct SseDisconnectThenOk {
    port: u16,
    requests: Arc<Mutex<Vec<String>>>,
    bodies: Arc<Mutex<Vec<String>>>,
}

impl SseDisconnectThenOk {
    fn start(include_block_stop: bool) -> Self {
        let mut events: Vec<String> = vec![message_start_ev(), block_start_text(), text_delta("partial text")];
        if include_block_stop {
            events.push(block_stop());
        }
        Self::with_first_events(events)
    }

    /// 第一次連線送自訂 `first` 事件後斷線；之後的連線正常回 "text B"。
    fn with_first_events(first: Vec<String>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&requests);
        let body_log = Arc::clone(&bodies);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                let body_log = body_log.clone();
                let first = first.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let Some(b) = read_post(&mut stream) else {
                        answer_get(&mut stream);
                        return;
                    };
                    body_log.lock().unwrap().push(text(&b));
                    // 只有模型請求（含 model 欄位的 POST）計入請求數。
                    if let Some(model) = serde_json::from_slice::<serde_json::Value>(&b)
                        .ok()
                        .and_then(|m| m["model"].as_str().map(str::to_string))
                    {
                        log.lock().unwrap().push(model);
                    }
                    let n = log.lock().unwrap().len();
                    if n == 1 {
                        // 第一次斷線
                        let _ = write_sse(&mut stream, &sse_events(&first), true);
                    } else {
                        // 第二次：正常結束，輸出 "text B"。
                        let sse = sse_events(&[message_start_ev(), block_start_text(), text_delta("text B"), block_stop(), message_stop()]);
                        let _ = write_sse(&mut stream, &sse, false);
                    }
                });
            }
        });
        Self { port, requests, bodies }
    }

    fn requests(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    /// 擷取每個請求的原始 POST 本文（用於解析 JSON 與斷言角色/內容）。
    fn bodies(&self) -> Vec<String> {
        self.bodies.lock().unwrap().clone()
    }
}

/// 每次連線都正常回覆 `reply`（含 message_stop，不中斷），用於驗證正常回應的事件輸出。
struct SseNormal {
    port: u16,
    requests: Arc<Mutex<usize>>,
}

impl SseNormal {
    fn start() -> Self {
        Self::start_with("normal response")
    }

    fn start_with(reply: &str) -> Self {
        let reply = reply.to_string();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(0usize));
        let log = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                let reply = reply.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    if read_post(&mut stream).is_none() {
                        answer_get(&mut stream);
                        return;
                    }
                    *log.lock().unwrap() += 1;
                    let sse = sse_events(&[message_start_ev(), block_start_text(), text_delta(&reply), block_stop(), message_stop()]);
                    let _ = write_sse(&mut stream, &sse, false);
                });
            }
        });
        Self { port, requests }
    }
}

/// SSE stub：每次連線都送部分文字後斷線（模擬持續中斷）。
struct SseAlwaysDrop {
    port: u16,
    requests: Arc<Mutex<Vec<usize>>>,
}

impl SseAlwaysDrop {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    if read_post(&mut stream).is_none() {
                        answer_get(&mut stream);
                        return;
                    }
                    log.lock().unwrap().push(0usize);
                    let sse = sse_events(&[block_start_text(), text_delta("partial text"), block_stop()]);
                    let _ = write_sse(&mut stream, &sse, true);
                });
            }
        });
        Self { port, requests }
    }

    fn requests(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

fn sse_events(blocks: &[String]) -> String {
    let mut s = String::new();
    for b in blocks {
        s.push_str(&format!("data: {}\n\n", b));
    }
    s
}

fn block_start_text() -> String {
    "{\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}".into()
}

fn text_delta(t: &str) -> String {
    format!("{{\"type\":\"content_block_delta\",\"index\":0,\"delta\":{{\"type\":\"text_delta\",\"text\":\"{}\"}}}}", t)
}

fn block_stop() -> String {
    "{\"type\":\"content_block_stop\",\"index\":0}".into()
}

fn message_start_ev() -> String {
    "{\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}".into()
}

fn message_stop() -> String {
    "{\"type\":\"message_stop\"}".into()
}

/// 寫 SSE 回應；`drop_conn` 為 true 時寫完後中斷連線（不 clean close）。
fn write_sse(stream: &mut TcpStream, sse: &str, drop_conn: bool) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        sse.len()
    );
    stream.write_all((head + sse).as_bytes())?;
    if drop_conn {
        use std::net::Shutdown;
        let _ = stream.shutdown(Shutdown::Both);
    }
    Ok(())
}

/// 讀完一個 HTTP POST 請求的本文；非 POST 回 None。
fn read_post(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post").then(|| buf[end + 4..end + 4 + len].to_vec());
        }
    }
}

fn ommd(home: &std::path::Path, port: u16) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(home)
        .env("HOME", home)
        .env("OMMD_SESSIONS_DIR", home.join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("LC_ALL", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn print(port: u16, args: &[&str]) -> std::process::Output {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = ommd(home.path(), port);
    cmd.args(["-p", "hi"]).args(args);
    cmd.output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// stream-json 每一行都須是可解析的 JSON，不得混入一般文字。
fn json_lines(stdout: &str) -> Vec<serde_json::Value> {
    stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("非 JSON 行：{l:?}（{e}）")))
        .collect()
}

/// 目錄下任一檔案（遞迴）含 `needle`。
fn dir_contains(dir: &std::path::Path, needle: &str) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    entries.flatten().any(|e| {
        let p = e.path();
        if p.is_dir() {
            dir_contains(&p, needle)
        } else {
            std::fs::read_to_string(&p).is_ok_and(|s| s.contains(needle))
        }
    })
}

use crate::d214_support::Term;
use crate::d217_support::Sandbox;

/// 互動模式的 PTY 會話（無底部區，終端大小未知）。只給非底部區的測試使用。
/// `TERM` 明確移除：底部區在 `TERM` 未設或為 `dumb` 時不啟用，本機與 GitHub 結果才一致。
struct Interactive {
    master: std::fs::File,
    _slave: std::fs::File,
    child: pty::PtyChild,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Interactive {
    fn start(port: u16, home: &std::path::Path) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(home)
            .env("HOME", home)
            .env("OMMD_SESSIONS_DIR", home.join("sessions"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "main-model")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1")
            .env_remove("TERM")
            .env_remove("OMMD_API_KEY")
            .env_remove("MODA_API_KEY")
            .env_remove("OMMD_SETTINGS_FILE")
            .args(["--interactive"]); // 不帶位置引數：第一個回合由測試的 pty 輸入送出
        let (master, slave) = pty::open(None);
        let child = pty::spawn(cmd, &slave);
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let session = Self { master, _slave: slave, child, out };
        session.wait_for("❯ ");
        session
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).replace('\r', "")
    }

    fn wait_for(&self, needle: &str) {
        let start = Instant::now();
        loop {
            if self.screen().contains(needle) {
                return;
            }
            assert!(start.elapsed() < DEADLINE, "等不到 {needle:?}；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn send(&mut self, input: &str) {
        self.master.write_all(input.as_bytes()).unwrap();
    }

    fn exit(mut self) {
        self.send("/exit\r");
        let _ = self.child.wait();
    }
}

const NOTICE: &str = "connection lost; response restarted";

/// 終端模擬後，含 `needle` 的列號（捲動紀錄加畫面）。底部區會重畫同一段文字，
/// 所以計數要以模擬後的列為準，不以原始位元組為準。
fn rows_with(lines: &[String], needle: &str) -> Vec<usize> {
    lines.iter().enumerate().filter(|(_, l)| l.contains(needle)).map(|(i, _)| i).collect()
}

/// 重新啟動訊息只出現 1 列，位於「被放棄的文字」最後一列之後、「新回應」之前；
/// 新回應只出現 1 列。
fn assert_restart_on_screen(term: &Term, abandoned: &str, fresh: &str) {
    term.wait("重新啟動訊息", |s| s.all().iter().any(|l| l.contains(NOTICE)));
    term.wait_done(1);
    let lines = term.screen().all();
    let dump = lines.join("\n");
    let notice = rows_with(&lines, NOTICE);
    let fresh_rows = rows_with(&lines, fresh);
    let old = rows_with(&lines, abandoned);
    assert_eq!(notice.len(), 1, "重新啟動訊息應只有 1 列：\n{dump}");
    assert_eq!(fresh_rows.len(), 1, "新回應應只有 1 列：\n{dump}");
    let last_old = *old.last().unwrap_or_else(|| panic!("被放棄的文字應先顯示：\n{dump}"));
    assert!(
        last_old < notice[0] && notice[0] < fresh_rows[0],
        "重新啟動訊息應介於舊文字（最後一列）與新回應之間：\n{dump}"
    );
}

/// AC-168-36（`-p` text）：重送後 stdout 與只收到第二次回應時逐位元相同（不 trim）。
#[test]
fn ac36_print_text_stdout_identical_to_second_response() {
    // PartialText（連線中斷可重送）：第一次斷線、第二次成功。
    let stub = SseDisconnectThenOk::start(false);
    let out = print(stub.port, &[]);
    assert!(out.status.success(), "stderr: {}", text(&out.stderr));
    // 對照組：只收到第二次回應（"text B"）的 stdout。
    let baseline_stub = SseNormal::start_with("text B");
    let baseline = print(baseline_stub.port, &[]);
    assert!(baseline.status.success(), "對照組 stderr: {}", text(&baseline.stderr));
    assert!(text(&baseline.stdout).contains("text B"), "對照組 stdout 應含 text B：{:?}", text(&baseline.stdout));
    assert_eq!(out.stdout, baseline.stdout, "重送後 stdout 應與只收到第二次回應時逐位元相同");
    assert!(!text(&out.stdout).contains("partial text"), "stdout 不得含被放棄的文字");
    let sent = stub.requests();
    assert_eq!(sent, 2, "應共送 2 個請求，實際 {sent}");
}

/// AC-168-36（`stream-json`）：有／沒有 `--include-partial-messages` 各測一次，
/// 重送（PartialText，非續寫）後以新 message_start 開始，前一則作廢。
#[test]
fn ac36_print_stream_json_partial_messages() {
    let cases: Vec<(&[&str], bool)> = vec![
        (&["--output-format", "stream-json"], false),
        (&["--output-format", "stream-json", "--include-partial-messages"], true),
    ];
    for (args, include_partial) in cases {
        let stub = SseDisconnectThenOk::start(false);
        let out = print(stub.port, args);
        assert!(out.status.success(), "{args:?} stderr: {}", text(&out.stderr));
        let sent = stub.requests();
        assert_eq!(sent, 2, "{args:?} 應共送 2 個請求，實際 {sent}");
        let stdout = text(&out.stdout);
        let events = json_lines(&stdout);
        let raw: Vec<&serde_json::Value> = events
            .iter()
            .filter(|e| e["type"] == "stream_event")
            .map(|e| &e["event"])
            .collect();
        let starts: Vec<usize> = raw
            .iter()
            .enumerate()
            .filter(|(_, e)| e["type"] == "message_start")
            .map(|(i, _)| i)
            .collect();
        let assistants: Vec<&serde_json::Value> = events.iter().filter(|e| e["type"] == "assistant").collect();
        assert_eq!(assistants.len(), 1, "{args:?} 應只有一則 assistant：{stdout:?}");
        if !include_partial {
            assert!(raw.is_empty(), "{args:?} 沒加旗標不應有 stream_event：{stdout:?}");
            assert!(!stdout.contains("partial text"), "{args:?} stdout 不得含被放棄的文字：{stdout:?}");
            assert_eq!(assistants[0]["message"]["content"][0]["text"], "text B");
        } else {
            assert_eq!(starts.len(), 2, "{args:?} 應有兩個 message_start：{stdout:?}");
            assert!(
                !raw[..starts[1]].iter().any(|e| e["type"] == "message_stop"),
                "{args:?} 第二個 message_start 之前不應有 message_stop：{stdout:?}"
            );
            assert!(
                raw[starts[1]..].iter().any(|e| e["type"] == "content_block_delta"
                    && e["delta"]["text"] == "text B"),
                "{args:?} 應有第二次回應的 content_block_delta：{stdout:?}"
            );
        }
    }
}

/// 正常回應（不中斷）的 stream-json：加旗標有 content_block_delta 與 message_stop；
/// 沒加旗標沒有 stream_event。
#[test]
fn normal_response_stream_json_partial_messages() {
    let cases: Vec<(&[&str], bool)> = vec![
        (&["--output-format", "stream-json"], false),
        (&["--output-format", "stream-json", "--include-partial-messages"], true),
    ];
    for (args, include_partial) in cases {
        let stub = SseNormal::start();
        let out = print(stub.port, args);
        assert!(out.status.success(), "{args:?} stderr: {}", text(&out.stderr));
        assert_eq!(*stub.requests.lock().unwrap(), 1, "{args:?} 應只送 1 個請求");
        let stdout = text(&out.stdout);
        let events = json_lines(&stdout);
        let raw: Vec<&serde_json::Value> = events
            .iter()
            .filter(|e| e["type"] == "stream_event")
            .map(|e| &e["event"])
            .collect();
        if include_partial {
            assert!(
                raw.iter().any(|e| e["type"] == "content_block_delta" && e["delta"]["text"] == "normal response"),
                "{args:?} 應有 content_block_delta：{stdout:?}"
            );
            assert!(raw.iter().any(|e| e["type"] == "message_stop"), "{args:?} 應有 message_stop：{stdout:?}");
        } else {
            assert!(raw.is_empty(), "{args:?} 沒加旗標不應有 stream_event：{stdout:?}");
        }
        assert_eq!(events.iter().filter(|e| e["type"] == "assistant").count(), 1, "{args:?} 應只有一則 assistant");
    }
}

/// AC-168-39（`-p` 實際輸出）：持續中斷時結束碼非零；text 文字在 stdout、通知在
/// stderr；json 的 stdout 整段可解析為單一 JSON 且 `result` 含通知；stream-json
/// 每行都是 JSON。
#[test]
fn ac39_print_p_sustained_interrupt_nonzero_exit_with_notice() {
    // text：非零結束碼，最後一段文字在 stdout，通知在 stderr。
    let text_stub = SseAlwaysDrop::start();
    let out = print(text_stub.port, &[]);
    assert!(!out.status.success(), "持續中斷應非零結束碼");
    let stdout = text(&out.stdout);
    let stderr = text(&out.stderr);
    assert!(stdout.contains("partial text"), "stdout 應印出最後一段文字：{stdout:?}");
    assert!(
        !stdout.contains("Connection lost mid-response"),
        "通知應在 stderr，不得混入 stdout：{stdout:?}"
    );
    assert!(stderr.contains("Connection lost mid-response"), "stderr 應接通知：{stderr:?}");
    let sent = text_stub.requests();
    assert_eq!(sent, 4, "text 持續中斷應共送 4 個請求（原請求＋3 次續寫），實際 {sent}");

    // json：結束碼非零，stdout 整段為單一合法 JSON，result 含通知。
    let json_stub = SseAlwaysDrop::start();
    let out = print(json_stub.port, &["--output-format", "json"]);
    assert!(!out.status.success(), "json 持續中斷應非零結束碼");
    let stdout = text(&out.stdout);
    let value: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("json stdout 應為單一合法 JSON：{e}，內容 {stdout:?}"));
    assert!(
        value["result"].as_str().unwrap_or_default().contains("Connection lost mid-response"),
        "json result 應含通知：{value}"
    );
    let sent = json_stub.requests();
    assert_eq!(sent, 4, "json 持續中斷應共送 4 個請求（原請求＋3 次續寫），實際 {sent}");

    // stream-json：每行都是 JSON，最後的 result 含通知。
    let sj_stub = SseAlwaysDrop::start();
    let out = print(sj_stub.port, &["--output-format", "stream-json"]);
    assert!(!out.status.success(), "stream-json 持續中斷應非零結束碼");
    let events = json_lines(&text(&out.stdout));
    let result = events.last().expect("stream-json 應有 result 事件");
    assert_eq!(result["type"], "result", "最後一行應為 result：{result}");
    assert!(
        result["result"].as_str().unwrap_or_default().contains("Connection lost mid-response"),
        "stream-json result 應含通知：{result}"
    );
    let sent = sj_stub.requests();
    assert_eq!(sent, 4, "stream-json 持續中斷應共送 4 個請求（原請求＋3 次續寫），實際 {sent}");
}

/// AC-168-37：一個完成、一個未完成的 tool_use 後斷線，stream-json 依序有
/// `assistant`（只含完成的 tool_use）與對應的 `user` 工具結果。
#[test]
fn ac37_preserve_completed_tool_only_stream_json() {
    let first = vec![
        message_start_ev(),
        r#"{"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"id1","name":"bash","input":{}}}"#.into(),
        r#"{"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{\"command\":\"echo ok\"}"}}"#.into(),
        block_stop(),
        r#"{"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"id2","name":"bash","input":{}}}"#.into(),
        r#"{"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"command\":\"incomplete"}}"#.into(),
    ];
    let stub = SseDisconnectThenOk::with_first_events(first);
    let home = tempfile::tempdir().unwrap();
    let mut cmd = ommd(home.path(), stub.port);
    cmd.args(["-p", "hi", "--permission-mode", "bypassPermissions", "--output-format", "stream-json"]);
    let out = cmd.output().unwrap();
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "stderr: {}", text(&out.stderr));
    let events = json_lines(&stdout);
    let assistant_idx = events.iter().position(|e| e["type"] == "assistant").expect("應有 assistant 事件");
    let content = events[assistant_idx]["message"]["content"].as_array().expect("assistant 應有 content 陣列");
    let tool_uses: Vec<&serde_json::Value> = content.iter().filter(|b| b["type"] == "tool_use").collect();
    assert_eq!(tool_uses.len(), 1, "assistant 應只含已完成的 tool_use：{stdout:?}");
    assert_eq!(tool_uses[0]["id"], "id1", "assistant 的 tool_use 應為 id1：{stdout:?}");
    let user = events[assistant_idx + 1..]
        .iter()
        .find(|e| e["type"] == "user")
        .expect("assistant 之後應有 user 工具結果事件");
    let results: Vec<&serde_json::Value> = user["message"]["content"]
        .as_array()
        .expect("user 應有 content 陣列")
        .iter()
        .filter(|b| b["type"] == "tool_result")
        .collect();
    assert_eq!(results.len(), 1, "user 應只有一則 tool_result：{stdout:?}");
    assert_eq!(results[0]["tool_use_id"], "id1", "tool_result 應對應 id1：{stdout:?}");
    assert!(!stdout.contains("id2"), "未完成的工具不得出現在 stream-json：{stdout:?}");
    assert_eq!(stub.requests(), 2, "應共送 2 個請求（原請求＋工具結果），實際 {}", stub.requests());
    let bodies = stub.bodies();
    let second: serde_json::Value = serde_json::from_str(bodies.last().expect("應有第二個請求"))
        .expect("第二個請求應為 JSON");
    let tool_results: Vec<&serde_json::Value> = second["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|m| m["content"].as_array().into_iter().flatten())
        .filter(|b| b["type"] == "tool_result" && b["tool_use_id"] == "id1")
        .collect();
    assert_eq!(tool_results.len(), 1, "第二個請求應含 id1 的 tool_result：{second}");
}

/// AC-168-35（互動模式，短文字，底部區）：重送時印 `(connection lost; response restarted)`，
/// 舊文字與新回應之間有重新啟動訊息，新回應只出現一次。
#[test]
fn ac35_interactive_restarted_then_restarted() {
    let stub = SseDisconnectThenOk::start(false);
    let sb = Sandbox::new();
    let mut term = Term::start(&sb, stub.port, (120, 40), &[]);
    term.send("hi\r");
    assert_restart_on_screen(&term, "partial text", "text B");
    let sent = stub.requests();
    assert_eq!(sent, 2, "互動模式應共送 2 個請求，實際 {sent}");
}

/// AC-168-35（互動模式，長文字，底部區）：部分文字超過畫面高度（畫面 40 列，文字 60 行）後斷線，
/// 重送後舊文字的最後一列不得與新回應連續，中間必須有重新啟動訊息。
#[test]
fn ac35_long_partial_restarted_not_continuous() {
    let long: String = (1..=60).map(|i| format!("L{i:02}")).collect::<Vec<_>>().join("\\n");
    let stub = SseDisconnectThenOk::with_first_events(vec![message_start_ev(), block_start_text(), text_delta(&long)]);
    let sb = Sandbox::new();
    let mut term = Term::start(&sb, stub.port, (120, 40), &[]);
    term.send("hi\r");
    assert_restart_on_screen(&term, "L01", "text B");
    let sent = stub.requests();
    assert_eq!(sent, 2, "互動模式應共送 2 個請求，實際 {sent}");
}

/// AC-168-38（互動模式，pty，底部區）：完成一個文字區塊後斷線 → 文字與通知各出現一次、
/// 回到輸入列；再送出 `continue`，該請求的歷史中助理文字的角色為 `assistant`。
#[test]
fn ac38_interactive_continue_assistant_role() {
    let stub = SseDisconnectThenOk::start(true); // 第一次斷線（區塊已完成），第二次成功
    let sb = Sandbox::new();
    let mut term = Term::start(&sb, stub.port, (120, 40), &[]);
    term.send("hi\r");
    term.wait_done(1);
    let s1 = term.screen().all();
    let partial_1 = rows_with(&s1, "partial text").len();
    assert_eq!(partial_1, 1, "partial text 應只有 1 列，實際 {partial_1}：\n{}", s1.join(" ⏎ "));
    let conn_1 = rows_with(&s1, "Connection lost mid-response").len();
    assert_eq!(conn_1, 1, "通知應只有 1 列，實際 {conn_1}：\n{}", s1.join(" ⏎ "));
    // 再送出 continue（第二次請求），回合完成後回到輸入列並顯示 text B。
    term.send("continue\r");
    term.wait_done(2);
    let s2 = term.screen().all();
    let partial = rows_with(&s2, "partial text").len();
    assert_eq!(partial, 1, "partial text 應只有 1 列，實際 {partial}：\n{}", s2.join(" ⏎ "));
    let conn = rows_with(&s2, "Connection lost mid-response").len();
    assert_eq!(conn, 1, "通知應只有 1 列，實際 {conn}：\n{}", s2.join(" ⏎ "));
    assert!(s2.iter().any(|l| l.contains("text B")), "第二次成功後應顯示 text B：\n{}", s2.join(" ⏎ "));
    let sent = stub.requests();
    assert_eq!(sent, 2, "應共送 2 個請求（原請求＋continue 續寫），實際 {sent}");
    let bodies = stub.bodies();
    let second: serde_json::Value = serde_json::from_str(bodies.last().expect("應有第二個請求"))
        .expect("第二個請求應為 JSON");
    let messages = second["messages"].as_array().cloned().unwrap_or_default();
    assert!(
        messages.iter().any(|m| m["role"] == "assistant" && m.to_string().contains("partial text")),
        "第二個請求的歷史中，助理文字的角色應為 assistant：{second}"
    );
    assert!(
        messages.iter().any(|m| m["role"] == "user" && m.to_string().contains("continue")),
        "第二個請求應含使用者的 continue：{second}"
    );
}


/// 紅線：PartialText 重送後，被放棄的文字不在下一個請求與 session 檔中（AC-168-34）。
#[test]
fn ac_redline_abandoned_text_not_in_next_request() {
    let stub = SseDisconnectThenOk::start(false);
    let home = tempfile::tempdir().unwrap();
    let out = ommd(home.path(), stub.port).args(["-p", "hi"]).output().unwrap();
    assert!(out.status.success(), "stderr: {}", text(&out.stderr));
    assert!(text(&out.stdout).contains("text B"), "stdout 應含第二次回應：{:?}", text(&out.stdout));
    assert!(!text(&out.stdout).contains("partial text"), "stdout 不得含被放棄的文字");
    let sent = stub.requests();
    assert_eq!(sent, 2, "應共送 2 個請求，實際 {sent}");
    let bodies = stub.bodies();
    assert!(!bodies[1].contains("partial text"), "重送的請求不得含被放棄的文字：{}", bodies[1]);
    let sessions = home.path().join("sessions");
    assert!(dir_contains(&sessions, "text B"), "正向對照：session 檔應含第二次回應");
    assert!(!dir_contains(&sessions, "partial text"), "session 檔不得含被放棄的文字");
}

/// AC-168-35（非底部區，終端大小未知）：底部區不啟用，畫面不得留有被放棄的文字，
/// 新回應只出現一次。
#[test]
fn ac35_plain_terminal_no_abandoned_text_on_screen() {
    let stub = SseDisconnectThenOk::start(false);
    let home = tempfile::tempdir().unwrap();
    let mut s = Interactive::start(stub.port, home.path());
    s.send("hi\r");
    s.wait_for("text B");
    s.wait_for("❯ ");
    let screen = s.screen();
    assert!(!screen.contains("partial text"), "畫面不得留有被放棄的文字：\n{screen}");
    assert_eq!(screen.matches("text B").count(), 1, "新回應應只出現一次：\n{screen}");
    let sent = stub.requests();
    assert_eq!(sent, 2, "應共送 2 個請求，實際 {sent}");
    s.exit();
}
