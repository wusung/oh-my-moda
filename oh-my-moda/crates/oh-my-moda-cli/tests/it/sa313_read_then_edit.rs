//! SA-313：`ommd -p` 先 Read 再 Edit。stub 從實際收到的 Read 結果去掉行號，
//! 作為 Edit 的 `old_string`，驗證模型依說明操作時編輯會成功。

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

fn reply(content: Value, stop: &str) -> String {
    json!({"id": "msg_stub", "type": "message", "role": "assistant", "model": "moda",
           "content": [content], "stop_reason": stop,
           "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string()
}

fn tool_use(id: &str, name: &str, input: Value) -> String {
    reply(json!({"type": "tool_use", "id": id, "name": name, "input": input}), "tool_use")
}

/// 最後一則訊息中的 tool_result 文字。
fn last_tool_result(req: &Value) -> Option<String> {
    let blocks = req["messages"].as_array()?.last()?["content"].as_array()?;
    let c = &blocks.iter().find(|b| b["type"] == "tool_result")?["content"];
    Some(c.as_str().map(str::to_string).unwrap_or_else(|| c[0]["text"].as_str().unwrap_or("").to_string()))
}

fn answer(step: usize, req: &Value, target: &str) -> String {
    match step {
        0 => tool_use("t1", "read", json!({"path": target, "offset": 2, "limit": 2})),
        1 => {
            let raw = last_tool_result(req).expect("read tool_result");
            let result: Value = serde_json::from_str(&raw).expect("read result json");
            let old: Vec<&str> = result["content"].as_str().unwrap().split('\n')
                .map(|l| l.split_once('\t').expect("行號＋Tab").1)
                .collect();
            tool_use("t2", "edit", json!({"path": target, "old_string": old.join("\n"), "new_string": "\tBETA\n\tGAMMA"}))
        }
        _ => reply(json!({"type": "text", "text": "done"}), "end_turn"),
    }
}

fn read_request(stream: &TcpStream) -> (String, Vec<u8>) {
    let mut r = BufReader::new(stream);
    let mut first = String::new();
    let _ = r.read_line(&mut first);
    let mut len = 0usize;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0; len];
    let _ = r.read_exact(&mut body);
    (first, body)
}

fn start_stub(target: String) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (first, body) = read_request(&stream);
            let (status, out) = if first.starts_with("POST") {
                let req: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                let mut log = log.lock().unwrap();
                let out = answer(log.len(), &req, &target);
                log.push(req);
                ("200 OK", out)
            } else {
                ("404 Not Found", "{}".to_string())
            };
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
        }
    });
    (port, seen)
}

#[test]
fn read_then_edit_with_line_numbers_stripped() {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let target = work.path().join("t.txt");
    std::fs::write(&target, "alpha\r\n\tbeta\r\n\t中文🙂\r\nend\r\n").unwrap();
    let (port, seen) = start_stub(target.to_str().unwrap().to_string());

    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .current_dir(&work)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS")
        .args(["-p", "edit it", "--permission-prompts", "auto", "--tools", "default"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "alpha\r\n\tBETA\r\n\tGAMMA\r\nend\r\n",
        "{stderr}"
    );

    let seen = seen.lock().unwrap();
    let tools = seen[0]["tools"].as_array().expect("tools");
    let read = tools.iter().find(|t| t["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case("read"))).expect("read tool");
    let desc = read["description"].as_str().unwrap();
    assert!(desc.contains("not part of the file") && desc.contains("old_string"), "{desc}");
}
