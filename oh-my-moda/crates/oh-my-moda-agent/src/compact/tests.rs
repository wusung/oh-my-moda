use super::*;
use oh_my_moda_model::traits::Generation;

fn gen(text: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: text.to_string(), tool_calls: Vec::new() }
}

fn user(t: &str) -> HistoryEntry {
    HistoryEntry::User { text: t.to_string() }
}

fn assistant(t: &str) -> HistoryEntry {
    HistoryEntry::Assistant { text: t.to_string(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() }
}

#[test]
fn extract_takes_first_open_to_last_close() {
    assert_eq!(extract_summary("<summary>A</summary> x <summary>B</summary>").as_deref(), Some("A</summary> x <summary>B"));
    assert_eq!(extract_summary("<summary>中文摘要</summary>").as_deref(), Some("中文摘要"));
    assert_eq!(extract_summary("no tags"), None);
    assert_eq!(extract_summary("</summary> then <summary>"), None);
}

#[test]
fn analysis_is_removed() {
    assert_eq!(strip_analysis("<analysis>think</analysis>plain"), "plain");
    assert_eq!(strip_analysis("a<analysis>open"), "a");
}

#[test]
fn drop_oldest_turn_cuts_at_second_user() {
    let e = vec![user("u1"), assistant("a1"), user("u2"), assistant("a2")];
    assert_eq!(drop_oldest_turn(&e), Some(2));
    assert_eq!(drop_oldest_turn(&e[2..]), None);
    assert_eq!(drop_oldest_turn(&[]), None);
}

#[test]
fn continuation_lists_sorted_unique_tools_and_optional_path() {
    let tools = vec!["Edit".to_string(), "Bash".to_string(), "Edit".to_string()];
    let text = continuation_text("S", &tools, Some("/abs/x.jsonl"));
    assert!(text.contains("Tools used: Bash, Edit\n"));
    assert!(text.ends_with("Full transcript: /abs/x.jsonl"));
    assert!(!continuation_text("S", &[], None).contains("Tools used"));
}

#[test]
fn summary_request_appends_instructions_verbatim() {
    assert!(summary_request(Some("  保留中文 ")).ends_with("Additional Instructions:\n保留中文"));
    assert!(!summary_request(Some("  ")).contains("Additional Instructions"));
}

struct Scripted {
    replies: Vec<Result<Generation, anyhow::Error>>,
    seen: Vec<usize>,
}

impl SummaryRequest for Scripted {
    fn request(&mut self, entries: &[HistoryEntry], _prompt: &str) -> impl Future<Output = Result<Generation, anyhow::Error>> {
        self.seen.push(entries.len());
        let next = self.replies.remove(0);
        async move { next }
    }
}

fn overflow() -> anyhow::Error {
    anyhow::anyhow!("prompt is too long")
}

#[tokio::test]
async fn overflow_drops_oldest_turns_and_shrinks_each_time() {
    let entries = vec![user("u1"), assistant("a1"), user("u2"), assistant("a2"), user("u3"), assistant("a3")];
    let mut req = Scripted { replies: vec![Err(overflow()), Err(overflow()), Ok(gen("<summary>S</summary>"))], seen: Vec::new() };
    let out = summarize(entries, None, &mut req).await.unwrap();
    assert_eq!(out.text, "S");
    assert_eq!(req.seen, vec![6, 4, 2]);
}

#[tokio::test]
async fn overflow_after_three_requests_reports_cannot_reduce() {
    let entries = vec![user("u1"), assistant("a1"), user("u2"), assistant("a2"), user("u3"), assistant("a3")];
    let mut req = Scripted { replies: vec![Err(overflow()), Err(overflow()), Err(overflow())], seen: Vec::new() };
    let err = summarize(entries, None, &mut req).await.unwrap_err();
    assert_eq!(err, CompactError::CannotReduce);
    assert_eq!(req.seen.len(), 3);
}

#[tokio::test]
async fn single_turn_overflow_cannot_reduce_without_retry() {
    let mut req = Scripted { replies: vec![Err(overflow())], seen: Vec::new() };
    assert_eq!(summarize(vec![user("u1")], None, &mut req).await.unwrap_err(), CompactError::CannotReduce);
    assert_eq!(req.seen.len(), 1);
}

#[tokio::test]
async fn missing_summary_retries_once_then_uses_full_text() {
    let mut req = Scripted { replies: vec![Ok(gen("<analysis>x</analysis>plain")), Ok(gen("still plain"))], seen: Vec::new() };
    let out = summarize(vec![user("u1")], None, &mut req).await.unwrap();
    assert_eq!(out.text, "still plain");
    assert_eq!(req.seen.len(), 2);
}

#[tokio::test]
async fn empty_or_tool_only_reply_fails_without_retry() {
    let mut req = Scripted { replies: vec![Ok(gen("   "))], seen: Vec::new() };
    assert!(matches!(summarize(vec![user("u1")], None, &mut req).await, Err(CompactError::Failed(_))));
    assert_eq!(req.seen.len(), 1);
    let mut tool_only = gen("");
    tool_only.tool_calls.push(oh_my_moda_model::traits::ToolCall { id: "1".into(), name: "Bash".into(), args: serde_json::json!({}) });
    let mut req = Scripted { replies: vec![Ok(tool_only)], seen: Vec::new() };
    let err = summarize(vec![user("u1")], None, &mut req).await.unwrap_err();
    assert_eq!(err.to_string(), "Error during compaction: model returned tool calls instead of a summary");
}

#[tokio::test]
async fn no_messages_sends_no_request() {
    let mut req = Scripted { replies: Vec::new(), seen: Vec::new() };
    assert_eq!(summarize(Vec::new(), None, &mut req).await.unwrap_err().to_string(), "Error: No messages to compact");
    assert!(req.seen.is_empty());
}
