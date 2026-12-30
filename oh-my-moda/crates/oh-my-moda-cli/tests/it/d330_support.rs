//! D-330 測試共用的假伺服器：記錄每個請求（含 `GET /models`）的標頭與本文。

use assert_cmd::Command;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::d217_support::Sandbox;

/// 依請求本文回覆（狀態碼, content）。
pub type Answer = fn(&Value) -> (u16, Value);

pub fn text(t: &str) -> (u16, Value) {
    (200, json!([{"type": "text", "text": t}]))
}

pub fn tool(name: &str, input: Value) -> (u16, Value) {
    (200, json!([{"type": "tool_use", "id": "toolu_1", "name": name, "input": input}]))
}

pub fn pong(_: &Value) -> (u16, Value) {
    text("PONG")
}

pub struct Stub {
    pub port: u16,
    /// 每個請求的標頭區（第一行是請求行）與本文；沒有本文時為 `null`。
    log: Arc<Mutex<Vec<(String, Value)>>>,
    answer: Answer,
    models_answer: Answer,
    chat: bool,
}

impl Stub {
    /// Anthropic 格式，扮演 moda。`/models` 預設回 `{"data": [stub, m1, m2]}`。
    pub fn start(answer: Answer) -> Self {
        Self::serve(answer, default_models_answer, false)
    }

    /// Chat Completions 格式，扮演自訂供應商。`/models` 預設回 `{"data": [stub, m1, m2]}`。
    pub fn chat(answer: Answer) -> Self {
        Self::serve(answer, default_models_answer, true)
    }

    /// 如 `start`，但可指定 `/models` 的狀態碼與內容（SA-365）。
    pub fn start_with_models(answer: Answer, models_answer: Answer) -> Self {
        Self::serve(answer, models_answer, false)
    }

    /// 如 `chat`，但可指定 `/models` 的狀態碼與內容（SA-365）。
    pub fn chat_with_models(answer: Answer, models_answer: Answer) -> Self {
        Self::serve(answer, models_answer, true)
    }

    fn serve(answer: Answer, models_answer: Answer, chat: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let stub = Self { port: listener.local_addr().unwrap().port(), log: Arc::default(), answer, models_answer, chat };
        let log = Arc::clone(&stub.log);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                let answer = answer;
                let models_answer = models_answer;
                let chat = chat;
                std::thread::spawn(move || respond(stream, &log, answer, models_answer, chat));
            }
        });
        stub
    }

    pub fn hits(&self) -> usize {
        self.log.lock().unwrap().len()
    }

    /// 所有請求的標頭區。
    pub fn heads(&self) -> Vec<String> {
        self.log.lock().unwrap().iter().map(|(head, _)| head.clone()).collect()
    }

    /// 模型請求的本文，依收到的順序。
    pub fn posts(&self) -> Vec<Value> {
        self.log.lock().unwrap().iter().filter(|(line, _)| line.starts_with("POST ")).map(|(_, body)| body.clone()).collect()
    }

    pub fn models(&self) -> Vec<String> {
        self.posts().iter().map(|body| body["model"].as_str().unwrap_or_default().to_string()).collect()
    }
}

impl Env {
    /// 如 `new`，但 moda 的 `/models` 使用指定的狀態碼與內容（SA-365）。
    pub fn start_with_models(answer: Answer, models_answer: Answer, extra: Value) -> Self {
        let env = Self {
            sb: Sandbox::new(),
            moda: Stub::start_with_models(answer, models_answer),
            acme: Stub::chat(answer),
        };
        let mut settings = json!({"providers": {"acme": {
            "apiKey": ACME_KEY, "baseURL": format!("http://127.0.0.1:{}/v1", env.acme.port)
        }}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        env.sb.settings(settings);
        env
    }

    /// 如 `new`，但 acme 的 `/models` 使用指定的狀態碼與內容（SA-365）。
    pub fn chat_with_models(answer: Answer, models_answer: Answer, extra: Value) -> Self {
        let env = Self {
            sb: Sandbox::new(),
            moda: Stub::start(answer),
            acme: Stub::chat_with_models(answer, models_answer),
        };
        let mut settings = json!({"providers": {"acme": {
            "apiKey": ACME_KEY, "baseURL": format!("http://127.0.0.1:{}/v1", env.acme.port)
        }}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        env.sb.settings(settings);
        env
    }
}

/// SA-365 與 D-330 共用：自訂供應商 `acme` 的測試金鑰、輸出與環境。

/// `/models` 預設回應：200 與 stub、m1、m2。
fn default_models_answer(_: &Value) -> (u16, Value) {
    (200, json!({"data": [{"id": "stub"}, {"id": "m1"}, {"id": "m2"}]}))
}

fn read_request(stream: &mut TcpStream) -> Option<(String, Value)> {
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, serde_json::from_slice(&buf[pos + 4..]).unwrap_or_default()));
        }
    }
}

