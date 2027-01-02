//! SA-195：TaskCreate／TaskGet／TaskUpdate／TaskList 工具與持久化（REQ-195 第 1 批）。
//! 前綴 sa195_；改環境變數（HOME）的第一行 isolated!()；本機 stub HOME。

use oh_my_moda_agent::tool::task::{
    task_create::TaskCreate, task_get::TaskGet, task_list::TaskList, task_update::TaskUpdate,
};
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_model::traits::{Generation, Model};
use serde_json::json;
use std::collections::BTreeSet;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

static TASK_ENV_LOCK: Mutex<()> = Mutex::new(());

struct AgentModel;

#[async_trait]
impl Model for AgentModel {
    async fn generate(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> anyhow::Result<Generation> {
        anyhow::bail!("registration test does not call the model")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> anyhow::Result<Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>> {
        anyhow::bail!("registration test does not call the model")
    }
}

/// 真實 Agent 工具清單：四項 Task 工具註冊於預設會話，不含 todowrite（非直接 new()）。
#[test]
fn sa195_task_tools_registered_on_default_agent() {
    let _g = TASK_ENV_LOCK.lock().unwrap();
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    unsafe {
        std::env::remove_var("OMD_ENABLE_TASKS");
        std::env::remove_var("CLAUDE_CODE_ENABLE_TASKS");
        std::env::set_var("HOME", dir.path())
    };
    let model = Arc::new(AgentModel);
    let settings = Arc::new(oh_my_moda_config::settings::Settings::default());
    let agent = oh_my_moda_agent::Agent::new(model, settings);
    let names: BTreeSet<String> = agent.tools.keys().cloned().collect();
    for n in ["taskcreate", "taskget", "tasklist", "taskupdate"] {
        assert!(names.contains(n), "預設應註冊 {n}，實際: {names:?}");
    }
    assert!(!names.contains("todowrite"), "預設不得含 todowrite，實際: {names:?}");
}

/// `*_ENABLE_TASKS=0` 時只保留 todowrite（與上一個測試透過 TASK_ENV_LOCK 序列化，避免 env 競爭）。
#[test]
fn sa195_task_tools_disabled_when_enable_tasks_is_0() {
    let _g = TASK_ENV_LOCK.lock().unwrap();
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("OMD_ENABLE_TASKS", "0") };
    let model = Arc::new(AgentModel);
    let settings = Arc::new(oh_my_moda_config::settings::Settings::default());
    let agent = oh_my_moda_agent::Agent::new(model, settings);
    let names: BTreeSet<String> = agent.tools.keys().cloned().collect();
    assert!(names.contains("todowrite"), "設 =0 時應保留 todowrite，實際: {names:?}");
    for n in ["taskcreate", "taskget", "tasklist", "taskupdate"] {
        assert!(!names.contains(n), "設 =0 時不得註冊 {n}，實際: {names:?}");
    }
    unsafe { std::env::remove_var("OMD_ENABLE_TASKS") };
}

#[tokio::test]
async fn sa195_task_create_get_update_list() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("HOME", dir.path()) };
    let (create, get, update, list) = (TaskCreate::new(), TaskGet::new(), TaskUpdate::new(), TaskList::new());

    let out = create
        .invoke(json!({ "subject": "sa195-a", "description": "d" }))
        .await
        .unwrap();
    let id = out["task"]["id"].as_str().unwrap().to_string();
    assert_eq!(out["task"]["subject"], "sa195-a");

    let g = get.invoke(json!({ "taskId": &id })).await.unwrap();
    assert_eq!(g["task"]["id"], id);

    let u = update
        .invoke(json!({ "taskId": &id, "status": "in_progress" }))
        .await
        .unwrap();
    assert_eq!(u["task"]["status"], "in_progress");

    let l = list.invoke(json!({})).await.unwrap();
    assert_eq!(l["tasks"].as_array().unwrap().len(), 1);

    update
        .invoke(json!({ "taskId": &id, "status": "deleted" }))
        .await
        .unwrap();
    let l = list.invoke(json!({})).await.unwrap();
    assert_eq!(l["tasks"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn sa195_task_shared_list_via_env() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("HOME", dir.path()) };
    unsafe { std::env::set_var("OMD_TASK_LIST_ID", "proj") };
    let (create, list) = (TaskCreate::new(), TaskList::new());
    create.invoke(json!({ "subject": "shared-1" })).await.unwrap();
    let l = list.invoke(json!({})).await.unwrap();
    assert_eq!(l["tasks"].as_array().unwrap().len(), 1);
    unsafe { std::env::remove_var("OMD_TASK_LIST_ID") };
}
