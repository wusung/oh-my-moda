//! REQ-197 整合測試：以真實執行檔驗證停用警告、符號連結、保留期清理與 `--help`
//! （AC-197-03／06／07／09）。模型為本機 stub；HOME 與 OMMD_TMPDIR 都在暫存目錄內。
#![cfg(unix)]

use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

const WARNING: &str = "warning: scratchpad";

/// 讀完一個 HTTP 請求，回傳 (請求行, body)。
fn read_request(stream: &mut TcpStream) -> (String, String) {
    let (mut buf, mut chunk) = (Vec::new(), [0u8; 8192]);
    loop {
        let text = String::from_utf8_lossy(&buf).into_owned();
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let len = head.to_lowercase().lines().find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())).unwrap_or(0);
            if body.len() >= len {
                return (head.lines().next().unwrap_or("").to_string(), body.to_string());
            }
        }
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => buf.extend_from_slice(&chunk[..n]),
            _ => return (String::new(), String::new()),
        }
    }
}

/// 固定回 `STUB-DONE` 的 Messages API；記錄收到的請求 body。
fn start_stub() -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let log = bodies.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let log = log.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let (line, body) = read_request(&mut stream);
                let (status, reply) = if line.starts_with("POST") && line.contains("/v1/messages") {
                    log.lock().unwrap().push(body);
                    ("200 OK", r#"{"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"STUB-DONE"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#)
                } else {
                    ("404 Not Found", "{}")
                };
                let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
            });
        }
    });
    (url, bodies)
}

struct Env {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    url: String,
    bodies: Arc<Mutex<Vec<String>>>,
}

impl Env {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        for d in ["home", "tmp", "proj"] {
            fs::create_dir(root.join(d)).unwrap();
        }
        fs::write(root.join("settings.json"), r#"{"cleanupPeriodDays": 1}"#).unwrap();
        let (url, bodies) = start_stub();
        Self { _tmp: tmp, root, url, bodies }
    }

    fn tree(&self) -> PathBuf {
        self.root.join("tmp").join(format!("ommd-{}", unsafe { libc::getuid() }))
    }

    fn sessions(&self) -> PathBuf {
        self.root.join("home/.moda/sessions")
    }

    fn run(&self, tmpdir: &Path, args: &[&str], stdin: &str) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for (key, _) in std::env::vars().filter(|(k, _)| k.starts_with("OMMD_") || k.starts_with("MODA_") || k.starts_with("ANTHROPIC_")) {
            cmd.env_remove(key);
        }
        let mut child = cmd
            .current_dir(self.root.join("proj"))
            .env("HOME", self.root.join("home"))
            .env("OMMD_TMPDIR", tmpdir)
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_BASE_URL", &self.url)
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        child.wait_with_output().unwrap()
    }

    /// `-p` 執行一次，回傳 (session id, 該 session 的 `<session-id>` 目錄)。
    fn print_session(&self) -> (String, PathBuf) {
        let before = self.pads();
        let out = self.run(&self.root.join("tmp"), &["-p", "hi"], "");
        assert!(out.status.success(), "{}", stderr(&out));
        let new: Vec<PathBuf> = self.pads().into_iter().filter(|p| !before.contains(p)).collect();
        assert_eq!(new.len(), 1, "{new:?}");
        (new[0].file_name().unwrap().to_str().unwrap().to_string(), new[0].clone())
    }

    fn pads(&self) -> Vec<PathBuf> {
        subdirs(&self.tree()).iter().flat_map(|p| subdirs(p)).collect()
    }

    /// 觸發 REQ-176 清理。
    fn sweep(&self) {
        let settings = self.root.join("settings.json");
        let out = self.run(&self.root.join("tmp"), &["--settings", settings.to_str().unwrap(), "session", "list"], "");
        assert!(out.status.success(), "{}", stderr(&out));
    }
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.path()).collect()).unwrap_or_default()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// 整棵目錄的修改時間改為 5 天前。
fn age(dir: &Path) {
    if dir.is_dir() {
        subdirs(dir).iter().for_each(|p| age(p));
    }
    File::open(dir).unwrap().set_modified(SystemTime::now() - Duration::from_secs(5 * 86_400)).unwrap();
}

