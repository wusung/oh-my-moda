use super::*;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::Arc;

fn note(result: Result<&str, &str>, secs: u64) -> Notification {
    Notification {
        task_id: "code-review-1".into(),
        command: "/code-review".into(),
        result: result.map(str::to_string).map_err(str::to_string),
        elapsed: Duration::from_secs(secs),
        tokens: 0,
        detached: false,
    }
}

/// D-124：切換對話時，已完成未取出與仍在執行的審查都標為 detached；之後開始的不受影響。
#[test]
fn detach_marks_ready_and_running_reviews_only() {
    let reviews = BackgroundReviews::default();
    reviews.lock().running = 3;
    reviews.finish(note(Ok("ready"), 1), 0);
    reviews.detach();
    reviews.finish(note(Ok("running"), 1), 0);
    reviews.finish(note(Ok("later"), 1), 1);
    let marks: Vec<bool> = reviews.take_ready().iter().map(|n| n.detached).collect();
    assert_eq!(marks, [true, true, false]);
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
    assert!(p.contains("<tokens>0</tokens>"), "{p}");
    assert!(note(Err("no base"), 0).to_prompt().contains("<status>failed</status>"));
}

#[test]
fn wait_ready_returns_immediately_when_idle() {
    assert!(!BackgroundReviews::default().wait_ready());
}

/// D-139：背景審查執行中時，底部狀態列可取得審查數量、命令與已耗時間；完成後消失。
#[tokio::test]
async fn running_review_is_visible_until_it_finishes() {
    let reviews = BackgroundReviews::default();
    assert_eq!(reviews.running_count(), 0);
    assert!(reviews.running_elapsed().is_none());
    assert!(reviews.running_command().is_none());

    struct NoModel;
    #[async_trait]
    impl Model for NoModel {
        async fn generate(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<Generation, anyhow::Error> {
            Ok(Generation::default())
        }
        async fn stream(
            &self,
            _: &str,
            _: Option<Vec<Value>>,
        ) -> Result<
            Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
            anyhow::Error,
        > {
            anyhow::bail!("not expected")
        }
    }

    let env = crate::code_review::git::ReviewEnv::new(".");
    reviews
        .start(&["/code-review"], Arc::new(NoModel), env)
        .expect("啟動背景審查");

    assert_eq!(reviews.running_count(), 1);
    assert_eq!(reviews.running_command().as_deref(), Some("code-review"));
    assert!(reviews.running_elapsed().is_some());

    let deadline = Instant::now() + Duration::from_secs(30);
    while !reviews.has_ready() {
        assert!(Instant::now() < deadline, "審查沒有結束");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(reviews.running_count(), 0);
    assert!(reviews.running_command().is_none());
    assert!(reviews.running_elapsed().is_none());
}
