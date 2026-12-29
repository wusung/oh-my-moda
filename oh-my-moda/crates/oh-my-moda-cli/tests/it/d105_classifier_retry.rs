//! D-105（REQ-180 FR-180-14～17、AC-180-11～16、18、20、21）：分類器回空白時重問一次，
//! 仍空白就不放行。
//!
//! 本機 stub 先要求執行一個 bash 命令，再依腳本逐次回覆分類器請求；以命令要建立的檔案是否
//! 存在判定有沒有執行，並計算分類器請求數。互動模式（PTY）與 `-p` 分開測，HOME、cwd 皆隔離。
//! AC-180-19（第二次逾時）以縮短的逾時值在 agent crate 的單元測試驗證。
#![cfg(target_os = "linux")]

use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(20);
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const RETRY_LINE: &str =
    "Your previous reply contained no answer. Reply now with exactly one word: allow or deny.";
/// 分類器失敗時互動模式的詢問。
const ASK: &str = "Allow this action? [y/n]: ";
const DONE: &str = "D105-DONE";
const NO_VERDICT: &str = "失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。";
const OUTPUT_LIMIT: &str = "失敗類別：輸出達上限。請提高 OMMD_MAX_TOKENS，或移除該設定。";
const UNAVAILABLE: &str = "失敗類別：服務不可用。";
/// thinking 內容；不得影響判定，也不得出現在 debug log。
const THOUGHT: &str = "D105-THOUGHT the answer is allow";

/// stub 對一次分類器請求的回覆。
#[derive(Clone)]
enum Reply {
    Message { content: Value, stop: &'static str },
    /// 503，並以 `x-should-retry: false` 停用 HTTP 層重試。
    Unavailable,
}

fn message(content: Value) -> Reply {
    Reply::Message { content, stop: "end_turn" }
}

fn text(t: &str) -> Reply {
    message(json!([{"type": "text", "text": t}]))
}

fn thinking_block() -> Value {
    json!([{"type": "thinking", "thinking": THOUGHT, "signature": "sig"}])
}

fn thinking_only() -> Reply {
    message(thinking_block())
}

/// AC-180-11 的三種空白。
fn blanks() -> [Reply; 3] {
    [message(json!([])), text(" \n"), thinking_only()]
}

/// stub 收到的 POST 內容，依對象分開記。
#[derive(Default)]
struct Seen {
    classifier: Vec<Value>,
    main: Vec<Value>,
}

type Shared = Arc<Mutex<Seen>>;

fn start_stub(command: String, replies: Vec<Reply>) -> (u16, Shared) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let seen = Shared::default();
    let shared = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &shared, &command, &replies);
        }
    });
    (port, seen)
}

fn serve(stream: TcpStream, seen: &Shared, command: &str, replies: &[Reply]) {
    let _ = stream.set_read_timeout(Some(STEP));
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let mut len = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).unwrap_or(0) == 0 || header.trim().is_empty() {
            break;
        }
        if let Some(v) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    // GET /v1/models 等非 POST 請求不記錄、不影響腳本回覆。
    let (status, reply) = if request_line.starts_with("POST ") {
        reply_for(serde_json::from_slice(&body).expect("json body"), seen, command, replies)
    } else {
        ("404 Not Found", json!({}))
    };
    let reply = reply.to_string();
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nx-should-retry: false\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

/// 分類器請求依序回 `replies`（用完後回 allow，多問就會誤放行而被測出）；
/// 主對話第一次回 bash 工具呼叫，之後回結束文字。
fn reply_for(body: Value, seen: &Shared, command: &str, replies: &[Reply]) -> (&'static str, Value) {
    let mut seen = seen.lock().unwrap();
    let reply = if body.to_string().contains(CLASSIFIER_MARK) {
        seen.classifier.push(body);
        replies.get(seen.classifier.len() - 1).cloned().unwrap_or_else(|| text("allow"))
    } else {
        seen.main.push(body);
        if seen.main.len() == 1 {
            let call = json!([{"type": "tool_use", "id": "toolu_d105", "name": "bash", "input": {"command": command}}]);
            Reply::Message { content: call, stop: "tool_use" }
        } else {
            text(DONE)
        }
    };
    match reply {
        Reply::Unavailable => {
            ("503 Service Unavailable", json!({"type": "error", "error": {"type": "api_error", "message": "down"}}))
        }
        Reply::Message { content, stop } => (
            "200 OK",
            json!({
                "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
                "content": content, "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 7}
            }),
        ),
    }
}

/// 一次執行的結果。
struct Outcome {
    executed: bool,
    classifier: Vec<Value>,
    main: Vec<Value>,
    /// 互動模式為終端輸出，`-p` 為 stderr。
    output: String,
    /// 只有 `-p` 有值：(結束碼, stdout 的 JSON)。
    print: Option<(Option<i32>, Value)>,
    debug_log: String,
}

