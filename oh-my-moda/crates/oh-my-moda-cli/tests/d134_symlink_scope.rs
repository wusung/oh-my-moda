//! D-134：`-p --permission-mode acceptEdits` 不得經符號連結寫入或刪除工作目錄外的檔案。
//! 127.0.0.1 stub＋假 token；HOME、cwd 與「外部」目錄都在同一個 tempdir 內。

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{Command, Stdio};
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

/// 第一輪送出 `calls`（工具名, 參數），之後回純文字。
fn start_stub(calls: Vec<(&'static str, Value)>) -> (u16, Arc<Mutex<Vec<Value>>>) {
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
                let (content, stop) = if log.len() == 1 {
                    let uses = calls.iter().enumerate().map(|(i, (n, a))| json!({"type":"tool_use","id":format!("t{i}"),"name":n,"input":a}));
                    (uses.collect::<Vec<_>>(), "tool_use")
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

impl Env {
    fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-d134-").tempdir().unwrap();
        let env = Env { base };
        for dir in ["home", "proj/real", "outside", "extra"] {
            std::fs::create_dir_all(env.path(dir)).unwrap();
        }
        std::fs::write(env.path("proj/a.txt"), "A").unwrap();
        std::fs::write(env.path("outside/victim"), "KEEP").unwrap();
        env
    }
    fn path(&self, rel: &str) -> PathBuf {
        self.base.path().join(rel)
    }
    fn link(&self, target: &str, name: &str) {
        symlink(target, self.path(name)).unwrap();
    }
    /// 執行一次 `-p`，回傳每個工具呼叫的（內容, is_error）。
    fn run(&self, extra: &[&str], calls: Vec<(&'static str, Value)>) -> Vec<(String, bool)> {
        let count = calls.len();
        let (port, requests) = start_stub(calls);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for key in ["OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMMD_NONINTERACTIVE"] {
            cmd.env_remove(key);
        }
        let out = cmd
            .args(extra)
            .args(["--permission-mode", "acceptEdits", "--print", "test"])
            .current_dir(self.path("proj"))
            .env("HOME", self.path("home"))
            .env("OMMD_MEMORY_DIR", self.path("home/memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
        let requests = requests.lock().unwrap();
        let messages = requests.get(1).expect("follow-up request")["messages"].as_array().unwrap().clone();
        let results: Vec<_> = messages
            .iter()
            .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
            .filter(|b| b["type"] == "tool_result")
            .map(|b| (b["content"].to_string(), b["is_error"] == true))
            .collect();
        assert_eq!(results.len(), count, "{results:?}");
        results
    }
    fn outside_entries(&self) -> Vec<String> {
        let read = std::fs::read_dir(self.path("outside")).unwrap();
        read.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
    }
}

fn write(path: &str) -> (&'static str, Value) {
    ("write", json!({ "path": path, "content": "X" }))
}

fn bash(command: &str) -> (&'static str, Value) {
    ("bash", json!({ "command": command }))
}

/// AC 1：五種情況都被拒絕，外部目錄沒有任何變動。
#[test]
fn links_to_outside_are_denied() {
    let env = Env::new();
    env.link("../outside", "proj/lnk");
    env.link("../outside/new", "proj/dl");
    let calls = vec![write("dl"), bash("touch dl"), bash("touch lnk/g"), bash("cp a.txt lnk/victim"), bash("rm lnk/victim")];
    let results = env.run(&[], calls);
    assert!(results.iter().all(|(_, err)| *err), "{results:?}");
    assert_eq!(env.outside_entries(), ["victim"], "{results:?}");
    assert_eq!(std::fs::read_to_string(env.path("outside/victim")).unwrap(), "KEEP");
}

/// AC 2：指向工作目錄內的檔案、目錄、懸空連結仍自動放行。
#[test]
fn links_inside_are_allowed() {
    let env = Env::new();
    env.link("a.txt", "proj/f");
    env.link("real", "proj/d");
    env.link("real/w-new", "proj/dw");
    env.link("real/t-new", "proj/dt");
    let calls = vec![write("f"), write("d/w"), write("dw"), bash("touch f"), bash("touch d/t"), bash("touch dt")];
    let results = env.run(&[], calls);
    assert!(results.iter().all(|(_, err)| !err), "{results:?}");
    for name in ["w", "t", "w-new", "t-new"] {
        assert!(env.path("proj/real").join(name).exists(), "{name}: {results:?}");
    }
    assert_eq!(std::fs::read_to_string(env.path("proj/a.txt")).unwrap(), "X");
}

/// AC 4：連結迴圈由權限層拒絕，不是等工具執行失敗。
#[test]
fn link_loops_are_denied() {
    let env = Env::new();
    env.link("l2", "proj/l1");
    env.link("l1", "proj/l2");
    let results = env.run(&[], vec![write("l1"), bash("touch l1")]);
    for (text, err) in &results {
        // 無法解析的路徑回到詢問；-p 無核准者，因此拒絕（FR-153-32、FR-304-02）
        assert!(*err && text.contains("cannot be resolved") && text.contains("not granted"), "{results:?}");
    }
}

/// AC 7：`--add-dir` 目錄內放行；經其中的外部連結不放行。
#[test]
fn add_dir_follows_links_too() {
    let env = Env::new();
    env.link("../outside", "extra/lnk");
    let extra = env.path("extra");
    let extra = extra.to_str().unwrap();
    let calls = vec![bash(&format!("touch {extra}/ok")), bash("touch ../extra/ok2"), bash(&format!("touch {extra}/lnk/bad"))];
    let results = env.run(&["--add-dir", extra], calls);
    assert_eq!(results.iter().map(|r| r.1).collect::<Vec<_>>(), [false, false, true], "{results:?}");
    assert!(env.path("extra/ok").exists() && env.path("extra/ok2").exists());
    assert_eq!(env.outside_entries(), ["victim"]);
}
