use super::*;
use oh_my_moda_agent::cli_session_store::SessionRecord;
use oh_my_moda_agent::session::{BackgroundSession, SessionStatus};
use oh_my_moda_agent::subagent::IsolationMode;
use uuid::Uuid;

fn bg_session(id: &str) -> BackgroundSession {
    BackgroundSession {
        id: Uuid::parse_str(id).unwrap(),
        name: Some("bg1".to_string()),
        status: SessionStatus::Idle,
        subagent_id: None,
        worktree_path: None,
        agent_type: "default".to_string(),
        isolation: IsolationMode::None,
        created_at: std::time::SystemTime::now(),
        last_accessed: std::time::SystemTime::now(),
        teleport_mode: false,
    }
}

fn stored_record(id: &str, name: Option<&str>, created: u64, last_used: u64) -> SessionRecord {
    SessionRecord {
        id: id.to_string(),
        created_unix: created,
        last_used_unix: last_used,
        runs: 2,
        pr: None,
        name: name.map(|n| n.to_string()),
        cwd: None,
        task: None,
        agent: None,
        agent_prompt: None,
        agent_model: None,
        agent_provider: None,
        todos: None,
    }
}

/// D-008: stored sessions（--print 等非互動 session）列出 id 與起訖時間。
#[test]
fn render_list_includes_stored_sessions_with_id_and_timestamps() {
    let out = render_list(
        vec![bg_session("11111111-1111-1111-1111-111111111111")],
        vec![stored_record(
            "22222222-2222-2222-2222-222222222222",
            Some("print-session"),
            1_735_689_600,
            1_735_689_700,
        )],
    );
    assert!(out.contains("Background sessions:"));
    assert!(out.contains("11111111-1111-1111-1111-111111111111"));
    assert!(out.contains("Stored sessions:"));
    assert!(out.contains("22222222-2222-2222-2222-222222222222"));
    assert!(out.contains("print-session"));
    // 1735689600 = 2025-01-01 00:00:00 UTC；1735689700 = 00:01:40 UTC
    assert!(out.contains("2025-01-01 00:00:00 UTC"));
    assert!(out.contains("2025-01-01 00:01:40 UTC"));
}

/// D-008: 無 session 時兩類皆回報空，既有「No background sessions.」行維持不變。
#[test]
fn render_list_empty_reports_none() {
    let out = render_list(vec![], vec![]);
    assert!(out.contains("No background sessions."));
    assert!(out.contains("No stored sessions."));
    assert!(!out.contains("Stored sessions:"));
}

/// D-008: 僅 background 時不列 stored 區塊。
#[test]
fn render_list_background_only() {
    let out = render_list(vec![bg_session("33333333-3333-3333-3333-333333333333")], vec![]);
    assert!(out.contains("Background sessions:"));
    assert!(out.contains("33333333-3333-3333-3333-333333333333"));
    assert!(out.contains("No stored sessions."));
    assert!(!out.contains("Stored sessions:"));
}