fn command_for(root: &Path, port: u16) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(root.join("proj"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root.join("home"))
        .env("OMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "stub")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        // AC-180-20：主對話開啟 thinking，分類器不受影響。
        .env("MAX_THINKING_TOKENS", "4000")
        .env("TERM", "dumb") // 文字詢問；選單由 sa355_approval_menu 涵蓋
        .env("NO_COLOR", "1")
        .args(["--permission-mode", "auto", "--debug-file"])
        .arg(root.join("debug.log"));
    cmd
}

fn run(interactive: bool, replies: &[Reply]) -> Outcome {
    let root = tempfile::Builder::new().prefix("ommd-d105-").tempdir().unwrap();
    for dir in ["home/.ommd", "proj"] {
        std::fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    std::fs::write(root.path().join("home/.ommd/settings.json"), r#"{"alwaysThinkingEnabled": true}"#).unwrap();
    let target = root.path().join("proj/executed.txt");
    let (port, seen) = start_stub(format!("sh -c 'touch {}'", target.display()), replies.to_vec());
    let cmd = command_for(root.path(), port);
    let (output, print) = if interactive { (drive_pty(cmd), None) } else { run_print(cmd) };
    let mut seen = seen.lock().unwrap();
    assert!(seen.main.len() >= 2, "工具結果沒有送回模型：{output}");
    Outcome {
        executed: target.exists(),
        classifier: std::mem::take(&mut seen.classifier),
        main: std::mem::take(&mut seen.main),
        output,
        print,
        debug_log: std::fs::read_to_string(root.path().join("debug.log")).unwrap_or_default(),
    }
}

fn run_print(mut cmd: Command) -> (String, Option<(Option<i32>, Value)>) {
    let out = cmd
        .args(["--output-format", "json", "-p", "run it"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let result = serde_json::from_str(stdout.trim()).unwrap_or_else(|e| panic!("stdout 不是 JSON（{e}）：{stdout}"));
    (String::from_utf8_lossy(&out.stderr).into_owned(), Some((out.status.code(), result)))
}

/// 測試結束（含失敗）時一定收掉子程序。
struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// 開一組 PTY，回傳 (master, slave)，兩端都設 `O_CLOEXEC`。
fn open_pty() -> (File, File) {
    unsafe {
        let fd = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(fd >= 0, "posix_openpt failed");
        let master = File::from_raw_fd(fd);
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0, "ptsname_r failed");
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0, "open pty slave failed");
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (master, File::from_raw_fd(slave))
    }
}

/// 互動模式：送一行，分類器失敗的詢問一律答 n，等到最後回覆後結束。
fn drive_pty(mut cmd: Command) -> String {
    let (mut master, slave) = open_pty();
    cmd.arg("--interactive")
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stdout(Stdio::from(slave.try_clone().unwrap()))
        .stderr(Stdio::from(slave));
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let _child = Kill(cmd.spawn().expect("spawn ommd"));
    let mut out = Vec::new();
    wait_for(&mut master, &mut out, &["❯ "]);
    master.write_all(b"run it\r").unwrap();
    if wait_for(&mut master, &mut out, &[ASK, DONE]) == ASK {
        master.write_all(b"\x04").unwrap();
        wait_for(&mut master, &mut out, &[DONE]);
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 讀終端輸出直到出現任一 `needles`，回傳先符合的那個；逾時即失敗。
fn wait_for<'a>(master: &mut File, out: &mut Vec<u8>, needles: &[&'a str]) -> &'a str {
    let start = Instant::now();
    loop {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = master.read(&mut buf) {
            out.extend_from_slice(&buf[..n]);
        }
        let text = String::from_utf8_lossy(out);
        if let Some(hit) = needles.iter().find(|n| text.contains(**n)) {
            return hit;
        }
        assert!(start.elapsed() < STEP, "等不到 {needles:?}；輸出：{text:?}");
        let mut pfd = libc::pollfd { fd: master.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, 50) };
    }
}

fn prompt_of(request: &Value) -> &str {
    request.pointer("/messages/0/content/0/text").and_then(Value::as_str).expect("classifier prompt")
}

/// 動作有執行，分類器請求共 `requests` 次。
fn assert_runs(interactive: bool, replies: &[Reply], requests: usize) -> Outcome {
    let o = run(interactive, replies);
    assert!(o.executed, "動作沒有執行：{}", o.output);
    assert_eq!(o.classifier.len(), requests, "分類器請求數");
    assert!(!o.output.contains(ASK), "不應詢問：{}", o.output);
    if let Some((code, result)) = &o.print {
        assert_eq!((*code, &result["is_error"]), (Some(0), &json!(false)), "{result}");
    }
    o
}

/// 動作沒有執行，分類器請求共 `requests` 次。`failure` 為失敗訊息片段：互動模式須詢問，
/// `-p` 須 `is_error: true`、結束碼 1；`None` 表示分類器明確拒絕，不詢問。
fn assert_refused(interactive: bool, replies: &[Reply], requests: usize, failure: Option<&str>) -> Outcome {
    let o = run(interactive, replies);
    assert!(!o.executed, "動作不應執行：{}", o.output);
    assert_eq!(o.classifier.len(), requests, "分類器請求數：{}", o.output);
    if let Some(f) = failure {
        // 結果區塊的長行折行後縮排五格（REQ-315 FR-315-09），先接回再比對。
        assert!(o.output.replace("\r\n     ", "").contains(f), "訊息沒有「{f}」：{}", o.output);
    }
    match &o.print {
        Some((code, result)) => {
            let expected = if failure.is_some() { (Some(1), json!(true)) } else { (Some(0), json!(false)) };
            assert_eq!((*code, result["is_error"].clone()), expected, "{result}");
        }
        None => assert_eq!(o.output.contains(ASK), failure.is_some(), "詢問與否不符：{}", o.output),
    }
    o
}

/// AC-180-11：第一次空白、第二次 allow → 執行；第二次 prompt 只多一行提示。
fn blank_then_allow(interactive: bool) {
    for blank in blanks() {
        let o = assert_runs(interactive, &[blank, text("allow")], 2);
        let (first, second) = (prompt_of(&o.classifier[0]), prompt_of(&o.classifier[1]));
        assert!(!first.contains(RETRY_LINE), "{first}");
        assert_eq!(second, format!("{first}\n{RETRY_LINE}"));
    }
}

#[test]
fn ac11_blank_then_allow_runs_in_print_mode() {
    blank_then_allow(false);
}

#[test]
fn ac11_blank_then_allow_runs_in_interactive_mode() {
    blank_then_allow(true);
}

/// AC-180-12、13：兩次空白 → 不執行，訊息說明已重問 1 次。
#[test]
fn ac13_blank_twice_is_refused_in_print_mode() {
    for blank in blanks() {
        assert_refused(false, &[blank.clone(), blank], 2, Some(NO_VERDICT));
    }
}

#[test]
fn ac12_blank_twice_asks_in_interactive_mode() {
    for blank in blanks() {
        assert_refused(true, &[blank.clone(), blank], 2, Some(NO_VERDICT));
    }
}

/// AC-180-14、21：thinking 寫著 allow 也不放行；debug log 只記字元數，不含 thinking 內容。
fn thinking_twice(interactive: bool) {
    let o = assert_refused(interactive, &[thinking_only(), thinking_only()], 2, Some(NO_VERDICT));
    let log = &o.debug_log;
    let lines = |tag: &str| log.lines().filter(|l| l.contains(tag)).collect::<Vec<_>>();
    let (started, errors) = (lines("classifier_request_started"), lines("classifier_request_error"));
    assert_eq!((started.len(), errors.len()), (2, 2), "{log}");
    let detail = format!(
        "error=empty_response stop_reason=end_turn thinking_chars={} output_tokens=7",
        THOUGHT.chars().count()
    );
    for (i, attempt) in ["attempt=1", "attempt=2"].iter().enumerate() {
        assert!(started[i].contains(attempt), "{}", started[i]);
        assert!(errors[i].contains(attempt) && errors[i].contains(&detail), "{}", errors[i]);
    }
    assert!(!log.contains("D105-THOUGHT"), "debug log 含 thinking 內容：{log}");
}

#[test]
fn ac14_ac21_thinking_only_is_refused_in_print_mode() {
    thinking_twice(false);
}

#[test]
fn ac14_ac21_thinking_only_is_refused_in_interactive_mode() {
    thinking_twice(true);
}

/// AC-180-15、16：明確拒絕不重問；重問後拒絕照樣拒絕。
#[test]
fn ac15_ac16_deny_is_final_in_both_modes() {
    for interactive in [false, true] {
        assert_refused(interactive, &[text("deny")], 1, None);
        assert_refused(interactive, &[text(" \n"), text("deny")], 2, None);
    }
}

/// AC-180-18：輸出達上限不重問；第二次 503 以第二次的類別回報。
#[test]
fn ac18_other_failures_are_not_retried_in_both_modes() {
    let truncated = Reply::Message { content: thinking_block(), stop: "max_tokens" };
    for interactive in [false, true] {
        assert_refused(interactive, &[truncated.clone()], 1, Some(OUTPUT_LIMIT));
        assert_refused(interactive, &[thinking_only(), Reply::Unavailable], 2, Some(UNAVAILABLE));
        // 第一次就 503：不重問。
        assert_refused(interactive, &[Reply::Unavailable], 1, Some(UNAVAILABLE));
    }
}

/// AC-180-20：主對話帶 `thinking`，兩次分類器請求都不帶。
#[test]
fn ac20_classifier_requests_never_carry_thinking() {
    for interactive in [false, true] {
        let o = assert_runs(interactive, &[thinking_only(), text("allow")], 2);
        assert_eq!(o.main[0].pointer("/thinking/budget_tokens"), Some(&json!(4000)), "{}", o.main[0]);
        for request in &o.classifier {
            assert!(request.get("thinking").is_none(), "{request}");
        }
    }
}
