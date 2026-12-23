//! D-138（REQ-276 AC-276-14、REQ-296 FR-296-01）：`ommd -p "/code-review"` 前景執行審查。
//!
//! 模型為 127.0.0.1 的 stub，隔離 HOME、假 token。審查請求與主對話請求分開計數：
//! 審查指令不得送出主對話請求；不是審查指令的 prompt 仍原文送給主模型。
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

const REVIEW_MARK: &str = "You are a code review subagent";
const VERIFY_MARK: &str = "You are verifying code review findings";
const FINDING: &str = "D138-FINDING";
const MAIN_REPLY: &str = "D138-MAIN-REPLY";

/// stub 對審查請求的回應方式。
#[derive(Clone, Copy)]
enum Review {
    Findings,
    Empty,
    Error,
}

#[derive(Default)]
struct Requests {
    main: Vec<String>,
    review: usize,
}

struct Fixture {
    root: tempfile::TempDir,
    port: u16,
    requests: Arc<Mutex<Requests>>,
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf);
        let Some(pos) = text.find("\r\n\r\n") else { continue };
        let len = text[..pos]
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0usize);
        if buf.len() >= pos + 4 + len {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn message(text: &str) -> (&'static str, String) {
    let msg = serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    });
    ("200 OK", msg.to_string())
}

