use super::{task_create::TaskCreate, task_get::TaskGet, task_list::TaskList, task_update::TaskUpdate, task_store};
use crate::tool::{Tool, validate_args};
use serde_json::{json, Value};
use std::env;
use std::path::PathBuf;
use tempfile::tempdir;

fn set_home(dir: &std::path::Path) {
    unsafe { env::set_var("HOME", dir) };
    unsafe { env::remove_var("OMD_TASK_LIST_ID") };
    unsafe { env::remove_var("CLAUDE_CODE_TASK_LIST_ID") };
}

#[test]
fn env_list_dir_rejects_path_traversal_name() {
    let dir = tempdir().unwrap();
    set_home(dir.path());
    unsafe { env::set_var("OMD_TASK_LIST_ID", "../evil") };
    assert!(task_store::env_list_dir().is_err());
    unsafe { env::remove_var("OMD_TASK_LIST_ID") };
}

#[test]
fn safe_name_rejects_illegal() {
    assert!(task_store::safe_name("ok.name-1").is_ok());
    assert!(task_store::safe_name("..").is_err());
    assert!(task_store::safe_name(".").is_err());
    assert!(task_store::safe_name("a/b").is_err());
    assert!(task_store::safe_name("a\\b").is_err());
    assert!(task_store::safe_name("").is_err());
    assert!(task_store::safe_name("a b").is_err());
}

#[test]
fn create_read_update_list_cycle() {
    let dir = tempdir().unwrap();
    let d = dir.path().to_path_buf();
    let t = task_store::create_task(&d, "a".into(), Some("d".into()), None).unwrap();
    assert_eq!(t.id, "1");
    assert_eq!(t.status, task_store::TaskStatus::Pending);
    let got = task_store::read_task(&d, &t.id).unwrap().unwrap();
    assert_eq!(got.subject, "a");
    let t2 = task_store::create_task(&d, "b".into(), None, None).unwrap();
    assert_eq!(t2.id, "2");
    let list = task_store::list_tasks(&d).unwrap();
    assert_eq!(list.len(), 2);
    // 更新狀態
    let updated = task_store::update_task(&d, &t.id, None, None, None, Some(task_store::TaskStatus::InProgress)).unwrap().unwrap();
    assert_eq!(updated.status, task_store::TaskStatus::InProgress);
    // 刪除
    let deleted = task_store::update_task(&d, &t.id, None, None, None, Some(task_store::TaskStatus::Deleted)).unwrap().unwrap();
    assert_eq!(deleted.status, task_store::TaskStatus::Deleted);
    let list = task_store::list_tasks(&d).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "2");
    // 已刪除不再可讀
    assert!(task_store::read_task(&d, &t.id).unwrap().is_none());
    // id 不重複：再建仍為 3
    let t3 = task_store::create_task(&d, "c".into(), None, None).unwrap();
    assert_eq!(t3.id, "3");
}

#[test]
fn update_resolves_id_and_active_form_aliases() {
    let dir = tempdir().unwrap();
    let d = dir.path().to_path_buf();
    let t = task_store::create_task(&d, "a".into(), None, Some("do a".into())).unwrap();
    // 用 id 與 active_form 別名更新
    let updated = task_store::update_task(&d, &t.id, None, None, Some(Some("do a now".into())), Some(task_store::TaskStatus::Completed)).unwrap().unwrap();
    assert_eq!(updated.active_form.as_deref(), Some("do a now"));
    assert_eq!(updated.status, task_store::TaskStatus::Completed);
    // taskId 欄位也能作為 id
    let updated = task_store::update_task(&d, &t.id, Some("a2".into()), None, None, None).unwrap().unwrap();
    assert_eq!(updated.subject, "a2");
    assert!(task_store::read_task(&d, "nope").unwrap().is_none());
}

#[tokio::test]
async fn task_create_tool_end_to_end() {
    let dir = tempdir().unwrap();
    set_home(dir.path());
    let tool = TaskCreate::new();
    assert_eq!(tool.name(), "taskcreate");
    assert!(!tool.requires_permission());
    assert!(validate_args(&json!({"subject":"x","extra":1}), &tool.input_schema()).is_err());
    assert!(tool.invoke(json!({})).await.is_err());
    let out = tool
        .invoke(json!({ "subject": "hello", "description": "d" }))
        .await
        .unwrap();
    assert_eq!(out["task"]["id"], "1");
    assert_eq!(out["task"]["subject"], "hello");
}

#[tokio::test]
async fn task_get_update_list_tools() {
    let dir = tempdir().unwrap();
    set_home(dir.path());
    let create = TaskCreate::new();
    let out = create.invoke(json!({ "subject": "s1" })).await.unwrap();
    let id = out["task"]["id"].as_str().unwrap().to_string();

    let get = TaskGet::new();
    let g = get.invoke(json!({ "taskId": &id })).await.unwrap();
    assert_eq!(g["task"]["id"], id);
    assert!(get.invoke(json!({ "taskId": "nope" })).await.is_err());

    let update = TaskUpdate::new();
    let u = update
        .invoke(json!({ "taskId": &id, "status": "in_progress" }))
        .await
        .unwrap();
    assert_eq!(u["task"]["status"], "in_progress");
    // 含錯別名 id / active_form
    let u2 = update
        .invoke(json!({ "id": &id, "active_form": "af", "status": "completed" }))
        .await
        .unwrap();
    assert_eq!(u2["task"]["activeForm"], "af");
    assert_eq!(u2["task"]["status"], "completed");

    let list = TaskList::new();
    let l = list.invoke(json!({})).await.unwrap();
    let tasks = l["tasks"].as_array().unwrap();
    assert!(tasks.iter().any(|t| t["id"] == id && t["status"] == "completed"));

    // 刪除後不列入
    update
        .invoke(json!({ "taskId": &id, "status": "deleted" }))
        .await
        .unwrap();
    let l = list.invoke(json!({})).await.unwrap();
    assert!(l["tasks"].as_array().unwrap().is_empty());
}
