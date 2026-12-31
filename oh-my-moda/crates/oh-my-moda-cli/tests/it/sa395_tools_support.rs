//! SA-395 第 3 批測試用：在 PTY（或沒有終端機）執行 `--remote-control` 伺服器，模型是 127.0.0.1 stub，金鑰是假的。

use crate::d114_support::pty::Pty;
use crate::sa047_remote_control_reply::{ommd, unique_loopback, KEY, WAIT};
use oh_my_moda_cli::remote_conversations::greeting;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

pub const LISTENING: &str = "Remote control server listening";
type Requests = Arc<Mutex<Vec<Value>>>;

/// 要求模型呼叫工具的訊息：stub 把 `<<`、`>>` 之間的 JSON 當成呼叫，收到結果後回覆 `result: <結果>`。
pub fn call(tool: &str, args: Value) -> String {
    format!("<<{}>>", json!({"name": tool, "args": args}))
}

pub fn bash(command: &str) -> String {
    call("bash", json!({"command": command}))
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items.iter().map(|item| text_of(item.get("text").or(item.get("content")).unwrap_or(&Value::Null))).collect(),
        _ => String::new(),
    }
}

/// 最後一則訊息決定回覆；`openai` 為 `/chat/completions` 的格式，否則為 `/v1/messages`。
fn reply(request: &Value, openai: bool) -> Value {
    let last = request["messages"].as_array().and_then(|m| m.last()).cloned().unwrap_or_default();
    let is_result = last["role"] == "tool" || last["content"].as_array().is_some_and(|c| c.iter().any(|b| b["type"] == "tool_result"));
    let text = text_of(&last["content"]);
    let wanted = text.split_once("<<").and_then(|(_, rest)| rest.split_once(">>")).filter(|_| !is_result);
    let wanted: Option<Value> = wanted.and_then(|(call, _)| serde_json::from_str(call).ok());
    let id = format!("call_{}", request["messages"].as_array().map_or(0, Vec::len));
    match (wanted, openai) {
        (Some(c), true) => {
            let function = json!({"name": c["name"], "arguments": c["args"].to_string()});
            json!({"choices": [{"message": {"role": "assistant", "content": null, "tool_calls": [{"id": id, "type": "function", "function": function}]}, "finish_reason": "tool_calls"}]})
        }
        (None, true) => json!({"choices": [{"message": {"role": "assistant", "content": format!("result: {text}")}, "finish_reason": "stop"}]}),
        (wanted, false) => {
            let stop = if wanted.is_some() { "tool_use" } else { "end_turn" };
            let block = wanted.map_or_else(|| json!({"type": "text", "text": "done"}), |c| json!({"type": "tool_use", "id": id, "name": c["name"], "input": c["args"]}));
            json!({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [block], "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
        }
    }
}

fn serve_model(mut stream: TcpStream, log: &Requests) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut first, mut len) = (String::new(), 0);
    reader.read_line(&mut first).unwrap_or(0);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; len];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    let (status, body) = match serde_json::from_slice::<Value>(&body) {
        Ok(request) if first.starts_with("POST ") => {
            log.lock().unwrap().push(request.clone());
            ("200 OK", reply(&request, first.contains("/chat/completions")).to_string())
        }
        _ => ("404 Not Found", "{}".to_string()),
    };
    let head = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", body.len());
    let _ = stream.write_all((head + &body).as_bytes());
}

/// 隔離的 HOME、專案與模型 stub。
pub struct Place {
    pub dir: tempfile::TempDir,
    url: String,
    pub addr: String,
    pub requests: Requests,
}

