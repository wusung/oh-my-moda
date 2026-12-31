//! SA-347（REQ-310 批次 2b）：取消 32,000 token 歷史預算（`-p -c` 路徑）。
//!
//! 驗收：AC-310-18（FR-310-29）。歷史 55,000 token、窗口 200,000 時，`-p -c`
//! 主請求含第一則訊息、不含 `Earlier conversation truncated`、無摘要請求。
//! 設 `OMMD_HISTORY_BUDGET=10000` 時截斷並印 stderr 省略則數。窗口 60,000 時
//! 先送摘要請求；同樣的窗口加 `DISABLE_AUTO_COMPACT=1` 時不壓縮，主請求仍含第一則訊息。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME；不碰真實端點或金鑰。
//! 每個「沒有出現」的斷言都有「會出現」的對照組（同一套 stub）。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SESSION: &str = "5a347b34-7b34-4b34-8b34-000000000348";
struct Stub {
    script: Vec<Value>,
    /// 端點回報的模型窗口。
    window: u64,
}

/// 第一則使用者訊息；歷史的長度由模型的第一則回覆提供。
const FIRST_MARKER: &str = "FIRST-TURN-CONTENT";
const TRUNCATED: &str = "Earlier conversation truncated";

fn read_request(stream: &mut std::net::TcpStream) -> Option<Value> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

fn start_stub(stub: Stub) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let Stub { script, window } = stub;
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (status, body) = match read_request(&mut stream) {
                None => ("200 OK", json!({"data": [{"id": "moda", "context_window": window}]}).to_string()),
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    ("200 OK", replies.next().unwrap_or_else(|| text("done")).to_string())
                }
            };
            let _ = stream.write_all(
                format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes(),
            );
        }
    });
    (port, requests)
}

fn message(content: Value, stop: &str, input: u64, output: u64) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": input, "output_tokens": output}})
}

fn text(t: &str) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", 1, 1)
}

fn text_usage(t: &str, input: u64, output: u64) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", input, output)
}

struct Env {
    home: TempDir,
    project: TempDir,
}

struct Run {
    out: Output,
    requests: Vec<Value>,
}

impl Env {
    fn new() -> Self {
        let env = Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap() };
        std::fs::write(env.project.path().join("AGENTS.md"), "AGENTS-MARK\n").unwrap();
        env
    }

    fn run(&self, args: &[&str], extra_env: &[(&str, &str)], stub: Stub) -> Run {
        let (port, requests) = start_stub(stub);
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.project.path())
            .stdin(Stdio::null());
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let out = cmd.output().expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        Run { out, requests }
    }

    /// 先建立兩個回合：第一回合的回覆 220,000 字元（約 55,000 token），第二回合很短；用量都回報 55,000。
    /// 截斷一定保留最新的回合，所以至少要兩個回合才看得到截斷。
    fn seed(&self) {
        let long = text_usage(&"x".repeat(220_000), 10, 55_000);
        for (prompt, resume, reply) in [
            (FIRST_MARKER, vec!["--session-id", SESSION], long),
            ("short-turn-question", vec!["-c"], text_usage("A-SHORT", 55_000, 10)),
        ] {
            let args = [vec!["-p", prompt], resume].concat();
            let run = self.run(&args, &[], Stub { script: vec![reply], window: 200_000 });
            assert!(run.out.status.success(), "{}", stderr(&run));
            assert_eq!(run.requests.len(), 1);
        }
    }

    /// 第三回合：`ommd -p … -c`，要求 exit 0。
    fn resume(&self, window: u64, extra_env: &[(&str, &str)], script: Vec<Value>) -> Run {
        let run = self.run(&["-p", "last-turn-question", "-c"], extra_env, Stub { script, window });
        assert!(run.out.status.success(), "{}", stderr(&run));
        run
    }
}

fn stderr(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stderr).into_owned()
}

/// 只有一個請求，而且歷史完整：含第一則訊息，沒有截斷標記。
fn assert_full_history(run: &Run) {
    assert_eq!(run.requests.len(), 1, "不應有摘要請求：{}", stderr(run));
    let main = run.requests[0].to_string();
    assert!(main.contains("last-turn-question"), "這是最後一回合的主請求");
    assert!(main.contains(FIRST_MARKER), "第一則訊息應保留：{}", stderr(run));
    assert!(!main.contains(TRUNCATED), "不應截斷：{}", stderr(run));
}

/// 歷史 55,000、窗口 200,000，沒有設定預算 → 完整送出。
#[test]
fn default_keeps_the_whole_history() {
    let env = Env::new();
    env.seed();
    assert_full_history(&env.resume(200_000, &[], vec![text("A2")]));
}

/// 對照組：同一份歷史，`OMMD_HISTORY_BUDGET=10000` → 截斷，stderr 說明省略的則數。
#[test]
fn explicit_budget_still_truncates() {
    let env = Env::new();
    env.seed();
    let run = env.resume(200_000, &[("OMMD_HISTORY_BUDGET", "10000")], vec![text("A2")]);
    assert_eq!(run.requests.len(), 1, "預算截斷不需要摘要請求");
    let main = run.requests[0].to_string();
    assert!(!main.contains(FIRST_MARKER), "第一則訊息應省略");
    assert!(main.contains("short-turn-question"), "最新的回合應保留");
    assert!(main.contains(TRUNCATED), "應有截斷標記");
    let err = stderr(&run);
    assert!(err.contains("earlier message(s)") && err.contains("omitted"), "{err}");
}

/// 窗口 60,000（門檻 42,000）→ 先以完整歷史請求摘要，再送主請求。
#[test]
fn history_over_the_threshold_is_summarized_in_full() {
    let env = Env::new();
    env.seed();
    let run = env.resume(60_000, &[], vec![text("<summary>SUMMARY-60K</summary>"), text("A2")]);
    assert_eq!(run.requests.len(), 2, "{}", stderr(&run));
    let (summary, main) = (run.requests[0].to_string(), run.requests[1].to_string());
    assert!(summary.contains("<summary>") && summary.contains(FIRST_MARKER), "摘要請求應含第一則訊息");
    assert!(main.contains("SUMMARY-60K") && !main.contains(FIRST_MARKER), "主請求以摘要取代歷史");
}

/// 與上一項相同的窗口，關閉自動壓縮 → 不摘要，也不截斷。
#[test]
fn disabled_auto_compact_keeps_the_whole_history() {
    let env = Env::new();
    env.seed();
    assert_full_history(&env.resume(60_000, &[("DISABLE_AUTO_COMPACT", "1")], vec![text("A2")]));
}