fn serve(requests: &Mutex<Requests>, review: Review, delay: Duration, mut stream: TcpStream) {
    let req = read_request(&mut stream);
    let (status, body) = if req.starts_with("GET ") {
        ("404 Not Found", "{}".to_string())
    } else if req.contains(REVIEW_MARK) {
        requests.lock().unwrap().review += 1;
        std::thread::sleep(delay);
        match review {
            Review::Findings => {
                message(&format!(r#"[{{"file":"a.rs","line":1,"summary":"{FINDING}","suggestion":"fix","tags":[]}}]"#))
            }
            Review::Empty => message("[]"),
            Review::Error => (
                "400 Bad Request",
                r#"{"type":"error","error":{"type":"invalid_request_error","message":"D138-STUB-ERROR"}}"#.to_string(),
            ),
        }
    } else if req.contains(VERIFY_MARK) {
        requests.lock().unwrap().review += 1;
        message("[1]")
    } else {
        requests.lock().unwrap().main.push(req);
        message(MAIN_REPLY)
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git").current_dir(dir).args(args).status().unwrap().success();
    assert!(ok, "git {args:?}");
}

/// main 一個 commit，review 分支再一個待審 commit。
fn repo(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git(dir, &["config", k, v]);
    }
    for (branch, text) in [("main", "fn a() {}\n"), ("review", "fn a() { panic!() }\n")] {
        if branch != "main" {
            git(dir, &["checkout", "-q", "-b", branch]);
        }
        std::fs::write(dir.join("a.rs"), text).unwrap();
        git(dir, &["add", "a.rs"]);
        git(dir, &["commit", "-q", "-m", branch]);
    }
}

impl Fixture {
    fn new(review: Review) -> Self {
        Self::delayed(review, Duration::ZERO)
    }

    fn delayed(review: Review, delay: Duration) -> Self {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("home")).unwrap();
        repo(&root.path().join("work"));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Requests::default()));
        let shared = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let requests = Arc::clone(&shared);
                std::thread::spawn(move || serve(&requests, review, delay, stream));
            }
        });
        Self { root, port, requests }
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_stdin(args, "")
    }

    fn run_stdin(&self, args: &[&str], stdin: &str) -> Output {
        let home = self.root.path().join("home");
        let mut child = Command::new(env!("CARGO_BIN_EXE_ommd"))
            .args(args)
            .current_dir(self.root.path().join("work"))
            .env("HOME", &home)
            .env("OMMD_SESSIONS_DIR", home.join("sessions"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("NO_COLOR", "1")
            .env_remove("OMMD_API_KEY")
            .env_remove("MODA_API_KEY")
            .env_remove("OMMD_SETTINGS_FILE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // 子行程可能不讀 stdin 就結束，寫入失敗（EPIPE）不影響判定。
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        child.wait_with_output().unwrap()
    }

    /// （主對話請求數，審查請求數）。
    fn counts(&self) -> (usize, usize) {
        let r = self.requests.lock().unwrap();
        (r.main.len(), r.review)
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn json_lines(out: &Output) -> Vec<Value> {
    stdout(out).lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// 事件的 `type` 或 `type/subtype`。
fn kinds(events: &[Value]) -> Vec<String> {
    let text = |e: &Value, key: &str| e[key].as_str().unwrap_or("").to_string();
    events.iter().map(|e| format!("{}/{}", text(e, "type"), text(e, "subtype"))).collect()
}

#[track_caller]
fn assert_reviewed(fx: &Fixture, out: &Output, level: &str) {
    let text = stdout(out);
    assert_eq!(out.status.code(), Some(0), "{text}\n{}", stderr(out));
    assert!(text.contains(FINDING), "{text}");
    assert!(text.contains(&format!("Code review ({level} effort)")), "{text}");
    let (main, review) = fx.counts();
    assert_eq!(main, 0, "不得送出主對話請求");
    assert!(review > 0, "沒有審查請求");
}

#[test]
fn waits_for_review_and_prints_findings() {
    let delay = Duration::from_secs(2);
    let fx = Fixture::delayed(Review::Findings, delay);
    let start = Instant::now();
    let out = fx.run(&["-p", "/code-review"]);
    assert_reviewed(&fx, &out, "medium");
    assert!(start.elapsed() >= delay, "審查完成前就結束");
}

#[test]
fn review_alias_and_level() {
    let fx = Fixture::new(Review::Findings);
    assert_reviewed(&fx, &fx.run(&["-p", "/review"]), "medium");
    let fx = Fixture::new(Review::Findings);
    assert_reviewed(&fx, &fx.run(&["-p", "/code-review high"]), "high");
}

#[test]
fn stdin_prompt_is_reviewed() {
    let fx = Fixture::new(Review::Findings);
    let from_stdin = fx.run_stdin(&["-p"], "/code-review\n");
    assert_reviewed(&fx, &from_stdin, "medium");
    let from_args = fx.run(&["-p", "/code-review"]);
    let body = |out: &Output| {
        let text = stdout(out);
        text[text.find("Code review (").expect("review header")..].to_string()
    };
    assert_eq!(body(&from_stdin), body(&from_args));
}

#[test]
fn ultra_runs_multi_agent_review() {
    let fx = Fixture::new(Review::Findings);
    let out = fx.run(&["-p", "/code-review ultra"]);
    let text = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{text}\n{}", stderr(&out));
    assert!(text.contains(FINDING) && !text.contains("effort)"), "{text}");
    let (main, review) = fx.counts();
    assert_eq!(main, 0);
    assert_eq!(review, 5, "4 個審查代理＋1 個驗證代理");
}

#[test]
fn no_findings_still_prints_result() {
    let fx = Fixture::new(Review::Empty);
    let out = fx.run(&["-p", "/code-review"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(stdout(&out).contains("Code review found no issues."), "{}", stdout(&out));
    assert_eq!(fx.counts().0, 0);
}

#[test]
fn review_failure_exits_nonzero() {
    let fx = Fixture::new(Review::Error);
    let out = fx.run(&["-p", "/code-review"]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert!(stderr(&out).contains("D138-STUB-ERROR"), "{}", stderr(&out));
    assert!(!stdout(&out).contains("Code review"), "{}", stdout(&out));
    assert_eq!(fx.counts().0, 0);
}

#[test]
fn unknown_flag_exits_nonzero_without_requests() {
    let fx = Fixture::new(Review::Findings);
    let out = fx.run(&["-p", "/code-review --fixx"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert!(err.contains("--fixx") && err.contains("--include-nits") && err.contains("--max-findings"), "{err}");
    assert!(!stdout(&out).contains("Code review"), "{}", stdout(&out));
    assert_eq!(fx.counts(), (0, 0));
}

#[test]
fn json_success_and_failure() {
    let fx = Fixture::new(Review::Findings);
    let out = fx.run(&["-p", "/code-review", "--output-format", "json"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let events = json_lines(&out);
    assert_eq!(kinds(&events), ["result/success"], "{}", stdout(&out));
    assert_eq!(events[0]["is_error"], false);
    assert!(events[0]["result"].as_str().unwrap().contains(FINDING), "{}", events[0]);
    assert!(events[0].get("local_command").is_none(), "{}", events[0]);
    assert_eq!(fx.counts().0, 0);

    let fx = Fixture::new(Review::Error);
    let out = fx.run(&["-p", "/code-review", "--output-format", "json"]);
    assert_eq!(out.status.code(), Some(1));
    let events = json_lines(&out);
    assert_eq!(kinds(&events), ["result/error_during_execution"], "{}", stdout(&out));
    assert_eq!(events[0]["is_error"], true);
    assert!(events[0]["result"].as_str().unwrap().contains("D138-STUB-ERROR"), "{}", events[0]);
    assert!(stderr(&out).contains("D138-STUB-ERROR"), "{}", stderr(&out));
    assert_eq!(fx.counts().0, 0);
}

#[test]
fn stream_json_success() {
    let fx = Fixture::new(Review::Findings);
    let out = fx.run(&["-p", "/code-review", "--output-format", "stream-json"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let events = json_lines(&out);
    assert_eq!(
        kinds(&events),
        ["system/init", "system/task_started", "system/task_notification", "result/success"],
        "{}",
        stdout(&out)
    );
    let (init, started, done, result) = (&events[0], &events[1], &events[2], &events[3]);
    assert_eq!(started["is_backgrounded"], false);
    assert_eq!(started["description"], "/code-review");
    assert_eq!(started["subagent_type"], "general-purpose");
    assert_eq!(started["task_type"], "local_agent");
    assert_eq!(done["status"], "completed");
    assert!(started["task_id"].as_str().is_some_and(|id| !id.is_empty()));
    assert_eq!(started["task_id"], done["task_id"]);
    for event in [started, done, result] {
        assert_eq!(event["session_id"], init["session_id"], "{event}");
    }
    assert_eq!(result["is_error"], false);
    assert!(result["result"].as_str().unwrap().contains(FINDING), "{result}");
    assert_eq!(fx.counts().0, 0);
}

#[test]
fn stream_json_failure() {
    let fx = Fixture::new(Review::Error);
    let out = fx.run(&["-p", "/code-review", "--output-format", "stream-json"]);
    assert_eq!(out.status.code(), Some(1));
    let events = json_lines(&out);
    assert_eq!(
        kinds(&events),
        ["system/init", "system/task_started", "system/task_notification", "result/error_during_execution"],
        "{}",
        stdout(&out)
    );
    assert_eq!(events[2]["status"], "failed");
    assert_eq!(events[3]["is_error"], true);
    assert!(stderr(&out).contains("D138-STUB-ERROR"), "{}", stderr(&out));
    assert_eq!(fx.counts().0, 0);

    // 參數錯誤：審查沒有開始，不輸出 task 事件。
    let fx = Fixture::new(Review::Findings);
    let out = fx.run(&["-p", "/code-review --fixx", "--output-format", "stream-json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(kinds(&json_lines(&out)), ["system/init", "result/error_during_execution"], "{}", stdout(&out));
    assert!(stderr(&out).contains("--fixx"), "{}", stderr(&out));
    assert_eq!(fx.counts(), (0, 0));
}

#[track_caller]
fn assert_sent_verbatim(args: &[&str], prompt: &str) {
    let fx = Fixture::new(Review::Findings);
    let out = fx.run(args);
    assert_eq!(out.status.code(), Some(0), "{prompt}: {}", stderr(&out));
    assert!(stdout(&out).contains(MAIN_REPLY), "{prompt}: {}", stdout(&out));
    assert_eq!(fx.counts(), (1, 0), "{prompt}");
    let requests = fx.requests.lock().unwrap();
    let body = requests.main[0].split_once("\r\n\r\n").unwrap().1;
    let body: Value = serde_json::from_str(body).unwrap();
    let last = body["messages"].as_array().unwrap().last().unwrap();
    let text = last["content"].as_str().or_else(|| last["content"].as_array()?.last()?["text"].as_str());
    assert_eq!(text, Some(prompt), "{last}");
}

#[test]
fn other_prompts_still_go_to_main_model() {
    for prompt in ["/code-reviewx", "/CODE-REVIEW", "please run /code-review"] {
        assert_sent_verbatim(&["-p", prompt], prompt);
    }
}

#[test]
fn disable_slash_commands_keeps_current_behaviour() {
    assert_sent_verbatim(&["-p", "/code-review", "--disable-slash-commands"], "/code-review");
}

#[test]
fn cost_and_debug_stay_local() {
    for (prompt, needle) in [("/cost", "ommd usage"), ("/debug", "ebug")] {
        let fx = Fixture::new(Review::Findings);
        let out = fx.run(&["-p", prompt]);
        assert_eq!(out.status.code(), Some(0), "{prompt}: {}", stderr(&out));
        assert!(stdout(&out).contains(needle), "{prompt}: {}", stdout(&out));
        assert_eq!(fx.counts(), (0, 0), "{prompt}");
    }
}
