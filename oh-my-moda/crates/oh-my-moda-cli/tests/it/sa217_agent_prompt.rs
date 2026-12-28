//! SA-217／REQ-217：`ommd agent-prompt` 以指定的代理執行；名稱不明確時列出候選。
//!
//! 一律使用 127.0.0.1 stub、假 token 與隔離 HOME，以 stub 收到的請求內容與請求數判定。

use serde_json::{json, Map, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const REPLY: &str = "SA217-REPLY";
const NOT_FOUND: &str = "agent not found";
const AMBIGUOUS: &str = "ambiguous";

/// 讀完一個 HTTP 請求；POST 回（路徑, JSON body），其餘回 None。
fn read_request(stream: &mut TcpStream) -> Option<(String, Value)> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let path = head.strip_prefix("POST ")?.split(' ').next()?.to_string();
        let len: usize = head
            .to_ascii_lowercase()
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok().map(|body| (path, body));
        }
    }
    None
}

/// `/chat/completions`（agent-prompt）與 `/v1/messages`（主會話）各回對應格式。
fn reply_for(path: &str) -> Value {
    if path.ends_with("/chat/completions") {
        return json!({"id":"c1","object":"chat.completion","model":"stub",
            "choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":REPLY}}]});
    }
    json!({"id":"m1","type":"message","role":"assistant","model":"stub","content":[{"type":"text","text":"MAIN-REPLY"}],
        "stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}})
}

fn start_stub() -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (status, body) = match read_request(&mut stream) {
                Some((path, body)) => {
                    sink.lock().unwrap().push(body);
                    ("200 OK", reply_for(&path).to_string())
                }
                None => ("404 Not Found", "{}".to_string()),
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (port, requests)
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
    /// 這次執行送出的 POST。
    requests: Vec<Value>,
}

struct Sandbox {
    root: TempDir,
    port: u16,
    requests: Arc<Mutex<Vec<Value>>>,
}

impl Sandbox {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["home", "work", "tmp"] {
            std::fs::create_dir(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("home/settings.json"), "{}").unwrap();
        let (port, requests) = start_stub();
        Sandbox { root, port, requests }
    }

    fn run(&self, args: &[&str]) -> Run {
        let home = self.root.path().join("home");
        let before = self.requests.lock().unwrap().len();
        let mut cmd = assert_cmd::Command::new(env!("CARGO_BIN_EXE_ommd"));
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy().into_owned();
            if ["OMMD_", "OMD_", "ANTHROPIC_", "MODA_"].iter().any(|p| name.starts_with(p)) {
                cmd.env_remove(name);
            }
        }
        let out = cmd
            .args(args)
            .env("HOME", &home)
            .env("OMMD_MEMORY_DIR", home.join("memory"))
            .env("OMMD_SETTINGS_FILE", home.join("settings.json"))
            .env("OMMD_TMPDIR", self.root.path().join("tmp"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .current_dir(self.root.path().join("work"))
            .write_stdin("")
            .timeout(Duration::from_secs(60))
            .output()
            .expect("spawn ommd");
        Run {
            code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            requests: self.requests.lock().unwrap()[before..].to_vec(),
        }
    }

    /// 載入 `names` 各代理後執行 `agent-prompt <target> <prompt>`。
    fn ask(&self, names: &[&str], target: &str, prompt: &str) -> Run {
        self.run(&["--agents", &agents(names), "agent-prompt", target, prompt])
    }
}

/// 每個代理的 prompt 是 `SENTINEL<名稱>.`，可由請求內容辨識用了哪一個。
fn agents(names: &[&str]) -> String {
    let mut obj = Map::new();
    for n in names {
        obj.insert(
            n.to_string(),
            json!({"description":"d","prompt":format!("SENTINEL<{n}>.")}),
        );
    }
    Value::Object(obj).to_string()
}

fn assert_answered_by(run: &Run, name: &str, prompt: &str) {
    assert_eq!(run.code, Some(0), "stderr: {}", run.stderr);
    assert_eq!(run.requests.len(), 1, "stderr: {}", run.stderr);
    let body = run.requests[0].to_string();
    assert!(body.contains(&format!("SENTINEL<{name}>.")), "請求不含 {name} 的 prompt：{body}");
    assert_eq!(body.matches("SENTINEL<").count(), 1, "請求含其他代理的 prompt：{body}");
    assert!(body.contains(prompt), "請求不含提示詞：{body}");
    assert_eq!(run.stdout.trim(), REPLY);
    assert!(!run.stderr.contains("falling back"), "stderr: {}", run.stderr);
}

fn assert_rejected(run: &Run, code: i32) {
    assert_eq!(run.code, Some(code), "stdout: {} stderr: {}", run.stdout, run.stderr);
    assert!(run.requests.is_empty(), "不得送出請求：{:?}", run.requests);
    assert!(run.stdout.is_empty(), "stdout: {}", run.stdout);
}

fn assert_ambiguous(run: &Run, candidates: &str) {
    assert_rejected(run, 1);
    assert!(run.stderr.contains(AMBIGUOUS), "stderr: {}", run.stderr);
    assert!(!run.stderr.contains(NOT_FOUND), "stderr: {}", run.stderr);
    // 只列符合的名稱，且順序固定。
    assert!(run.stderr.trim_end().ends_with(&format!(": {candidates}")), "stderr: {}", run.stderr);
}

fn assert_not_found(run: &Run, target: &str) {
    assert_rejected(run, 1);
    assert!(run.stderr.contains(&format!("{NOT_FOUND}: '{target}'")), "stderr: {}", run.stderr);
    assert!(!run.stderr.contains(AMBIGUOUS), "stderr: {}", run.stderr);
}

/// AC-217-01。
#[test]
fn loaded_agent_answers_with_its_own_prompt() {
    let prompt = "檢查這段程式碼是否有漏洞";
    assert_answered_by(&Sandbox::new().ask(&["reviewer"], "reviewer", prompt), "reviewer", prompt);
}

/// AC-217-02：不存在，以及沒有載入。
#[test]
fn unknown_agent_is_not_found() {
    let sb = Sandbox::new();
    assert_not_found(&sb.ask(&["reviewer"], "nonexistent", "test"), "nonexistent");
    assert_not_found(&sb.run(&["agent-prompt", "reviewer", "test"]), "reviewer");
}

fn files_containing(dir: &Path, needle: &str) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            found.extend(files_containing(&path, needle));
        } else if kind.is_file() && String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains(needle) {
            found.push(path.display().to_string());
        }
    }
    found
}

