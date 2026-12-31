//! ultrareview 純函式單元測試（REQ-060）。
use super::*;
use crate::code_review::{Finding, Severity, Tag};

fn finding(tags: Vec<Tag>) -> ReviewFinding {
    ReviewFinding {
        finding: Finding { branch: String::new(), file: "a.rs".into(), line: Some(3), message: "bad".into(), severity: Severity::Error },
        tags,
        suggestion: "fix it".into(),
    }
}

fn report(failed: Vec<FailedAgent>) -> UltraReport {
    UltraReport {
        description: "HEAD vs main".into(),
        pr: None,
        reviewers: ultra_plan().reviewers,
        findings: vec![finding(vec![Tag::Nit])],
        failed,
        tokens: 0,
    }
}

#[test]
fn pr_number_detection() {
    assert!(is_pr_number("123") && is_pr_number("#7"));
    assert!(!is_pr_number("main") && !is_pr_number("") && !is_pr_number("12a"));
}

#[test]
fn json_lists_findings_and_failed_agents() {
    let r = report(vec![FailedAgent { agent: "security".into(), error: "boom".into() }]);
    let v = to_json(&r);
    assert_eq!(v["findings"][0]["file"], "a.rs");
    assert_eq!(v["findings"][0]["line"], 3);
    assert_eq!(v["findings"][0]["tags"][0], "Nit");
    assert_eq!(v["failed_agents"][0]["agent"], "security");
    assert_eq!(v["review_agents"].as_array().unwrap().len(), 4);
}

#[test]
fn text_and_post_body_note_failed_agents() {
    let r = report(vec![FailedAgent { agent: "security".into(), error: "boom".into() }]);
    let text = render_text(&r);
    assert!(text.contains("1. a.rs:3 — bad [Nit]") && text.contains("Suggested fix: fix it"), "{text}");
    assert!(text.contains("1 of 4 review agents failed") && text.contains("security: boom"), "{text}");
    let body = post_body(&r);
    assert!(body.contains("a.rs:3 — bad") && body.contains("security: boom"), "{body}");
}

#[test]
fn timeout_message_names_minutes() {
    let msg = UltraError::Timeout(Duration::from_secs(60)).to_string();
    assert!(msg.contains("timed out after 1 minute"), "{msg}");
}
