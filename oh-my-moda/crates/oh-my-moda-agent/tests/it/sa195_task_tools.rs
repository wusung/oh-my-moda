//! SA-195：TaskCreate／TaskGet／TaskUpdate／TaskList 工具與持久化（REQ-195 第 1 批）。
//! 前綴 sa195_；改環境變數（HOME）的第一行 isolated!()；本機 stub HOME。

use oh_my_moda_agent::tool::task::{
    task_create::TaskCreate, task_get::TaskGet, task_list::TaskList, task_update::TaskUpdate,
};
use oh_my_moda_agent::tool::Tool;
use serde_json::json;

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