/// AC-217-03：不進 memory，也不進主會話歷史（帶同一個 `--session-id` 也一樣）。
#[test]
fn answer_stays_out_of_memory_and_main_session() {
    const ID: &str = "11111111-2222-4333-8444-555555555555";
    let sb = Sandbox::new();
    let first = sb.run(&["--session-id", ID, "-p", "MAIN-FIRST"]);
    assert_eq!(first.code, Some(0), "stderr: {}", first.stderr);
    let memory = sb.run(&["memory", "list"]);
    assert_eq!(memory.code, Some(0), "stderr: {}", memory.stderr);

    let list = agents(&["reviewer"]);
    let asked = sb.run(&["--agents", &list, "--session-id", ID, "agent-prompt", "reviewer", "ASK-SECRET"]);
    assert_answered_by(&asked, "reviewer", "ASK-SECRET");

    assert_eq!(sb.run(&["memory", "list"]).stdout, memory.stdout);
    for needle in ["ASK-SECRET", REPLY] {
        assert_eq!(files_containing(sb.root.path(), needle), Vec::<String>::new(), "{needle}");
    }
    assert!(!files_containing(sb.root.path(), "MAIN-FIRST").is_empty(), "對照：主會話有落檔");

    let resumed = sb.run(&["--resume", ID, "-p", "MAIN-SECOND"]);
    let history = resumed.requests.first().expect("resume 請求")["messages"].to_string();
    assert!(history.contains("MAIN-FIRST") && history.contains("MAIN-SECOND"), "{history}");
    assert!(!history.contains("ASK-SECRET") && !history.contains(REPLY), "{history}");
}

/// AC-217-04：名稱與標籤（名稱的部分比對，不分大小寫）。
#[test]
fn name_and_label_reach_the_same_agent() {
    let sb = Sandbox::new();
    for target in ["sec-auditor", "SEC-Auditor", "AUDIT"] {
        assert_answered_by(&sb.ask(&["sec-auditor"], target, "probe"), "sec-auditor", "probe");
    }
}

