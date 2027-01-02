//! D-063：`OMMD_SESSION_ID` 沒有寫入者 → TodoWrite 每次失敗、Bash 內 `ommd usage` 拿不到目前會話。
//! 修正：CLI 載入會話後 `Agent::bind_session` 注入 todowrite context，bash 子程序 env 帶 session id。
//! 本檔測試不設定本行程的 `OMMD_SESSION_ID`。

use async_trait::async_trait;
use futures::stream::{self, Stream};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::todo::load_todos_for_session;
use oh_my_moda_agent::tool::{BashTool, TodoContext, TodoWrite, Tool};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{json, Value};
use std::pin::Pin;
use std::sync::Arc;
use uuid::Uuid;
use crate::tool;

struct NoopModel;

#[async_trait]
impl Model for NoopModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        Ok(Generation { thinking: Vec::new(), text: String::new(), tool_calls: Vec::new(), usage: None })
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

fn new_session(dir: &std::path::Path) -> (SessionStore, Uuid) {
    let store = SessionStore::new(dir.to_path_buf());
    let id = Uuid::new_v4();
    store.load_or_create(id).expect("create session");
    (store, id)
}

fn todo_contents(store: &SessionStore, id: &Uuid) -> Vec<String> {
    let list = load_todos_for_session(store, id).expect("load todos");
    list.items().iter().map(|i| i.content.clone()).collect()
}

/// (a) with_context 注入後不需環境變數即寫入該會話的 todos。
#[tokio::test]
async fn todowrite_with_context_writes_session_todos_without_env() {
    let dir = tempfile::tempdir().unwrap();
    let (store, id) = new_session(dir.path());
    let tool = TodoWrite::with_context(TodoContext {
        sessions_dir: dir.path().to_path_buf(),
        session_id: id.to_string(),
    });
    tool.invoke(json!({"operation": "create", "content": "d063-ctx"})).await.expect("todowrite create");
    assert_eq!(todo_contents(&store, &id), vec!["d063-ctx".to_string()]);
}

/// (b) Bash 子程序 env 的 OMMD_SESSION_ID 等於綁定的 session id。
#[tokio::test]
async fn bash_with_session_id_exports_env_to_child() {
    let id = Uuid::new_v4().to_string();
    let out = BashTool::with_session_id(id.clone())
        .invoke(json!({"command": "printf %s \"$OMMD_SESSION_ID\""}))
        .await
        .expect("bash");
    assert_eq!(out["stdout"].as_str(), Some(id.as_str()));
}

/// 未綁定時 bash 不憑空帶入 session id（本行程未設定該變數）。
#[tokio::test]
async fn bash_without_session_id_does_not_export() {
    if std::env::var_os("OMMD_SESSION_ID").is_some() {
        return; // 外部環境已設定時無法判定，略過
    }
    let out = BashTool::new()
        .invoke(json!({"command": "printf %s \"${OMMD_SESSION_ID-unset}\""}))
        .await
        .expect("bash");
    assert_eq!(out["stdout"].as_str(), Some("unset"));
}

/// Agent::bind_session 讓 agent 已登記的 todowrite／bash 都使用目前會話。
#[tokio::test]
async fn agent_bind_session_rebinds_todowrite_and_bash() {
    let dir = tempfile::tempdir().unwrap();
    let (store, id) = new_session(dir.path());
    let settings = Arc::new(Settings {
        tools: Some(vec!["todowrite".to_string(), "bash".to_string()]),
        ..Settings::default()
    });
    let mut agent = Agent::new(Arc::new(NoopModel), settings);
    assert!(agent.tools.contains_key("todowrite") && agent.tools.contains_key("bash"));
    agent.bind_session(dir.path().to_path_buf(), &id);

    agent.tools["todowrite"]
        .invoke(json!({"operation": "create", "content": "d063-agent"}))
        .await
        .expect("todowrite via agent");
    assert_eq!(todo_contents(&store, &id), vec!["d063-agent".to_string()]);

    let out = agent.tools["bash"]
        .invoke(json!({"command": "printf %s \"$OMMD_SESSION_ID\""}))
        .await
        .expect("bash via agent");
    assert_eq!(out["stdout"].as_str(), Some(id.to_string().as_str()));
}

/// bind_session 只替換既有工具，不新增未登記的工具。
#[test]
fn bind_session_does_not_add_unregistered_tools() {
    let settings = Settings { tools: Some(Vec::new()), ..Settings::default() };
    let mut agent = Agent::new(Arc::new(NoopModel), Arc::new(settings));
    agent.bind_session(std::env::temp_dir(), &Uuid::new_v4());
    assert!(!agent.tools.contains_key("todowrite"));
    assert!(!agent.tools.contains_key("bash"));
}
