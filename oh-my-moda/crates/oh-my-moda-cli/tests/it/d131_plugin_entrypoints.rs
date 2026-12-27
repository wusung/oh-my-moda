//! D-131：標準結構（`skills/<名>/SKILL.md`）的外掛經每個入口都能用：模型以 `Skill` 執行，`/skill` 也找得到。
//!
//! HOME 為暫存目錄；模型與外掛下載都是 127.0.0.1 stub，金鑰為假值。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const MANIFEST: &str = r#"{"name":"plug","skills":"./extra"}"#;
const FILES: [(&str, &str); 3] = [
    (".claude-plugin/plugin.json", MANIFEST),
    ("skills/std/SKILL.md", "---\nname: std\ndescription: standard skill\n---\nBODY-STD"),
    ("extra/more/SKILL.md", "---\nname: more\ndescription: extra skill\n---\nBODY-MORE"),
];

struct Env {
    home: TempDir,
    port: u16,
    requests: Arc<Mutex<Vec<Value>>>,
}

impl Env {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        for (name, content) in FILES {
            let path = home.path().join("src/plug").join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        let zip = zip_bytes();
        fs::write(home.path().join("plug.zip"), &zip).unwrap();
        let (port, requests) = start_stub(zip);
        Self { home, port, requests }
    }

    fn dir(&self) -> String {
        path_string(self.home.path().join("src/plug"))
    }

    fn zip(&self) -> String {
        path_string(self.home.path().join("plug.zip"))
    }

    fn run(&self, args: &[&str], stdin: &str) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ommd"))
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.home.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn ommd");
        // 不讀 stdin 的子命令可能先結束，寫入失敗不影響判定。
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        child.wait_with_output().unwrap()
    }

    fn ok(&self, args: &[&str], stdin: &str) -> String {
        let out = self.run(args, stdin);
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success(), "{args:?}: {text}");
        text
    }

    /// 以 `load` 載入外掛的會話：模型可用 `Skill` 執行兩個技能，互動模式的 `/skill` 也找得到。
    fn assert_usable(&self, load: &[&str]) {
        self.requests.lock().unwrap().clear();
        self.ok(&[load, &["-p", "go"]].concat(), "");
        let requests = self.requests.lock().unwrap().clone();
        assert_eq!(requests.len(), 2, "{load:?}");
        let first = requests[0].to_string();
        assert!(first.contains("plug:std") && first.contains("plug:more"), "skills must be listed: {first}");
        let second = requests[1]["messages"].to_string();
        assert!(second.contains("BODY-STD") && second.contains("BODY-MORE"), "{load:?}: {second}");

        let shown = self.ok(&[load, &["--interactive"]].concat(), "/skill std\n/skill more\n/exit\n");
        assert!(shown.contains("BODY-STD") && shown.contains("BODY-MORE"), "{load:?}: {shown}");
    }
}

fn path_string(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}

fn zip_bytes() -> Vec<u8> {
    let mut cursor = std::io::Cursor::new(Vec::new());
    let mut zw = zip::ZipWriter::new(&mut cursor);
    for (name, content) in FILES {
        zw.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zw.write_all(content.as_bytes()).unwrap();
    }
    zw.finish().unwrap();
    cursor.into_inner()
}

/// 讀完一個請求，回傳 (請求行, 本文)。
fn read_request(stream: &mut TcpStream) -> (String, Vec<u8>) {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0usize);
        if buf.len() >= pos + 4 + len {
            return (head.lines().next().unwrap_or_default().to_string(), buf[pos + 4..].to_vec());
        }
    }
    (String::new(), Vec::new())
}

/// GET /plugin.zip 回外掛；模型請求尚無 tool_result 時同時呼叫兩個技能，之後回 `done`。
fn start_stub(zip: Vec<u8>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (line, body) = read_request(&mut stream);
            let (status, reply) = if line.starts_with("GET /plugin.zip") {
                ("200 OK", zip.clone())
            } else if let Ok(request) = serde_json::from_slice::<Value>(&body) {
                let reply = model_reply(&request);
                sink.lock().unwrap().push(request);
                ("200 OK", reply.to_string().into_bytes())
            } else {
                ("404 Not Found", b"{}".to_vec())
            };
            let head = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                reply.len()
            );
            let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&reply));
        }
    });
    (port, requests)
}

fn model_reply(request: &Value) -> Value {
    let done = request["messages"].to_string().contains("tool_result");
    let call = |id: &str, name: &str| json!({"type": "tool_use", "id": id, "name": "Skill", "input": {"skill": name}});
    let (content, stop) = if done {
        (json!([{"type": "text", "text": "done"}]), "end_turn")
    } else {
        (json!([call("t0", "plug:std"), call("t1", "plug:more")]), "tool_use")
    };
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
}

#[test]
fn plugin_dir_directory_and_zip() {
    let env = Env::new();
    env.assert_usable(&["--plugin-dir", &env.dir()]);
    env.assert_usable(&["--plugin-dir", &env.zip()]);
}

#[test]
fn plugin_url() {
    let env = Env::new();
    env.assert_usable(&["--plugin-url", &format!("http://127.0.0.1:{}/plugin.zip", env.port)]);
}

#[test]
fn install_then_new_session() {
    let env = Env::new();
    env.ok(&["plugin", "install", &env.dir()], "");
    env.assert_usable(&[]);
}

#[test]
fn install_from_url() {
    let env = Env::new();
    let shown = env.ok(&["plugin", "install", &format!("http://127.0.0.1:{}/plugin.zip", env.port)], "");
    assert!(shown.contains("(2 個元件)"), "{shown}");
}

#[test]
fn validate_and_details_count_both_skills() {
    let env = Env::new();
    let shown = env.ok(&["plugin", "validate", &env.dir()], "");
    assert!(shown.contains("Found 2 skill(s)"), "{shown}");
    let shown = env.ok(&["plugin", "details", &env.dir()], "");
    assert!(shown.contains("Name: std") && shown.contains("Name: more"), "{shown}");
}

#[test]
fn escaping_path_fails_validate_and_install_but_session_only_warns() {
    let env = Env::new();
    let manifest = Path::new(&env.dir()).join(".claude-plugin/plugin.json");
    fs::write(manifest, r#"{"name":"plug","skills":["./extra","../../outside"]}"#).unwrap();
    for command in ["validate", "install"] {
        let out = env.run(&["plugin", command, &env.dir()], "");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{command}: {stderr}");
        assert!(stderr.contains("escapes plugin directory: ../../outside"), "{command}: {stderr}");
    }
    assert!(!env.home.path().join(".ommd/plugins/registry.json").exists(), "failed install must not register");
    env.assert_usable(&["--plugin-dir", &env.dir()]);
    let shown = env.ok(&["--plugin-dir", &env.dir(), "-p", "go"], "");
    assert!(shown.contains("Warning: ") && shown.contains("escapes plugin directory: ../../outside"), "{shown}");
}
