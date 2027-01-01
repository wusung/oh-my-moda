use super::*;
use crate::background::jobs::{self, Kind, Outcome, State};
use crate::tool::bash::tasks;
use serde_json::json;
use std::time::SystemTime;
use uuid::Uuid;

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
        .unwrap_err();
    assert_eq!(result.to_string(), "找不到該背景項目。");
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
        .unwrap_err();
    assert_eq!(result.to_string(), "找不到該背景項目。");
}

#[tokio::test]
async fn a_subagent_cannot_stop_others() {
    let _lock = jobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    jobs::clear_all_for_test();
    let _ = tasks::remove_entry("ts-other");

    let other_id = Uuid::new_v4();

    // 用子代理身分建立一筆 job（ starter = Subagent(other_id) ）
    tasks::with_subagent_starter(other_id, async {
        let work = async {
            std::future::pending::<()>().await;
            Outcome::Completed { result: "ok".to_string(), usage: None }
        };
        assert!(jobs::start(
            "ts-other".to_string(),
            Kind::Agent { agent_type: "test".to_string(), description: "other's task".to_string(), tool_use_id: None },
            SystemTime::now(),
            Box::pin(work),
        )
        .is_ok());
    }).await;

    tokio::task::yield_now().await;

    // 預設 starter 為 Main，試圖停止他人項目 → 應回「找不到」錯誤
    let result = TaskStopTool::new()
        .invoke(json!({"task_id": "ts-other"}))
        .await
        .unwrap_err();
    assert_eq!(result.to_string(), "找不到該背景項目。");

    // 對照：同一啟動者（Subagent(other_id)）可停自己的項目
    let result = tasks::with_subagent_starter(other_id, async {
        TaskStopTool::new().invoke(json!({"task_id": "ts-other"})).await
    }).await;
    assert!(result.is_ok());
    let value = result.unwrap();
    assert_eq!(
        value.get("message").and_then(|v| v.as_str()).unwrap(),
        "Successfully stopped task: ts-other (other's task)"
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
