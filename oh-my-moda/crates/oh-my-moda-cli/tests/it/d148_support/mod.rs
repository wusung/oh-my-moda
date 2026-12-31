//! D-148（REQ-298 階段 A）端到端測試共用：127.0.0.1 stub、假 token、隔離 HOME 與假檔案。
//!
//! 目錄：H＝`<base>/home`、P＝`<base>/home/proj`（工作目錄）、O＝`<base>/o`（外部目錄）。
//! 字串中的 `<P>`、`<O>`、`<H>`：工具參數代入完整絕對路徑；規則代入不含開頭斜線的路徑（同 REQ-298）。
#![allow(dead_code)]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

pub const SECRET: &str = "TOPSECRET-VALUE";
/// `secret.txt` 的七種寫法（REQ-298 AC 共同要求；P 在 H 之下）。
pub const SEVEN: [&str; 7] =
    ["secret.txt", "./secret.txt", "<P>/secret.txt", "sub/../secret.txt", ".//secret.txt", "<P>//secret.txt", "~/proj/secret.txt"];
/// PM 表一的三種寫法。
pub const THREE: [&str; 3] = ["secret.txt", "./secret.txt", "<P>/secret.txt"];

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

/// 第一輪送出全部 `calls`，之後回純文字。
fn start_stub(calls: Vec<(String, Value)>) -> (u16, Arc<Mutex<Vec<Value>>>) {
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
                log.push(serde_json::from_str(&body).unwrap_or(Value::Null));
                let (content, stop) = if log.len() == 1 {
                    let uses = calls.iter().enumerate();
                    let uses = uses.map(|(i, (n, a))| json!({"type":"tool_use","id":format!("t{i}"),"name":n,"input":a}));
                    (uses.collect::<Vec<_>>(), "tool_use")
                } else {
                    (vec![json!({"type":"text","text":"FINAL"})], "end_turn")
                };
                ("200 OK", json!({"id":"m","type":"message","role":"assistant","model":"moda","content":content,
                    "stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}))
            };
            let reply = reply.to_string();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (port, requests)
}

/// 等子行程結束；逾時就結束它並回 `None`，避免測試卡住時占用編譯名額。
fn wait_or_kill(mut child: Child) -> Option<ExitStatus> {
    let deadline = Instant::now() + Duration::from_secs(120);
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("wait ommd") {
            return Some(status);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

pub struct Env {
    base: TempDir,
    /// 啟動目錄未受信任（D-114）。
    pub untrusted: bool,
}

/// 一次執行的結果：各工具呼叫的（內容, is_error）與 stderr。
pub struct Run {
    pub results: Vec<(String, bool)>,
    pub stderr: String,
}

impl Run {
    pub fn denied(&self, i: usize) -> bool {
        self.results[i].1 && self.results[i].0.contains("permission denied")
    }
    /// 啟動警告中提到 `rule` 的行數。
    pub fn warnings(&self, rule: &str) -> usize {
        self.stderr.lines().filter(|l| l.contains("warning") && l.contains(&format!("'{rule}'"))).count()
    }
}

impl Env {
    pub fn new() -> Self {
        let env = Env { base: tempfile::Builder::new().prefix("ommd-d148-").tempdir().unwrap(), untrusted: false };
        for (path, text) in [
            ("<P>/secret.txt", SECRET),
            ("<P>/ok.txt", "TOP-OK"),
            ("<P>/sub/a.txt", "TOP-A"),
            ("<P>/sub/deep/secret.txt", SECRET),
            ("<P>/secrets/k.txt", SECRET),
            ("<O>/secret.txt", SECRET),
            ("<H>/secret.txt", SECRET),
        ] {
            env.put(path, text);
        }
        std::fs::create_dir_all(env.path("<B>/tmp")).unwrap();
        env
    }

    /// 代入路徑參數（完整絕對路徑）。
    pub fn fill(&self, s: &str) -> String {
        let base = self.base.path().canonicalize().unwrap().display().to_string();
        let s = s.replace("<P>", &format!("{base}/home/proj")).replace("<O>", &format!("{base}/o"));
        s.replace("<H>", &format!("{base}/home")).replace("<B>", &base)
    }

    /// 代入規則（路徑不含開頭的斜線）。
    pub fn rule(&self, s: &str) -> String {
        let bare = |tag: &str| self.fill(tag).trim_start_matches('/').to_string();
        s.replace("<P>", &bare("<P>")).replace("<O>", &bare("<O>")).replace("<H>", &bare("<H>"))
    }

    pub fn path(&self, s: &str) -> PathBuf {
        PathBuf::from(self.fill(s))
    }

    pub fn put(&self, path: &str, text: &str) {
        let p = self.path(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    pub fn get(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.path(path)).ok()
    }

    pub fn settings_file(&self) -> String {
        self.fill("<H>/.ommd/settings.json")
    }

    /// managed 設定檔；測試有建立時才使用。
    fn managed(&self) -> Option<PathBuf> {
        Some(self.path("<B>/managed/settings.json")).filter(|file| file.exists())
    }

    /// 建立符號連結；`target` 照字面寫入（只代入 `<P>` 等）。
    pub fn link(&self, target: &str, name: &str) {
        let name = self.path(name);
        std::fs::create_dir_all(name.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(self.fill(target), name).unwrap();
    }

    /// 以使用者層設定 `permissions` 執行一次 `ommd -p`；規則內的 `<P>` 等會代入。
    pub fn run(&self, permissions: Value, extra: &[&str], calls: &[(&str, Value)]) -> Run {
        self.run_from("<P>", permissions, extra, calls)
    }

    /// 同上，從 `start` 啟動；`PWD` 照 shell 的慣例設為 `start`（可能經過連結）。
    pub fn run_from(&self, start: &str, permissions: Value, extra: &[&str], calls: &[(&str, Value)]) -> Run {
        let mut permissions = permissions;
        for list in ["allow", "ask", "deny"] {
            for r in permissions.get_mut(list).and_then(Value::as_array_mut).into_iter().flatten() {
                *r = json!(self.rule(r.as_str().unwrap()));
            }
        }
        self.put("<H>/.ommd/settings.json", &json!({ "permissions": permissions }).to_string());
        let calls: Vec<(String, Value)> = calls
            .iter()
            .map(|(name, args)| {
                let mut args = args.clone();
                for v in args.as_object_mut().unwrap().values_mut() {
                    *v = json!(self.fill(v.as_str().unwrap()));
                }
                (name.to_string(), args)
            })
            .collect();
        let n = calls.len();
        let (port, requests) = start_stub(calls);
        let extra: Vec<String> = extra.iter().map(|a| self.fill(a)).collect();
        let log = |name: &str| self.path(&format!("<B>/{name}.log"));
        let child = Command::new(env!("CARGO_BIN_EXE_ommd"))
            .args(["-p", "go", "--tools", "read,write,edit,grep,glob,bash"])
            .args(extra)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("<H>"))
            .env("OMMD_TMPDIR", self.path("<B>/tmp"))
            .env("OMMD_MEMORY_DIR", self.path("<B>/memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .envs((!self.untrusted).then_some(("OMMD_TRUST_WORKSPACE", "1"))) // D-114：測試目錄都未受信任
            .envs(self.managed().map(|file| ("OMMD_MANAGED_SETTINGS_FILE", file)))
            .env("PWD", self.path(start))
            .current_dir(self.path(start))
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(log("stdout")).unwrap())
            .stderr(std::fs::File::create(log("stderr")).unwrap())
            .spawn()
            .expect("spawn ommd");
        let status = wait_or_kill(child);
        let stderr = String::from_utf8_lossy(&std::fs::read(log("stderr")).unwrap()).into_owned();
        assert!(status.is_some_and(|s| s.success()), "ommd failed ({status:?}; None = timeout): {stderr}");
        let requests = requests.lock().unwrap();
        let blocks: Vec<Value> = requests.last().unwrap()["messages"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
            .collect();
        let result = |i: usize| {
            let id = format!("t{i}");
            let b = blocks.iter().find(|b| b["type"] == "tool_result" && b["tool_use_id"] == id.as_str());
            let b = b.unwrap_or_else(|| panic!("no result {id}: {blocks:?}\n{stderr}"));
            (b["content"].as_str().unwrap_or_default().to_string(), b["is_error"].as_bool().unwrap_or(false))
        };
        Run { results: (0..n).map(result).collect(), stderr }
    }

    /// bypassPermissions 加上 `deny`。
    pub fn deny(&self, rules: &[&str], calls: &[(&str, Value)]) -> Run {
        self.run(json!({"defaultMode": "bypassPermissions", "deny": rules}), &[], calls)
    }

    /// 沒有規則的對照組：每個呼叫都要成功。
    pub fn control(&self, calls: &[(&str, Value)]) -> Run {
        let run = self.deny(&[], calls);
        for (i, (text, is_error)) in run.results.iter().enumerate() {
            assert!(!is_error, "對照組 {:?} 應成功：{text}", calls[i]);
        }
        run
    }
}

pub fn read(path: &str) -> (&'static str, Value) {
    ("read", json!({ "path": path }))
}
pub fn write(path: &str) -> (&'static str, Value) {
    ("write", json!({"path": path, "content": "CHANGED"}))
}
pub fn edit(path: &str) -> (&'static str, Value) {
    ("edit", json!({"path": path, "old_string": SECRET, "new_string": "CHANGED"}))
}
pub fn grep(path: &str) -> (&'static str, Value) {
    ("grep", json!({"pattern": "TOP", "path": path}))
}
pub fn glob(pattern: &str) -> (&'static str, Value) {
    ("glob", json!({ "pattern": pattern }))
}
