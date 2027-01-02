//! 127.0.0.1 stub：GET 回已登記的 zip（路徑含查詢字串），其餘 404；POST 視為模型請求並記錄本文。

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zip::write::SimpleFileOptions;

#[derive(Default)]
struct State {
    files: HashMap<String, Vec<u8>>,
    requests: Vec<String>,
    heads: String,
    /// GET 某路徑時順便寫入一個檔案（模擬安裝期間紀錄被改寫）。
    on_get: Option<(String, std::path::PathBuf, String)>,
}

pub struct Stub {
    port: u16,
    state: Arc<Mutex<State>>,
}

impl Stub {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(Mutex::new(State::default()));
        let shared = Arc::clone(&state);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = Arc::clone(&shared);
                std::thread::spawn(move || answer(stream, &shared));
            }
        });
        Self { port, state }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    pub fn serve(&self, path: &str, body: Vec<u8>) {
        self.state.lock().unwrap().files.insert(path.to_string(), body);
    }

    /// 之後 GET `path` 時把 `content` 寫到 `file`；傳 `None` 取消。
    pub fn write_on_get(&self, hook: Option<(&str, std::path::PathBuf, &str)>) {
        self.state.lock().unwrap().on_get = hook.map(|(path, file, content)| (path.to_string(), file, content.to_string()));
    }

    pub fn remove(&self, path: &str) {
        self.state.lock().unwrap().files.remove(path).expect("沒有登記這個路徑");
    }

    pub fn clear(&self) {
        self.state.lock().unwrap().requests.clear();
    }

    /// 模型請求的本文。
    pub fn requests(&self) -> String {
        self.state.lock().unwrap().requests.join("\n")
    }

    /// 所有請求的標頭；欄位名稱與 `Basic` 等轉成小寫。
    pub fn heads(&self) -> String {
        self.state.lock().unwrap().heads.to_lowercase()
    }
}

fn answer(mut stream: TcpStream, state: &Mutex<State>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let Some((head, body)) = read_request(&mut stream) else { return };
    let mut words = head.split_whitespace();
    let (method, path) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
    let (status, kind, reply) = {
        let mut state = state.lock().unwrap();
        state.heads.push_str(&head);
        if let Some((_, file, content)) = state.on_get.as_ref().filter(|(hooked, ..)| method == "GET" && hooked == path) {
            std::fs::write(file, content).unwrap();
        }
        if method == "POST" {
            state.requests.push(String::from_utf8_lossy(&body).into_owned());
            ("200 OK", "application/json", model_reply().to_string().into_bytes())
        } else if let Some(file) = state.files.get(path) {
            ("200 OK", "application/zip", file.clone())
        } else {
            ("404 Not Found", "application/json", b"{}".to_vec())
        }
    };
    let head = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        reply.len()
    );
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&reply));
}

fn read_request(stream: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let length = |l: &str| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok());
        let len: usize = head.lines().find_map(length).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return Some((head, buf[pos + 4..].to_vec()));
        }
    }
}

fn model_reply() -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": "done"}], "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}})
}

/// `files` 為（名稱, 內容），`links` 為（名稱, 目標）的符號連結項目。
pub fn zip_of(files: &[(&str, &str)], links: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, target) in links {
        zip.add_symlink(*name, *target, SimpleFileOptions::default()).unwrap();
    }
    for (name, text) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// 名為 `name` 的外掛，含同名技能（不同外掛的技能同名時只載入第一個）；`mark` 是技能說明，會出現在模型請求的技能清單。
pub fn plugin_zip(name: &str, mark: &str) -> Vec<u8> {
    let manifest = json!({"name": name, "version": "1.0.0"}).to_string();
    let skill = format!("---\nname: {name}\ndescription: {mark}\n---\nbody");
    zip_of(&[(".claude-plugin/plugin.json", &manifest), (&format!("skills/{name}/SKILL.md"), &skill)], &[])
}
