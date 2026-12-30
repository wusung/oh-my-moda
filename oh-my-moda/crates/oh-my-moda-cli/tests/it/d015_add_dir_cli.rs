//! SA-015（REQ-015）：`ommd --add-dir` 端到端。127.0.0.1 stub Messages API＋假 token；
//! HOME、cwd 與額外目錄皆為 tempdir。

use crate::d214_support::Term;
use crate::d217_support::{stub::Stub, Sandbox};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// 讀一個 HTTP 請求，回傳（是否 GET, body）。
fn read_request(stream: &TcpStream) -> (bool, String) {
    let mut reader = BufReader::new(stream);
    let (mut first, mut len) = (String::new(), 0usize);
    let _ = reader.read_line(&mut first);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    (first.starts_with("GET "), String::from_utf8_lossy(&body).into_owned())
}

/// 第一輪對 `reads` 各發一個 read 工具呼叫，之後回純文字。
fn start_stub(reads: Vec<PathBuf>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (is_get, body) = read_request(&stream);
            let (status, reply) = if is_get {
                ("404 Not Found", json!({}))
            } else {
                let mut log = log.lock().unwrap();
                log.push(serde_json::from_str(&body).expect("json body"));
                let (content, stop) = if log.len() == 1 && !reads.is_empty() {
                    let calls = reads.iter().enumerate().map(|(i, p)| json!({"type":"tool_use","id":format!("t{i}"),"name":"read","input":{"path":p}}));
                    (calls.collect::<Vec<_>>(), "tool_use")
                } else {
                    (vec![json!({"type":"text","text":"FINAL"})], "end_turn")
                };
                ("200 OK", json!({"id":"m","type":"message","role":"assistant","model":"moda","content":content,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}))
            };
            let reply = reply.to_string();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (port, requests)
}

struct Env {
    base: TempDir,
}

struct Run {
    out: Output,
    requests: Vec<Value>,
}

impl Env {
    fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-d015-").tempdir().unwrap();
        for dir in ["home", "cwd", "extra1/sub", "extra2"] {
            std::fs::create_dir_all(base.path().join(dir)).unwrap();
        }
        std::fs::write(base.path().join("extra1/sub/a.txt"), "MARK-ONE").unwrap();
        std::fs::write(base.path().join("extra2/b.txt"), "MARK-TWO").unwrap();
        Env { base }
    }
    fn path(&self, rel: &str) -> PathBuf {
        self.base.path().join(rel)
    }
    fn files(&self) -> Vec<PathBuf> {
        vec![self.path("extra1/sub/a.txt"), self.path("extra2/b.txt")]
    }
    fn run(&self, args: &[&str], reads: Vec<PathBuf>) -> Run {
        let (port, requests) = start_stub(reads);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for key in ["OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMMD_NONINTERACTIVE"] {
            cmd.env_remove(key);
        }
        let out = cmd
            .args(args)
            .current_dir(self.path("cwd"))
            .env("HOME", self.path("home"))
            .env("OMMD_MEMORY_DIR", self.path("home/memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        let run = Run { out, requests };
        assert!(run.out.status.success(), "stderr: {}", run.stderr());
        run
    }
}

impl Run {
    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.out.stderr).into_owned()
    }
    fn stdout(&self) -> String {
        String::from_utf8_lossy(&self.out.stdout).into_owned()
    }
    /// 工具執行後送回模型的對話內容。
    fn tool_results(&self) -> String {
        self.requests.get(1).expect("follow-up request")["messages"].to_string()
    }
    fn system(&self) -> String {
        self.requests[0]["system"].to_string()
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn without_flag_outside_reads_are_denied() {
    let env = Env::new();
    let results = env.run(&["--print", "test"], env.files()).tool_results();
    assert!(!results.contains("MARK-ONE") && !results.contains("MARK-TWO"), "{results}");
}

/// AC-015-01／AC-015-02：單一與多個目錄（含子目錄）；只開放列出的目錄。
#[test]
fn listed_directories_are_readable() {
    let env = Env::new();
    let (one, two) = (env.path("extra1"), env.path("extra2"));
    let results = env.run(&["--add-dir", s(&one), "--print", "test"], env.files()).tool_results();
    assert!(results.contains("MARK-ONE") && !results.contains("MARK-TWO"), "{results}");
    let results = env.run(&["--add-dir", s(&one), s(&two), "--print", "test"], env.files()).tool_results();
    assert!(results.contains("MARK-ONE") && results.contains("MARK-TWO"), "{results}");
}

/// AC-015-03：無效目錄只警告一次（即使有多次工具呼叫），其餘目錄照常生效。
#[test]
fn missing_directory_warns_once_and_continues() {
    let env = Env::new();
    let run = env.run(&["--add-dir", "../nope", "../extra1", "--print", "test"], env.files());
    assert_eq!(run.stderr().matches("--add-dir: ignoring '../nope'").count(), 1, "{}", run.stderr());
    assert!(run.stdout().contains("FINAL"));
    assert!(run.tool_results().contains("MARK-ONE"), "relative path must resolve against the launch cwd");
}

/// AC-015-04：`--bare` 載入 --add-dir 目錄的 CLAUDE.md；非 bare 不載入（對標 Claude Code）。
#[test]
fn bare_loads_instructions_from_added_directory() {
    let env = Env::new();
    std::fs::write(env.path("extra1/CLAUDE.md"), "MARK-CLAUDE-MD").unwrap();
    std::os::unix::fs::symlink("CLAUDE.md", env.path("extra1/AGENTS.md")).unwrap();
    let dir = env.path("extra1");
    let system = env.run(&["--bare", "--add-dir", s(&dir), "--print", "test"], vec![]).system();
    assert_eq!(system.matches("MARK-CLAUDE-MD").count(), 1, "{system}");
    let system = env.run(&["--add-dir", s(&dir), "--print", "test"], vec![]).system();
    assert!(!system.contains("MARK-CLAUDE-MD"), "{system}");
}

/// AC-015-05：互動模式 `/permissions` 列出額外工作目錄，不送模型（`-p` 下 `/permissions` 已改為 `Unavailable`，REQ-296 第 2 批）。
#[test]
fn permissions_lists_added_directories() {
    let env = Env::new();
    let dir = env.path("extra1").canonicalize().unwrap();
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    let mut term = Term::start(&sb, port, (120, 60), &["--add-dir", s(&dir)]);
    term.send("/permissions\r");
    term.wait("額外工作目錄", |s| {
        s.lines().iter().any(|l| l.contains(&format!("額外工作目錄（--add-dir）：{}", dir.display())))
    });
    assert_eq!(stub.received(), 0, "/permissions must not call the model");
}
