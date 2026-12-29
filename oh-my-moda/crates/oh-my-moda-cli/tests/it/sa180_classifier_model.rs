//! SA-180 / REQ-180：auto mode 分類器實際送出的 `model`（FR-180-02／03）。
//!
//! 流量只送往 127.0.0.1 的 mock；HOME、記憶與工作目錄皆為 tempdir。
//! 不設 `OMMD_MODEL`：主模型只由 `--model` 指定，否則測不到分類器漏讀 `--model`。

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const MAIN: &str = "nim/main-a";
const VAR: &str = "CLAUDE_CODE_AUTO_MODE_MODEL";

/// 讀一個請求；GET（模型清單）回 None。
fn read_body(stream: &TcpStream) -> Option<Value> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let is_get = line.starts_with("GET ");
    let mut len = 0usize;
    loop {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; len];
    reader.read_exact(&mut body).ok()?;
    if is_get { None } else { serde_json::from_slice(&body).ok() }
}

/// 依內容回覆：分類器 → allow；已有工具結果 → done；否則要求 bash 執行 `command`。
fn reply(body: &Value, command: &str) -> (&'static str, String) {
    let raw = body.to_string();
    let (block, delta, stop) = if is_classifier(body) {
        (json!({"type":"text","text":""}), json!({"type":"text_delta","text":"allow"}), "end_turn")
    } else if raw.contains("tool_result") {
        (json!({"type":"text","text":""}), json!({"type":"text_delta","text":"done"}), "end_turn")
    } else {
        let input = json!({"command": command}).to_string();
        (
            json!({"type":"tool_use","id":"toolu_1","name":"bash","input":{}}),
            json!({"type":"input_json_delta","partial_json":input}),
            "tool_use",
        )
    };
    let usage = json!({"input_tokens":1,"output_tokens":1});
    if body["stream"] != json!(true) {
        let mut content = block;
        match delta["text"].as_str() {
            Some(t) => content["text"] = json!(t),
            None => content["input"] = json!({"command": command}),
        }
        let msg = json!({"id":"m","type":"message","role":"assistant","model":"mock","content":[content],"stop_reason":stop,"usage":usage});
        return ("application/json", msg.to_string());
    }
    let events = [
        json!({"type":"message_start","message":{"id":"m","type":"message","role":"assistant","model":"mock","content":[],"usage":usage}}),
        json!({"type":"content_block_start","index":0,"content_block":block}),
        json!({"type":"content_block_delta","index":0,"delta":delta}),
        json!({"type":"content_block_stop","index":0}),
        json!({"type":"message_delta","delta":{"stop_reason":stop},"usage":{"output_tokens":1}}),
        json!({"type":"message_stop"}),
    ];
    let sse = events.iter().map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap())).collect();
    ("text/event-stream", sse)
}

fn is_classifier(body: &Value) -> bool {
    body.to_string().contains("permission classifier")
}

fn start_mock(command: String) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (status, ctype, body) = match read_body(&stream) {
                Some(req) => {
                    let (ctype, body) = reply(&req, &command);
                    log.lock().unwrap().push(req);
                    ("200 OK", ctype, body)
                }
                // GET /v1/models：`--model` 啟動驗證要求清單含該模型。
                None => ("200 OK", "application/json", json!({"data":[{"id":MAIN}]}).to_string()),
            };
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        }
    });
    (port, seen)
}

struct Setup<'a> {
    user: Option<&'a str>,
    project: Option<&'a str>,
    custom: Option<&'a str>,
    shell: Option<&'a str>,
    args: &'a [&'a str],
}

const NONE: Setup = Setup { user: None, project: None, custom: None, shell: None, args: &[] };

fn write_env_settings(path: &Path, model: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, json!({"env": {VAR: model}}).to_string()).unwrap();
}

/// 跑一次 `-p` auto mode；確認工具已執行、主對話用 `MAIN`，回傳分類器請求的 model。
fn classifier_model(s: Setup) -> String {
    let (home, memory, work) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let marker = work.path().join("marker.txt");
    let (port, seen) = start_mock(format!("sh -c 'touch {}'", marker.display()));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    for (key, _) in std::env::vars() {
        if ["OMMD_", "OMD_", "MODA_", "ANTHROPIC_", "CLAUDE_CODE_"].iter().any(|p| key.starts_with(p)) {
            cmd.env_remove(key);
        }
    }
    if let Some(m) = s.user {
        write_env_settings(&home.path().join(".ommd/settings.json"), m);
    }
    if let Some(m) = s.project {
        write_env_settings(&work.path().join(".claude/settings.json"), m);
        write_env_settings(&work.path().join(".claude/settings.local.json"), m);
    }
    if let Some(m) = s.custom {
        let path = home.path().join("custom.json");
        write_env_settings(&path, m);
        cmd.arg("--settings").arg(path);
    }
    if let Some(m) = s.shell {
        cmd.env(VAR, m);
    }
    let out = cmd
        .args(["--permission-mode", "auto", "--model", MAIN, "-p", "run the tool"])
        .args(s.args)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("run ommd");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stderr={stderr}");
    assert!(marker.exists(), "allowed action must run; stderr={stderr}");
    let seen = seen.lock().unwrap();
    let (cls, main): (Vec<&Value>, Vec<&Value>) = seen.iter().partition(|b| is_classifier(b));
    assert!(!main.is_empty() && main.iter().all(|b| b["model"] == MAIN), "main requests must use --model");
    assert_eq!(cls.len(), 1, "exactly one classifier request");
    cls[0]["model"].as_str().expect("model is a string").to_string()
}

/// 驗收 #1b：只用 `--model` 選主模型時，分類器用同一個模型，不得送出空字串。
#[test]
fn defaults_to_model_flag() {
    assert_eq!(classifier_model(NONE), MAIN);
}

/// 驗收 #3c：使用者層 `~/.ommd/settings.json` 的 `env` 區塊生效。
#[test]
fn user_settings_env_block_applies() {
    assert_eq!(classifier_model(Setup { user: Some("cls-user"), ..NONE }), "cls-user");
}

/// `--settings` 檔優先於使用者層；兩者都優先於 shell 環境變數（FR-180-03，依 REQ-297）。
#[test]
fn custom_beats_user_beats_shell() {
    let base = Setup { user: Some("cls-user"), custom: Some("cls-custom"), ..NONE };
    assert_eq!(classifier_model(Setup { shell: Some("cls-shell"), ..base }), "cls-custom");
    assert_eq!(classifier_model(Setup { shell: Some("cls-shell"), user: Some("cls-user"), ..NONE }), "cls-user");
    assert_eq!(classifier_model(Setup { shell: Some("cls-shell"), ..NONE }), "cls-shell");
    assert_eq!(classifier_model(Setup { user: Some("cls-user"), custom: Some("cls-custom"), ..NONE }), "cls-custom");
}

/// 專案層的 `env` 不得指定分類器模型。
#[test]
fn project_env_block_is_ignored() {
    assert_eq!(classifier_model(Setup { project: Some("cls-project"), ..NONE }), MAIN);
}

/// `--safe-mode` 只停用自訂項目，分類器模型與一般模式相同（REQ-051 FR-051-07，D-174）。
#[test]
fn safe_mode_keeps_settings_env_block() {
    assert_eq!(classifier_model(Setup { user: Some("cls-user"), args: &["--safe-mode"], ..NONE }), "cls-user");
    assert_eq!(classifier_model(Setup { project: Some("cls-project"), args: &["--safe-mode"], ..NONE }), MAIN);
}
