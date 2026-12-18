//! D-026：session 與工作樹（worktree）任務（task）對應邏輯的測試。
//!
//! 測試不碰實作檔（AGENTS.md「程式碼結構：模組化」）：僅透過 `session_task` 公開 API
//! 驗證 task 推導與對應驗證。

use oh_my_moda_agent::cli_session_store::SessionRecord;
use oh_my_moda_agent::session_task::{task_compatible, task_from_cwd, validate_task_correspondence};
use serde_json;
use std::path::Path;

#[test]
fn task_from_cwd_extracts_worktree_task() {
    assert_eq!(
        task_from_cwd(Path::new(
            "/home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda"
        )),
        Some("SA-204-swe-ommd".to_string())
    );
    assert_eq!(
        task_from_cwd(Path::new(
            "/home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676/oh-my-moda"
        )),
        Some("D-026-swe-20261676".to_string())
    );
    assert_eq!(
        task_from_cwd(Path::new("/home/ubuntu/Workspace/oh-my-moda-wt/SA-001-swe-ommd")),
        Some("SA-001-swe-ommd".to_string())
    );
}

#[test]
fn task_from_cwd_returns_none_for_non_worktree() {
    assert_eq!(task_from_cwd(Path::new("/home/ubuntu/Workspace/oh-my-moda/oh-my-moda")), None);
    assert_eq!(task_from_cwd(Path::new("/tmp")), None);
    assert_eq!(task_from_cwd(Path::new(".")), None);
    assert_eq!(
        task_from_cwd(Path::new("/home/ubuntu/Workspace/oh-my-moda-wt/SA-xxx-swe-ommd")),
        None
    );
}

#[test]
fn task_from_cwd_matches_first_task_component() {
    assert_eq!(
        task_from_cwd(Path::new("/SA-204-swe-ommd/D-026-swe-20261676/x")),
        Some("SA-204-swe-ommd".to_string())
    );
}

#[test]
fn task_compatible_accepts_missing_side() {
    assert!(task_compatible(None, Some("SA-204-swe-ommd")));
    assert!(task_compatible(Some("SA-204-swe-ommd"), None));
    assert!(task_compatible(None, None));
}

#[test]
fn task_compatible_requires_equality_when_both_present() {
    assert!(task_compatible(Some("SA-204-swe-ommd"), Some("SA-204-swe-ommd")));
    assert!(!task_compatible(
        Some("SA-001-swe-ommd"),
        Some("SA-204-swe-ommd")
    ));
}

#[test]
fn validate_task_correspondence_mismatch_reports_tasks() {
    let err = validate_task_correspondence(
        Some("SA-001-swe-ommd"),
        Path::new("/home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda"),
    )
    .unwrap_err();
    assert!(err.contains("SA-001-swe-ommd"));
    assert!(err.contains("SA-204-swe-ommd"));
}

#[test]
fn validate_task_correspondence_match_is_ok() {
    assert!(validate_task_correspondence(
        Some("D-026-swe-20261676"),
        Path::new("/home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676/oh-my-moda"),
    )
    .is_ok());
}

#[test]
fn validate_task_correspondence_missing_task_or_cwd_is_ok() {
    assert!(validate_task_correspondence(
        None,
        Path::new("/home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda"),
    )
    .is_ok());
    assert!(validate_task_correspondence(
        Some("SA-204-swe-ommd"),
        Path::new("/home/ubuntu/Workspace/oh-my-moda"),
    )
    .is_ok());
}

#[test]
fn session_record_round_trip_preserves_task() {
    let record = SessionRecord {
        id: "00000000-0000-4000-8000-000000000000".to_string(),
        created_unix: 1,
        last_used_unix: 2,
        runs: 1,
        pr: None,
        name: None,
        cwd: Some(
            "/home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda".to_string(),
        ),
        task: Some("SA-204-swe-ommd".to_string()),
    };
    let json = serde_json::to_string(&record).unwrap();
    let back: SessionRecord = serde_json::from_str(&json).unwrap();
    assert_eq!(back.task, Some("SA-204-swe-ommd".to_string()));
    assert_eq!(back.cwd, record.cwd);
}

#[test]
fn session_record_old_json_without_task_deserializes() {
    let json = r#"{"id":"00000000-0000-4000-8000-000000000000","created_unix":1,"last_used_unix":2,"runs":1,"pr":null,"name":null,"cwd":"/tmp"}"#;
    let record: SessionRecord = serde_json::from_str(json).unwrap();
    assert_eq!(record.task, None);
    assert_eq!(record.cwd, Some("/tmp".to_string()));
}
