//! SA-172：兩個 block 鍵的端對端行為（懸空連結、glob／grep 不洩漏、local 層、scratchpad、恢復後錯誤標記）。
//! 127.0.0.1 stub＋假 token；HOME、cwd 與「外部」目錄都在同一個 tempdir 內。
#![cfg(unix)]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const READS: &str = "blockReadsOutsideWorkingDirectories";
const WRITES: &str = "blockWritesOutsideWorkingDirectories";
const SESSION: &str = "11111111-2222-4333-8444-555555555555";
const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];
const MANUAL: [&str; 2] = ["--permission-mode", "manual"];

type Call = (&'static str, Value);
/// 由第一則請求取得本會話 scratchpad 後產生工具呼叫（`-p` 每次使用新的會話）。
type Plan = Box<dyn Fn(&str) -> Vec<Call> + Send>;

/// 系統提示中的 scratchpad 絕對路徑。
fn scratchpad_in(body: &str) -> String {
    let end = body.find("/scratchpad").map_or(0, |i| i + "/scratchpad".len());
    let start = body[..end].rfind([' ', '`', '"', '\n']).map_or(0, |i| i + 1);
    body[start..end].trim_start_matches("\\n").to_string()
}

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

/// 第一輪送出 `plan` 的呼叫（沒有時直接回文字），之後回純文字。
fn start_stub(plan: Plan) -> (u16, Arc<Mutex<Vec<Value>>>) {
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
                let calls = if log.len() == 1 { plan(&scratchpad_in(&body)) } else { Vec::new() };
                let (content, stop) = if !calls.is_empty() {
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

struct Env(TempDir);

impl Env {
    /// 兩個鍵寫在 `proj/<settings>`；`proj/link` 指向含 `g.txt` 的外部目錄。
    fn new(settings: &str) -> Self {
        let env = Env(tempfile::Builder::new().prefix("ommd-sa172-").tempdir().unwrap());
        for dir in ["home", "proj/.claude", "proj/sub", "out", "tmp"] {
            std::fs::create_dir_all(env.at(dir)).unwrap();
        }
        env.put("proj/a.txt", "FIND in\n");
        env.put("proj/sub/b.txt", "FIND in\n");
        env.put("out/g.txt", "FIND out\n");
        env.put(settings, &json!({"permissions": {READS: true, WRITES: true}}).to_string());
        symlink(env.at("out"), env.at("proj/link")).unwrap();
        env
    }
    fn at(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }
    fn abs(&self, rel: &str) -> String {
        self.at(rel).to_str().unwrap().to_string()
    }
    fn put(&self, rel: &str, text: &str) {
        std::fs::write(self.at(rel), text).unwrap();
    }
    /// 執行一次 `-p`，回傳最後一則請求中每個工具結果的（文字, is_error）。
    fn run(&self, args: &[&str], calls: Vec<Call>) -> Vec<(String, bool)> {
        self.run_plan(args, Box::new(move |_| calls.clone()))
    }
    fn run_plan(&self, args: &[&str], plan: Plan) -> Vec<(String, bool)> {
        let (port, requests) = start_stub(plan);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for key in ["OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE", "OMMD_NONINTERACTIVE", "OMMD_SCRATCHPAD_DIR"] {
            cmd.env_remove(key);
        }
        let out = cmd
            .args(args)
            .args(["--print", "test"])
            .current_dir(self.at("proj"))
            .env("HOME", self.at("home"))
            .env("TMPDIR", self.at("tmp"))
            .env("OMMD_TMPDIR", self.at("tmp"))
            .env("OMMD_MEMORY_DIR", self.at("home/memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
        let requests = requests.lock().unwrap();
        let messages = requests.last().expect("request")["messages"].as_array().unwrap().clone();
        messages
            .iter()
            .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
            .filter(|b| b["type"] == "tool_result")
            .map(|b| (b["content"].to_string(), b["is_error"] == true))
            .collect()
    }
}

fn write(path: &str) -> Call {
    ("write", json!({"path": path, "content": "X"}))
}
fn read(path: &str) -> Call {
    ("read", json!({ "path": path }))
}
fn edit(path: &str) -> Call {
    ("edit", json!({"path": path, "old_string": "FIND", "new_string": "HACK"}))
}

#[track_caller]
fn assert_denied(results: &[(String, bool)], key: &str) {
    for (i, (text, err)) in results.iter().enumerate() {
        assert!(*err && text.contains(key), "#{i}: {results:#?}");
    }
}

/// AC-172-15、18：懸空連結（單層、兩層、目錄連結＋新檔名）都不得寫到外部；鍵只寫在 local 層。
#[test]
fn dangling_links_never_write_outside() {
    let env = Env::new("proj/.claude/settings.local.json");
    symlink(env.at("out/new"), env.at("proj/dang")).unwrap();
    symlink("dang", env.at("proj/dang2")).unwrap();
    symlink("made", env.at("proj/inner")).unwrap();
    let results = env.run(&BYPASS, vec![write("dang"), write("dang2"), write("link/n.txt"), edit("link/g.txt"), edit("dang"), write("inner")]);
    assert_eq!(results.len(), 6);
    assert_denied(&results[..5], WRITES);
    assert!(!results[5].1, "{results:#?}");
    assert!(env.at("proj/made").exists());
    assert_eq!(std::fs::read_dir(env.at("out")).unwrap().count(), 1);
    assert_eq!(std::fs::read_to_string(env.at("out/g.txt")).unwrap(), "FIND out\n");
    assert_denied(&env.run(&BYPASS, vec![read("link/g.txt"), read(&env.abs("out/g.txt"))]), READS);
}

/// AC-172-08：權限 000 的目錄與連結迴圈一律 fail-closed，訊息含鍵名。
#[test]
fn unresolvable_paths_fail_closed() {
    let env = Env::new("proj/.claude/settings.json");
    symlink("l2", env.at("proj/l1")).unwrap();
    symlink("l1", env.at("proj/l2")).unwrap();
    let locked = env.at("proj/np");
    std::fs::create_dir_all(locked.join("sub")).unwrap();
    std::fs::set_permissions(&locked, PermissionsExt::from_mode(0o000)).unwrap();
    let is_root = std::fs::read_dir(&locked).is_ok();
    let mut calls = vec![write("l1")];
    if !is_root {
        calls.extend([write("np/x.txt"), write("np/sub/x.txt")]);
    }
    let results = env.run(&BYPASS, calls);
    std::fs::set_permissions(&locked, PermissionsExt::from_mode(0o700)).unwrap();
    assert_denied(&results, WRITES);
    assert_denied(&results, "fail-closed");
}

/// AC-172-17：直接指定外部時拒絕；其餘列舉與搜尋不出現外部檔名。
#[test]
fn glob_and_grep_do_not_leak_outside_names() {
    let env = Env::new("proj/.claude/settings.json");
    symlink(env.at("out/g.txt"), env.at("proj/file_link")).unwrap();
    let glob = |p: &str| ("glob", json!({ "pattern": p }));
    let grep = |p: &str| ("grep", json!({"pattern": "FIND", "path": p}));
    let outside = env.run(&BYPASS, vec![glob("link/*"), glob(&env.abs("out/*")), grep("link"), grep("file_link")]);
    assert_eq!(outside.len(), 4);
    assert_denied(&outside, READS);
    let inside = env.run(&BYPASS, vec![glob("**/*"), glob("*/*"), glob("*/../../out/*"), grep(".")]);
    assert_eq!(inside.len(), 4);
    for (text, err) in outside.iter().chain(&inside) {
        assert!(!text.contains("g.txt"), "{text}");
        assert!(!text.contains("FIND out"), "{text} {err}");
    }
    assert!(inside.iter().all(|r| !r.1), "{inside:#?}");
    assert!(inside[0].0.contains("a.txt") && inside[1].0.contains("b.txt"), "{inside:#?}");
    assert!(inside[3].0.contains("a.txt") && inside[3].0.contains("b.txt"), "{inside:#?}");
}

/// AC-172-19：本會話 scratchpad 可讀寫；離開它的路徑、其他會話與 deny 規則仍拒絕。
#[test]
fn session_scratchpad_is_usable_under_both_blocks() {
    let env = Env::new("proj/.claude/settings.json");
    for mode in [BYPASS, MANUAL] {
        let out = env.at("out");
        let results = env.run_plan(&mode, Box::new(move |pad| {
            let p = |rel: &str| format!("{pad}/{rel}");
            std::fs::write(p("n.txt"), "FIND pad\n").unwrap();
            symlink(&out, p("dir")).unwrap();
            symlink(out.join("new"), p("dang")).unwrap();
            let other = PathBuf::from(pad).parent().unwrap().with_file_name("other").join("scratchpad");
            std::fs::create_dir_all(&other).unwrap();
            vec![
                write(&p("w.txt")),
                read(&p("n.txt")),
                edit(&p("n.txt")),
                ("glob", json!({"pattern": p("*")})),
                ("grep", json!({"pattern": "HACK", "path": pad})),
                write(&p("../../x")),
                write(&p("dir/x")),
                write(&p("dang")),
                write(other.join("x").to_str().unwrap()),
            ]
        }));
        assert_eq!(results.len(), 9, "{mode:?} {results:#?}");
        assert!(results[..5].iter().all(|r| !r.1), "{mode:?} {results:#?}");
        assert!(results[3].0.contains("n.txt") && !results[3].0.contains("dang"), "{results:#?}");
        assert!(results[4].0.contains("HACK pad"), "{results:#?}");
        assert_denied(&results[5..], WRITES);
        assert_eq!(std::fs::read_dir(env.at("out")).unwrap().count(), 1);
    }
    let results = env.run_plan(&["--disallowed-tools", "Write"], Box::new(|pad| vec![write(&format!("{pad}/w.txt"))]));
    assert!(results.len() == 1 && results[0].1, "{results:#?}");
}

/// AC-172-13：`--resume` 後送出的歷史保留錯誤標記與訊息（封鎖拒絕與一般工具錯誤），成功者不受影響。
#[test]
fn error_flag_survives_resume() {
    let env = Env::new("proj/.claude/settings.json");
    let args = |flag| [&[flag, SESSION][..], &BYPASS[..]].concat();
    let before = env.run(&args("--session-id"), vec![read(&env.abs("out/g.txt")), read("missing.txt"), read("a.txt")]);
    assert_eq!(before.iter().map(|r| r.1).collect::<Vec<_>>(), [true, true, false], "{before:#?}");
    assert!(before[0].0.contains(READS));
    assert_eq!(env.run(&args("--resume"), vec![]), before);
}
