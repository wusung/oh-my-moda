use super::*;
use crate::background::jobs::{self, Kind, Outcome, State};
use crate::tool::bash::tasks;
use serde_json::json;
use std::time::SystemTime;

#[tokio::test]
async fn task_stop_stops_agent_job() {
    let _lock = jobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    jobs::clear_all_for_test();

    let work = async {
        std::future::pending::<()>().await;
        Outcome::Completed { result: "ok".to_string(), usage: None }
    };

    assert!(jobs::start(
        "ts-j1".to_string(),
        Kind::Agent { agent_type: "test".to_string(), description: "test task".to_string(), tool_use_id: None },
        SystemTime::now(),
        Box::pin(work),
    )
    .is_ok());

    tokio::task::yield_now().await;

    let result = TaskStopTool::new()
        .invoke(json!({"task_id": "ts-j1"}))
        .await
        .unwrap();
    assert_eq!(
        result.get("message").and_then(|v| v.as_str()).unwrap(),
        "Successfully stopped task: ts-j1 (test task)"
    );
    assert_eq!(result.get("task_type").and_then(|v| v.as_str()).unwrap(), "local_agent");
    assert_eq!(result.get("command").and_then(|v| v.as_str()).unwrap(), "test task");

    let job = jobs::entry("ts-j1").unwrap();
    assert!(matches!(job.state, State::Stopped(_)));
}

#[tokio::test]
async fn task_stop_stops_mcp_job() {
    let _lock = jobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = tasks::remove_entry("ts-j2");
    jobs::clear_all_for_test();

    let work = async {
        std::future::pending::<()>().await;
        Outcome::Completed { result: "ok".to_string(), usage: None }
    };

    assert!(jobs::start(
        "ts-j2".to_string(),
        Kind::Mcp { server: "ci".to_string(), tool: "build".to_string() },
        SystemTime::now(),
        Box::pin(work),
    )
    .is_ok());

    tokio::task::yield_now().await;

    let result = TaskStopTool::new()
        .invoke(json!({"task_id": "ts-j2"}))
        .await
        .unwrap();
    assert_eq!(
        result.get("message").and_then(|v| v.as_str()).unwrap(),
        "Successfully stopped task: ts-j2 (ci/build)"
    );
    assert_eq!(result.get("task_type").and_then(|v| v.as_str()).unwrap(), "mcp");
    assert_eq!(result.get("command").and_then(|v| v.as_str()).unwrap(), "MCP ci/build");

    let job = jobs::entry("ts-j2").unwrap();
    assert!(matches!(job.state, State::Stopped(_)));
}

#[tokio::test]
async fn task_stop_nonexistent_returns_not_found() {
    let _lock = jobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = tasks::remove_entry("no-such-task");
    jobs::clear_all_for_test();

    let result = TaskStopTool::new()
        .invoke(json!({"task_id": "no-such-task"}))
        .await
        .unwrap();
    assert_eq!(
        result.get("message").and_then(|v| v.as_str()).unwrap(),
        "找不到該背景項目。"
    );
    assert_eq!(result.get("type").and_then(|v| v.as_str()).unwrap(), "error");
}

#[tokio::test]
async fn task_stop_already_stopped_returns_not_found() {
    let _lock = jobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    jobs::clear_all_for_test();

    let work = async {
        std::future::pending::<()>().await;
        Outcome::Completed { result: "ok".to_string(), usage: None }
    };

    assert!(jobs::start(
        "ts-j3".to_string(),
        Kind::Agent { agent_type: "test".to_string(), description: "already stopped".to_string(), tool_use_id: None },
        SystemTime::now(),
        Box::pin(work),
    )
    .is_ok());

    tokio::task::yield_now().await;

    // Stop once
    TaskStopTool::new()
        .invoke(json!({"task_id": "ts-j3"}))
        .await
        .unwrap();

    // Stop again - should be not found since it's now Stopped
    let result = TaskStopTool::new()
        .invoke(json!({"task_id": "ts-j3"}))
        .await
        .unwrap();
    assert_eq!(
        result.get("message").and_then(|v| v.as_str()).unwrap(),
        "找不到該背景項目。"
    );
}

#[test]
fn task_stop_name_and_schema() {
    let tool = TaskStopTool::new();
    assert_eq!(tool.name(), "TaskStop");
    assert!(!tool.requires_permission());
    let schema = tool.input_schema();
    assert!(schema.get("required").and_then(|v| v.as_array()).unwrap().contains(&json!("task_id")));
}
