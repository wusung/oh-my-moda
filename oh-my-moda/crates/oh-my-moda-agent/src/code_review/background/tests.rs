use super::*;

fn note(result: Result<&str, &str>, secs: u64) -> Notification {
    Notification {
        task_id: "code-review-1".into(),
        command: "/code-review".into(),
        result: result.map(str::to_string).map_err(str::to_string),
        elapsed: Duration::from_secs(secs),
    }
}

#[test]
fn headline_matches_claude_code_wording() {
    assert_eq!(note(Ok("x"), 40).headline(), "Agent \"/code-review\" finished · 40s");
    assert_eq!(note(Err("x"), 65).headline(), "Agent \"/code-review\" failed · 1m 5s");
}

#[test]
fn prompt_carries_status_summary_result_and_usage() {
    let p = note(Ok("1. a.rs:2 bug"), 2).to_prompt();
    assert!(p.starts_with("<task-notification>\n") && p.ends_with("</task-notification>"), "{p}");
    assert!(p.contains("<status>completed</status>"), "{p}");
    assert!(p.contains("<summary>Agent \"/code-review\" finished</summary>"), "{p}");
    assert!(p.contains("<result>\n1. a.rs:2 bug\n</result>"), "{p}");
    assert!(p.contains("<duration_ms>2000</duration_ms>"), "{p}");
    assert!(note(Err("no base"), 0).to_prompt().contains("<status>failed</status>"));
}

#[test]
fn wait_ready_returns_immediately_when_idle() {
    assert!(!BackgroundReviews::default().wait_ready());
}