impl Place {
    pub fn new(settings: &Value) -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-sa395c-").tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Requests::default();
        let log = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                std::thread::spawn(move || serve_model(stream, &log));
            }
        });
        let addr = TcpListener::bind(format!("{}:0", unique_loopback())).unwrap().local_addr().unwrap().to_string();
        std::fs::create_dir_all(dir.path().join("home/.claude")).unwrap();
        std::fs::write(dir.path().join("home/.claude/settings.json"), settings.to_string()).unwrap();
        Self { dir, url, addr, requests }
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = ommd(&self.dir);
        cmd.args(args)
            .env("OMMD_BASE_URL", &self.url)
            .env("OMMD_AUTH_TOKEN", "sa395c-fake-token")
            .env("OMMD_REMOTE_KEYS", KEY)
            .env("OMMD_REMOTE_BIND", &self.addr);
        cmd
    }

    /// 專案內的檔案。
    pub fn file(&self, name: &str) -> PathBuf {
        self.dir.path().join("proj").join(name)
    }

    /// 本機的 `ommd -p`，作為對照。
    pub fn print(&self, args: &[&str], prompt: &str) {
        let mut cmd = self.command(args);
        cmd.args(["-p", prompt]).stdin(Stdio::null());
        let out = assert_cmd::Command::from_std(cmd).timeout(WAIT).output().unwrap();
        eprintln!("local: {out:?}");
    }

    pub fn connect(&self) -> Remote {
        let writer = TcpStream::connect(&self.addr).unwrap();
        writer.set_read_timeout(Some(WAIT)).unwrap();
        let mut remote = Remote { reader: BufReader::new(writer.try_clone().unwrap()), writer };
        remote.send(&format!("AUTH {KEY}"));
        assert_eq!(remote.line(), "OK default\n");
        remote
    }

    /// 最近一個請求提供的工具名稱（已排序）。
    pub fn offered(&self) -> Vec<String> {
        let requests = self.requests.lock().unwrap();
        let tools = requests.last().expect("模型沒有收到請求")["tools"].as_array().cloned().unwrap_or_default();
        let mut names: Vec<String> = tools.iter().map(|t| t["function"]["name"].as_str().unwrap_or_default().to_ascii_lowercase()).collect();
        names.sort();
        names
    }
}

/// 以 PTY 執行的伺服器；`pty` 是伺服器前的使用者。
pub struct Server {
    pub place: Place,
    pub pty: Pty,
}

impl Server {
    pub fn start(settings: &Value, args: &[&str]) -> Self {
        Self::at(Place::new(settings), args)
    }

    pub fn at(place: Place, args: &[&str]) -> Self {
        let cmd = place.command(&[&["--remote-control"], args].concat());
        let mut pty = Pty::spawn(cmd, 40, 200, b"");
        pty.wait_text("Remote sessions can't use tools until you allow it here.");
        Self { place, pty }
    }

    pub fn type_line(&mut self, line: &str) {
        self.pty.send(format!("{line}\n").as_bytes());
    }

    /// 連線並開放工具；`n` 是連線編號。
    pub fn connect_allowed(&mut self, n: u32) -> Remote {
        let remote = self.place.connect();
        self.pty.wait_text(&format!("[#{n}] "));
        self.type_line(&format!("allow {n}"));
        self.pty.wait_text(&format!("\"stop {n}\" to turn tools off"));
        remote
    }

    pub fn wait_request(&mut self, n: u32) {
        self.pty.wait_text(&format!("\"n {n}\" to refuse."));
    }
}

/// 自行以 socket 連線的用戶端。
pub struct Remote {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl Remote {
    pub fn send(&mut self, line: &str) {
        self.writer.write_all(format!("{line}\n").as_bytes()).unwrap();
    }

    pub fn line(&mut self) -> String {
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        line
    }

    /// 讀完一則回覆。
    pub fn reply(&mut self) -> String {
        let mut reply = String::new();
        loop {
            let line = self.line();
            assert!(!line.is_empty(), "回覆結束之前斷線：{reply}");
            if line.starts_with('\u{4}') {
                return reply;
            }
            reply.push_str(&line);
        }
    }

    /// 要求或接回對話，回傳代號。
    pub fn ask_code(&mut self, code: Option<&str>) -> String {
        self.send(greeting::request(code).trim_end());
        let line = self.line();
        greeting::parse_answer(&line).expect("沒有回覆代號").1.to_string()
    }

    pub fn ask(&mut self, line: &str) -> String {
        self.send(line);
        self.reply()
    }
}