/// AC-197-03：根目錄不可用時，互動模式送多則輸入也只警告一次，且都有回覆。
#[test]
fn unusable_root_warns_once_across_interactive_turns() {
    let e = Env::new();
    let bad = e.root.join("file");
    fs::write(&bad, "x").unwrap();
    let out = e.run(&bad, &["first"], "second\n/exit\n");
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert_eq!(err.matches(WARNING).count(), 1, "{err}");
    let bodies = e.bodies.lock().unwrap();
    assert!(bodies.len() >= 2, "兩則輸入都應送出：{}", bodies.len());
    assert!(bodies.iter().all(|b| !b.contains("Scratchpad: ")));
}

/// AC-197-07：`ommd-<uid>` 是自己擁有的目錄的符號連結 → 警告一次、停用、不寫入目標。
#[test]
fn symlinked_tree_is_refused() {
    let e = Env::new();
    let victim = e.root.join("victim");
    fs::create_dir(&victim).unwrap();
    std::os::unix::fs::symlink(&victim, e.tree()).unwrap();
    let out = e.run(&e.root.join("tmp"), &["-p", "hi"], "");
    let err = stderr(&out);
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("STUB-DONE"), "{err}");
    assert_eq!(err.matches(WARNING).count(), 1, "{err}");
    assert_eq!(fs::read_dir(&victim).unwrap().count(), 0);
    assert!(e.bodies.lock().unwrap().iter().all(|b| !b.contains("Scratchpad: ")));
}

/// AC-197-06：清理刪除逐字稿時一併刪除該 session 的 scratchpad，其他 session 不受影響。
#[test]
fn retention_sweep_removes_scratchpad_with_its_session() {
    let e = Env::new();
    let ((a, pad_a), (b, pad_b)) = (e.print_session(), e.print_session());
    let record = e.sessions().join(format!("{a}.json"));
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    json["last_used_unix"] = 1.into();
    fs::write(&record, json.to_string()).unwrap();
    e.sweep();
    assert!(!record.exists() && !e.sessions().join(format!("{a}.messages.jsonl")).exists());
    assert!(!pad_a.exists());
    assert!(e.sessions().join(format!("{b}.json")).exists() && pad_b.join("scratchpad").is_dir());
}

/// AC-197-06：`ommd purge` 不刪 scratchpad；沒有會話紀錄後，過期才由清理刪除。
#[test]
fn purge_keeps_scratchpad_until_it_is_stale() {
    let e = Env::new();
    let (id, pad) = e.print_session();
    let proj = e.root.join("proj");
    e.run(&e.root.join("tmp"), &["purge", proj.to_str().unwrap(), "-y"], "");
    assert!(pad.join("scratchpad").is_dir());
    for ext in ["json", "messages.jsonl"] {
        let _ = fs::remove_file(e.sessions().join(format!("{id}.{ext}")));
    }
    e.sweep();
    assert!(pad.join("scratchpad").is_dir(), "未過期不刪");
    age(&pad);
    e.sweep();
    assert!(!pad.exists());
}

/// FR-197-10：`--help` 說明生命週期、交付物寫回專案、bare 模式下模型不知道路徑。
#[test]
fn help_documents_scratchpad() {
    let e = Env::new();
    let out = e.run(&e.root.join("tmp"), &["--help"], "");
    let help = String::from_utf8_lossy(&out.stdout).split_whitespace().collect::<Vec<_>>().join(" ");
    for text in [
        "OMMD_TMPDIR overrides the root",
        "cleared together with session data by the retention sweep",
        "`ommd purge` does not delete scratchpads",
        "Do not keep deliverables here",
        "The model does not know the path in this mode",
    ] {
        assert!(help.contains(text), "{text}");
    }
}
