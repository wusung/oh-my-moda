//! D-217：中斷後的下一個請求在兩種端點格式下都完整。
//!
//! 直接丟棄 `Agent::run` 的 future（與 CLI 中斷相同），收尾後再跑一輪，檢查 stub 收到的內容。

use async_trait::async_trait;
use oh_my_moda_agent::history::HistoryRecorder;
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_agent::Agent;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_model::moda::ModaModel;
use oh_my_moda_model::Model;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Notify;
use crate::tool;

/// 第一個 POST 回 `first`，其餘回 `rest`；GET（模型清單）回 404。
fn stub(first: Value, rest: Value) -> (String, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let seen = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut reader = BufReader::new(stream.unwrap());
            let (mut head, mut len) = (String::new(), 0usize);
            while reader.read_line(&mut head).unwrap() > 2 {
                let line = head.lines().last().unwrap().to_ascii_lowercase();
                if let Some(v) = line.strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; len];
            reader.read_exact(&mut body).unwrap();
            let (status, reply) = if head.starts_with("GET ") {
                (404, json!({}))
            } else {
                let mut seen = seen.lock().unwrap();
                seen.push(serde_json::from_slice::<Value>(&body).unwrap());
                (200, if seen.len() == 1 { first.clone() } else { rest.clone() })
            };
            let reply = reply.to_string();
            let _ = write!(
                reader.get_mut(),
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                reply.len()
            );
        }
    });
    (url, bodies)
}

/// `n: 1` 立即完成；其他值通知測試後永不完成。
struct Step(Arc<Notify>);

#[async_trait]
impl Tool for Step {
    fn name(&self) -> String {
        "step".into()
    }
    fn description(&self) -> String {
        "test step".into()
    }
    fn input_schema(&self) -> Value {
        json!({"type": "object", "properties": {"n": {"type": "integer"}}})
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        if args["n"] == 1 {
            return Ok(json!("finished-one"));
        }
        self.0.notify_one();
        std::future::pending().await
    }
}

/// 三個呼叫，在第二個執行中中斷，再送 `next`；回傳第二個請求的訊息。
async fn interrupted(model: Arc<dyn Model>, bodies: &Mutex<Vec<Value>>) -> Vec<Value> {
    let dir = tempfile::tempdir().unwrap();
    let running = Arc::new(Notify::new());
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    let mut agent = Agent::new(model, Arc::new(settings));
    agent.tools.insert("step".into(), Arc::new(Step(running.clone())));
    let recorder = HistoryRecorder::open(dir.path().join("s.messages.jsonl"), Vec::new());
    agent.history_recorder = Some(recorder.clone());
    recorder.begin_turn(&["go".into()]);
    tokio::select! {
        out = agent.run("go".into(), None) => panic!("不應結束：{out:?}"),
        _ = running.notified() => {}
        _ = tokio::time::sleep(Duration::from_secs(20)) => panic!("第二個工具沒有執行"),
    }
    recorder.finish_interrupted();
    agent.run("next".into(), None).await.unwrap();
    let bodies = bodies.lock().unwrap();
    bodies[1]["messages"].as_array().unwrap().iter().filter(|m| m["role"] != "system").cloned().collect()
}

const NOTE: &str = "[Request interrupted by user for tool use]";

fn has(value: &Value, needle: &str) -> bool {
    value.as_str().is_some_and(|s| s.contains(needle))
}

#[tokio::test]
async fn openai_compatible_request_is_complete() {
    let call = |n: i32| json!({"id": format!("t{n}"), "type": "function", "function": {"name": "step", "arguments": json!({"n": n}).to_string()}});
    let first = json!({"choices": [{"message": {"role": "assistant", "content": "Working.", "tool_calls": [call(1), call(2), call(3)]}}]});
    let rest = json!({"choices": [{"message": {"role": "assistant", "content": "ok"}}]});
    let (url, bodies) = stub(first, rest);
    let model = ModaModel::new(url, Some("fake".into())).with_default_model(Some("stub".into()));
    let messages = interrupted(Arc::new(model), &bodies).await;
    let roles: Vec<&str> = messages.iter().map(|m| m["role"].as_str().unwrap()).collect();
    assert_eq!(roles, ["user", "assistant", "tool", "tool", "tool", "user"], "{messages:#?}");
    assert_eq!(messages[1]["content"], "Working.");
    for (i, part) in [(1, "finished-one"), (2, "partial"), (3, "not executed")] {
        assert_eq!(messages[i + 1]["tool_call_id"], format!("t{i}"));
        assert!(has(&messages[i + 1]["content"], part), "{messages:#?}");
    }
    // 相鄰的 user 訊息合成一則，各自是獨立區塊（D-198）。
    assert_eq!(messages[5]["content"], json!([{"type": "text", "text": NOTE}, {"type": "text", "text": "next"}]));
}

#[tokio::test]
async fn anthropic_request_is_complete() {
    let call = |n: i32| json!({"type": "tool_use", "id": format!("t{n}"), "name": "step", "input": {"n": n}});
    let message = |content: Value, stop: &str| json!({"type": "message", "role": "assistant", "content": content, "stop_reason": stop});
    let first = message(json!([{"type": "text", "text": "Working."}, call(1), call(2), call(3)]), "tool_use");
    let (url, bodies) = stub(first, message(json!([{"type": "text", "text": "ok"}]), "end_turn"));
    let messages = interrupted(Arc::new(AnthropicModel::new(url, Some("fake".into()), "stub".into())), &bodies).await;
    assert_eq!(messages.len(), 3, "{messages:#?}");
    let last = messages[2]["content"].as_array().unwrap();
    for (i, part) in [(1, "finished-one"), (2, "partial"), (3, "not executed")] {
        assert_eq!(last[i - 1]["tool_use_id"], format!("t{i}"));
        assert!(has(&last[i - 1]["content"], part), "{messages:#?}");
    }
    assert_eq!((&last[3]["text"], &last[4]["text"], last.len()), (&json!(NOTE), &json!("next"), 5));
}
