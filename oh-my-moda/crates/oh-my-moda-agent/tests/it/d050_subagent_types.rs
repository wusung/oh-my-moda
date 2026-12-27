//! D-050：Agent 工具的 `subagent_type` schema enum 與檢查由 SubagentManager 的
//! 實際登記清單產生（內建＋使用者自訂）；未指定時用 general-purpose；
//! 未登記的類型回明確錯誤並列出可用類型。
//!
//! 模型：subagent 的 model 以 `set_model` 換成行程內 stub；settings 的端點指向
//! 127.0.0.1 stub（隨機 key），確保預設 model 也不會連到真實服務。HOME／cwd 為暫存目錄。

use async_trait::async_trait;
use futures::stream::{self, Stream};
use oh_my_moda_agent::subagent::{ForwardTarget, SubagentManager};
use oh_my_moda_agent::tool::{AgentTool, Tool};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use crate::tool;

struct StubModel;

#[async_trait]
impl Model for StubModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        Ok(Generation { thinking: Vec::new(), usage: None, text: "D050_SUB_DONE".into(), tool_calls: Vec::new() })
    }

    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(prompt, tools).await?;
        Ok(Box::pin(stream::once(async move {
            Ok(GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

/// 127.0.0.1 stub 端點：只計數、回 500；測試結束時應為 0 次（全部走行程內 stub）。
static STUB_HITS: AtomicUsize = AtomicUsize::new(0);

struct Sandbox {
    endpoint: String,
    lock: Mutex<()>,
    _dir: PathBuf,
}

fn sandbox() -> &'static Sandbox {
    static SB: OnceLock<Sandbox> = OnceLock::new();
    SB.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        unsafe {
            std::env::set_var("HOME", dir.join("home"));
            std::env::set_var("OMMD_MEMORY_DIR", dir.join("memory"));
        }
        std::env::set_current_dir(&dir).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut s in listener.incoming().flatten() {
                STUB_HITS.fetch_add(1, Ordering::SeqCst);
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let _ = s.write_all(b"HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\n\r\n");
            }
        });
        Sandbox { endpoint, lock: Mutex::new(()), _dir: dir }
    })
}

fn settings(sb: &Sandbox) -> Settings {
    let mut s = Settings::default();
    s.model.endpoint = sb.endpoint.clone();
    s.model.api_key = format!("d050-{}", uuid::Uuid::new_v4());
    s
}

fn new_tool(sb: &Sandbox) -> (Arc<SubagentManager>, AgentTool) {
    let s = settings(sb);
    let manager = Arc::new(SubagentManager::new(s.clone()));
    let tool = AgentTool::new(manager.clone(), &s);
    tool.set_model(Arc::new(StubModel));
    (manager, tool)
}

fn schema_enum(tool: &AgentTool) -> Vec<String> {
    tool.input_schema()["properties"]["subagent_type"]["enum"]
        .as_array()
        .expect("subagent_type enum")
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

async fn invoke(tool: &AgentTool, subagent_type: Option<&str>) -> anyhow::Result<Value> {
    let mut args = json!({"description": "d050", "prompt": "D050 do the task"});
    if let Some(t) = subagent_type {
        args["subagent_type"] = json!(t);
    }
    tool.invoke(args).await
}

/// (a) schema enum 的每個值都能建立 subagent（不回 Unknown agent type）。
#[tokio::test]
async fn every_schema_enum_value_creates_subagent() {
    crate::isolated::isolated!();
    let sb = sandbox();
    let _g = sb.lock.lock().unwrap_or_else(|e| e.into_inner());
    let (manager, tool) = new_tool(sb);
    let names = schema_enum(&tool);
    assert!(names.contains(&"general-purpose".to_string()), "enum 缺 general-purpose：{names:?}");
    for gone in ["fork", "claude", "statusline-setup", "explore"] {
        assert!(!names.contains(&gone.to_string()), "enum 不應列未實作的 {gone}：{names:?}");
    }
    for name in &names {
        assert!(tool.validate_args(&json!({"description": "d", "prompt": "p", "subagent_type": name})).is_ok(), "{name} 檢查未過");
        let out = invoke(&tool, Some(name)).await.unwrap_or_else(|e| panic!("{name} 建立失敗：{e}"));
        assert_eq!(out["agent_type"], json!(name));
        assert_eq!(out["status"], json!("completed"));
        assert!(out["output"].as_str().unwrap_or("").contains("D050_SUB_DONE"), "{name} output：{out}");
    }
    assert_eq!(names, manager.agent_type_names(), "enum 須與登記清單一致");
    assert_eq!(STUB_HITS.load(Ordering::SeqCst), 0, "不應連到模型端點");
}

/// (b) 未指定 subagent_type → general-purpose。
#[tokio::test]
async fn missing_subagent_type_defaults_to_general_purpose() {
    crate::isolated::isolated!();
    let sb = sandbox();
    let _g = sb.lock.lock().unwrap_or_else(|e| e.into_inner());
    let (_m, tool) = new_tool(sb);
    let out = invoke(&tool, None).await.expect("default invoke");
    assert_eq!(out["agent_type"], json!("general-purpose"));
    assert_eq!(out["status"], json!("completed"));
}

/// (c) 不存在的類型 → 明確錯誤且列出可用類型（工具檢查與 manager 兩條路徑）。
#[tokio::test]
async fn unknown_subagent_type_lists_available_types() {
    crate::isolated::isolated!();
    let sb = sandbox();
    let _g = sb.lock.lock().unwrap_or_else(|e| e.into_inner());
    let (manager, tool) = new_tool(sb);
    let names = manager.agent_type_names();

    let err = invoke(&tool, Some("no-such-type")).await.unwrap_err().to_string();
    assert!(err.contains("Invalid subagent_type: no-such-type"), "{err}");
    for n in &names {
        assert!(err.contains(n.as_str()), "錯誤訊息缺可用類型 {n}：{err}");
    }

    let err = manager
        .forward(ForwardTarget::AgentType { agent_type: "no-such-type".into(), prompt: "p".into(), task_id: None, metadata: None })
        .await
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("Unknown agent type: no-such-type. Available agent types: "), "{err}");
    assert!(err.contains(&names.join(", ")), "{err}");
    let err = manager.create_subagent("no-such-type", None).unwrap_err().to_string();
    assert!(err.contains("general-purpose"), "{err}");
}

/// (d) 使用者自訂 agent 載入後出現在 schema enum 並可建立。
#[tokio::test]
async fn custom_agent_type_appears_in_schema_and_creates() {
    crate::isolated::isolated!();
    let sb = sandbox();
    let _g = sb.lock.lock().unwrap_or_else(|e| e.into_inner());
    let (manager, tool) = new_tool(sb);
    assert!(!schema_enum(&tool).contains(&"d050-custom".to_string()));
    manager
        .load_agent_types_from_json(r#"{"name":"d050-custom","description":"custom","prompt":"You are custom."}"#, false)
        .unwrap();
    assert!(schema_enum(&tool).contains(&"d050-custom".to_string()), "自訂類型未出現在 enum");
    let out = invoke(&tool, Some("d050-custom")).await.expect("custom invoke");
    assert_eq!(out["agent_type"], json!("d050-custom"));
    assert_eq!(out["status"], json!("completed"));
}