/// 回覆區塊轉成 Chat Completions 的完整回應。
fn completion(content: &Value) -> Value {
    let block = &content[0];
    let (message, reason) = if block["type"] == "tool_use" {
        let function = json!({"name": block["name"], "arguments": block["input"].to_string()});
        (json!({"role": "assistant", "content": null, "tool_calls": [{"index": 0, "id": "call_1", "type": "function", "function": function}]}), "tool_calls")
    } else {
        (json!({"role": "assistant", "content": block["text"]}), "stop")
    };
    json!({"id": "c", "object": "chat.completion", "model": "stub", "usage": {"prompt_tokens": 1, "completion_tokens": 1},
        "choices": [{"index": 0, "message": message, "finish_reason": reason}]})
}

fn respond(
    mut stream: TcpStream,
    log: &Mutex<Vec<(String, Value)>>,
    answer: Answer,
    models_answer: Answer,
    chat: bool,
) {
    let Some((line, body)) = read_request(&mut stream) else { return };
    let (status, reply) = if line.starts_with("GET /models") {
        let (status, reply) = models_answer(&body);
        (status, reply)
    } else if line.starts_with("GET ") {
        (200, json!({"data": [{"id": "stub"}, {"id": "m1"}, {"id": "m2"}]}))
    } else {
        let (status, content) = answer(&body);
        let stop = if content[0]["type"] == "tool_use" { "tool_use" } else { "end_turn" };
        let body = if chat { completion(&content) } else { json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
            "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}}) };
        (status, body)
    };
    log.lock().unwrap().push((line, reply.clone()));
    let reply = reply.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

/// SA-365 與 D-330 共用：自訂供應商 `acme` 的測試金鑰、輸出與環境。
pub const ACME_KEY: &str = "FAKE-D330-ROUTE-ACME";

pub struct Out {
    pub code: Option<i32>,
    /// stdout 與 stderr。
    pub all: String,
}

pub struct Env {
    pub sb: Sandbox,
    pub moda: Stub,
    pub acme: Stub,
}

impl Env {
    /// 使用者設定檔定義了 `acme`，另加上 `extra` 的鍵。
    pub fn new(answer: Answer, extra: Value) -> Self {
        let env = Self { sb: Sandbox::new(), moda: Stub::start(answer), acme: Stub::chat(answer) };
        let mut settings = json!({"providers": {"acme": {
            "apiKey": ACME_KEY, "baseURL": format!("http://127.0.0.1:{}/v1", env.acme.port)}}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        env.sb.settings(settings);
        env
    }

    /// 執行到結束。`envs` 的值為 `None` 時移除該變數。金鑰不得出現在輸出。
    #[track_caller]
    pub fn run(&self, args: &[&str], envs: &[(&str, Option<&str>)], stdin: &str) -> Out {
        let mut cmd = self.sb.command(self.moda.port, args);
        cmd.env("CLAUDE_CODE_MAX_RETRIES", "1");
        for (name, value) in envs {
            match value {
                Some(value) => cmd.env(name, value),
                None => cmd.env_remove(name),
            };
        }
        let out = Command::from_std(cmd).write_stdin(stdin).timeout(Duration::from_secs(60)).output().unwrap();
        let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(!all.contains(ACME_KEY), "輸出含金鑰：{all}");
        Out { code: out.status.code(), all }
    }

    /// 結束碼 1、說明含 `reason`，兩邊都沒有收到請求。
    #[track_caller]
    pub fn assert_refused(&self, args: &[&str], envs: &[(&str, Option<&str>)], reason: &str) {
        let out = self.run(args, envs, "");
        assert_eq!(out.code, Some(1), "{args:?} {envs:?}：{}", out.all);
        assert!(out.all.contains(reason), "{args:?} {envs:?}：{}", out.all);
        assert_eq!((self.moda.hits(), self.acme.hits()), (0, 0), "{args:?} {envs:?}：{}", out.all);
    }
}