/// AC-217-04：標籤符合兩個時列出候選；完整名稱仍可用。
#[test]
fn ambiguous_label_lists_candidates() {
    let sb = Sandbox::new();
    let names = ["sec-auditor", "code-auditor"];
    assert_ambiguous(&sb.ask(&names, "audit", "probe"), "code-auditor, sec-auditor");
    assert_answered_by(&sb.ask(&names, "sec-auditor", "probe"), "sec-auditor", "probe");
}

/// L2：只有大小寫不同的同名代理。
#[test]
fn names_differing_only_in_case() {
    let sb = Sandbox::new();
    let names = ["Auditor", "AUDITOR"];
    assert_ambiguous(&sb.ask(&names, "auditor", "probe"), "AUDITOR, Auditor");
    assert_answered_by(&sb.ask(&names, "Auditor", "probe"), "Auditor", "probe");
}

/// L2：空字串與只有空白視為缺少參數。
#[test]
fn blank_arguments_count_as_missing() {
    let sb = Sandbox::new();
    for blank in ["", "  ", "\t\n"] {
        for (target, prompt, missing) in [(blank, "probe", "<AGENT>"), ("reviewer", blank, "<PROMPT>")] {
            let run = sb.ask(&["reviewer"], target, prompt);
            assert_rejected(&run, 2);
            assert!(run.stderr.contains(missing), "{target:?} {prompt:?} stderr: {}", run.stderr);
        }
    }
}

/// `--json` 不需要位置參數，也不檢查它們。
#[test]
fn json_listing_is_unchanged() {
    let sb = Sandbox::new();
    let list = agents(&["reviewer"]);
    for extra in [&[][..], &["", ""][..]] {
        let mut args = vec!["--agents", list.as_str(), "agent-prompt", "--json"];
        args.extend_from_slice(extra);
        let run = sb.run(&args);
        assert_eq!(run.code, Some(0), "stderr: {}", run.stderr);
        assert!(run.requests.is_empty());
        let types: Vec<Value> = serde_json::from_str(&run.stdout).expect("JSON");
        assert!(types.iter().any(|t| t["name"] == "reviewer" && t["prompt"] == "SENTINEL<reviewer>."));
    }
}

/// L2：`--agents` 內容錯誤時，`agent-prompt` 以 1 結束，不送任何模型請求（A.3 / NFR-035-01）。
#[test]
fn broken_agents_payload_still_fails() {
    let sb = Sandbox::new();
    for payload in ["{not json", r#"[{"description":"no name"}]"#, "42"] {
        let run = sb.run(&["--agents", payload, "agent-prompt", "reviewer", "probe"]);
        assert_eq!(run.code, Some(1), "stdout: {} stderr: {}", run.stdout, run.stderr);
        assert!(
            run.stderr.contains("Error: Invalid --agents configuration:"),
            "stderr: {}",
            run.stderr
        );
        assert!(run.requests.is_empty(), "不得送出請求：{:?}", run.requests);
        assert!(run.stdout.is_empty(), "stdout: {}", run.stdout);
    }
}

fn tool_names(request: &Value) -> Vec<String> {
    let tools = request["tools"].as_array().cloned().unwrap_or_default();
    let mut names: Vec<String> = tools
        .iter()
        .filter_map(|t| t["function"]["name"].as_str().or(t["name"].as_str()).map(str::to_string))
        .collect();
    names.sort();
    names
}

/// FR-217-06：只提供目標代理 `tools` 清單內的工具。
#[test]
fn target_agent_tools_are_enforced() {
    let sb = Sandbox::new();
    let limited = json!({"reviewer":{"description":"d","prompt":"P","tools":["Read","Grep"]}}).to_string();
    let run = sb.run(&["--agents", &limited, "agent-prompt", "reviewer", "probe"]);
    assert_eq!(run.requests.len(), 1, "stderr: {}", run.stderr);
    assert_eq!(tool_names(&run.requests[0]), ["grep", "read"]);

    let open = sb.ask(&["reviewer"], "reviewer", "probe");
    assert!(tool_names(&open.requests[0]).contains(&"bash".to_string()), "對照：沒有清單時有 bash");
}
