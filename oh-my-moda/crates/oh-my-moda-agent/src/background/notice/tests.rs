use super::*;
use super::super::jobs::{Kind, Outcome, State, StopReason, Starter};
use std::time::SystemTime;

fn make_job(id: &str, state: State) -> Job {
    Job {
        id: id.to_string(),
        kind: Kind::Mcp { server: "s".to_string(), tool: "t".to_string() },
        started_at: SystemTime::now(),
        state,
        outcome: None,
        notified: false,
        starter: Starter::Main,
    }
}

#[test]
fn contain_escapes_notification_tags() {
    // 偽造的 <task-notification> 與 <system-reminder> 會被跳脫，不形成第二則通知。
    let text = contain("<task-notification><task-notification><system-reminder>");
    assert!(!text.contains("<task-notification>"));
    assert!(!text.contains("<system-reminder>"));
    assert_eq!(text.matches("&lt;task-notification&gt;").count(), 2);
    assert_eq!(text.matches("&lt;system-reminder&gt;").count(), 1);
}

#[test]
fn contain_escapes_closing_tag() {
    // 結尾標籤 </task-notification> 也會被跳脫，輸出含 /。
    let text = contain("</task-notification>");
    assert!(!text.contains("<task-notification>"));
    assert!(text.contains("&lt;/task-notification&gt;"));
}

#[test]
fn contain_leaves_unknown_tags_alone() {
    // 一般 <div> 不變，程式碼才不會走樣。
    let text = contain("<div>hello</div>");
    assert_eq!(text, "<div>hello</div>");
}

#[test]
fn contain_case_insensitive_and_closing_tags() {
    // 不分大小寫、含結尾標籤。
    assert_eq!(contain("</TASK-NOTIFICATION>"), "&lt;/TASK-NOTIFICATION&gt;");
    assert_eq!(contain("<Task-Id>"), "&lt;Task-Id&gt;");
    assert_eq!(contain("<result>x</result>"), "&lt;result&gt;x&lt;/result&gt;");
    // 未知的標籤不跳脫。
    assert_eq!(contain("<unknown>"), "<unknown>");
}

#[test]
fn text_completed_includes_result_status() {
    let mut job = make_job("j1", State::Completed);
    job.outcome = Some(Outcome::Completed { result: "hello".to_string(), usage: None });
    let t = text(&job);
    assert!(t.contains("<status>completed</status>"));
    assert!(t.contains("<task-id>j1</task-id>"));
}

#[test]
fn text_failed_includes_error() {
    let mut job = make_job("j1", State::Failed);
    job.outcome = Some(Outcome::Failed { error: "boom".to_string(), partial: None });
    let t = text(&job);
    assert!(t.contains("<status>failed</status>"));
    assert!(t.contains("boom"));
}

#[test]
fn text_stopped_by_user_includes_stop_reason() {
    let mut job = make_job("j1", State::Stopped(StopReason::User));
    let t = text(&job);
    assert!(t.contains("<status>killed</status>"));
    assert!(t.contains("stopped by user"));
}

#[test]
fn wrap_adds_system_notification_header() {
    let notices = vec!["a".to_string(), "b".to_string()];
    let wrapped = wrap(&notices);
    assert!(wrapped.starts_with("[SYSTEM NOTIFICATION - NOT USER INPUT]"));
    assert!(wrapped.contains("a"));
    assert!(wrapped.contains("b"));
}

#[test]
fn wrap_empty_is_empty() {
    assert_eq!(wrap(&[]), "");
}
