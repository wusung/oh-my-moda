use super::*;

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
fn render_stored_includes_id_and_timestamps() {
    let out = render_stored(vec![stored_record(
        "22222222-2222-2222-2222-222222222222",
        Some("print-session"),
        1_735_689_600,
        1_735_689_700,
    )]);
    assert!(out.contains("Stored sessions:"));
    assert!(out.contains("22222222-2222-2222-2222-222222222222"));
    assert!(out.contains("print-session"));
    // 1735689600 = 2025-01-01 00:00:00 UTC；1735689700 = 00:01:40 UTC
    assert!(out.contains("2025-01-01 00:00:00 UTC"));
    assert!(out.contains("2025-01-01 00:01:40 UTC"));
}

/// D-008: 無已儲存對話時回報空。
#[test]
fn render_stored_empty_reports_none() {
    let out = render_stored(vec![]);
    assert!(out.contains("No stored sessions."));
    assert!(!out.contains("Stored sessions:"));
}
