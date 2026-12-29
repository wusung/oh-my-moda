use super::*;
use oh_my_moda_model::traits::{Generation, Usage};

fn reply(text: &str) -> Generation {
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
fn leading_analysis_is_removed_only_at_start() {
    assert_eq!(strip_analysis("<analysis>think</analysis>plain"), "plain");
    // 中間出現的 analysis 字樣不動（摘要本文可能引用它）。
    assert_eq!(strip_analysis("<summary>mention <analysis>x</analysis></summary>"), "<summary>mention <analysis>x</analysis></summary>");
}

#[test]
fn summary_mention_inside_analysis_does_not_win() {
    // 分析段提到 <summary>，正式摘要在後面：只取正式摘要。
    let body = strip_analysis("<analysis>I will write <summary>draft</analysis><summary>FINAL</summary>");
    assert_eq!(extract_summary(&body).as_deref(), Some("FINAL"));
}

#[test]
fn unclosed_analysis_still_yields_later_summary() {
    let text = "<analysis>no close <summary>S</summary>";
    assert_eq!(extract_summary(&strip_analysis(text)).as_deref(), Some("S"));
}

#[test]
fn truncated_summary_uses_text_after_open_tag() {
    let body = strip_analysis("<analysis>a</analysis><summary>cut off here");
    assert_eq!(extract_summary(&body), None);
    assert_eq!(unclosed_summary_tail(&body).as_deref(), Some("cut off here"));
}

#[test]
fn drop_oldest_turn_cuts_at_second_user() {
    let e = vec![user("u1"), assistant("a1"), user("u2"), assistant("a2")];
    assert_eq!(drop_oldest_turn(&e), Some(0..2));
    assert_eq!(drop_oldest_turn(&e[2..]), None);
    assert_eq!(drop_oldest_turn(&[]), None);
}

#[test]
fn drop_keeps_leading_summary_on_second_compaction() {
    let e = vec![
        HistoryEntry::Injected { text: "SUMMARY".into() },
        user("u1"), assistant("a1"), user("u2"), assistant("a2"),
    ];
    assert_eq!(drop_oldest_turn(&e), Some(1..3));
    assert_eq!(drop_oldest_turn(&[HistoryEntry::Injected { text: "S".into() }, user("u1")]), None);
}

#[tokio::test]
async fn usage_sums_across_format_retry() {
    let u = |n| Usage { input_tokens: n, cache_creation_input_tokens: 0, cache_read_input_tokens: 0, output_tokens: 1, api_duration_ms: 0, stop_reason: None };
    let mut first = reply("no tags here");
    first.usage = Some(u(10));
    let mut second = reply("<summary>S</summary>");
    second.usage = Some(u(20));
    let mut req = Scripted { replies: vec![Ok(first), Ok(second)], seen: Vec::new() };
    let out = summarize(vec![user("u1")], None, &SummaryBudget::unbounded(), &mut req).await.unwrap();
    assert_eq!(out.usage.map(|x| x.input_tokens), Some(30));
}

#[test]
fn continuation_lists_sorted_unique_tools_and_optional_path() {
    let tools = vec!["Edit".to_string(), "Bash".to_string(), "Edit".to_string()];
    let text = continuation_text("S", &tools, Some("/abs/x.jsonl"), None);
    assert!(text.contains("Tools used: Bash, Edit\n"));
    assert!(text.ends_with("Full transcript: /abs/x.jsonl"));
    assert!(!continuation_text("S", &[], None, None).contains("Tools used"));
    // D-316：不保存會話（無會話檔）時，摘要不得列出檔案路徑。
    assert!(!continuation_text("S", &[], None, None).contains("Full transcript"));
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

/// 每則約 104 估算 token（400 字元 ÷ 4 + 4），讓丟棄的結果可以精確斷言。
fn sized(t: &str) -> String {
    t.chars().cycle().take(400).collect()
}

/// 四個回合，每回合兩則各 104 估算 token，共 832；第一次超限後大小需 ≤ 416（兩個回合）。
fn four_big_turns() -> Vec<HistoryEntry> {
    let mut out = Vec::new();
    for i in 1..=4 {
        out.push(HistoryEntry::User { text: sized(&format!("u{i}")) });
        out.push(HistoryEntry::Assistant { text: sized(&format!("a{i}")), usage: None, tool_calls: Vec::new(), thinking: Vec::new() });
    }
    out
}

#[tokio::test]
async fn overflow_halves_the_request_each_resend() {
    // 第一次 8 則（832）→ 超限 → 丟到 ≤416 → 4 則 → 超限 → 丟到 ≤208 → 2 則 → 第 3 次超限即 CannotReduce。
    let mut req = Scripted { replies: vec![Err(overflow()), Err(overflow()), Err(overflow())], seen: Vec::new() };
    let err = summarize(four_big_turns(), None, &SummaryBudget::unbounded(), &mut req).await.unwrap_err();
    assert_eq!(err, CompactError::CannotReduce);
    assert_eq!(req.seen, vec![8, 4, 2]);
}

#[tokio::test]
async fn overflow_then_success_uses_the_shrunken_history() {
    // 對照組：第二次成功 → 摘要採用，第二次請求只含最後兩個回合。
    let mut req = Scripted { replies: vec![Err(overflow()), Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    let out = summarize(four_big_turns(), None, &SummaryBudget::unbounded(), &mut req).await.unwrap();
    assert_eq!(out.text, "S");
    assert_eq!(req.seen, vec![8, 4]);
}

#[tokio::test]
async fn pre_trim_runs_only_when_size_exceeds_window() {
    // 大小 832 > 窗口 500 → 先丟到 ≤ 416（兩個回合）。
    let budget = SummaryBudget { window: 500, limit: 416, base_tokens: 0, scale: 1.0 };
    let mut req = Scripted { replies: vec![Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    summarize(four_big_turns(), None, &budget, &mut req).await.unwrap();
    assert_eq!(req.seen, vec![4]);
    // 對照組：窗口 1000 ≥ 832 → 不先丟，整段送出。
    let budget = SummaryBudget { window: 1000, limit: 416, base_tokens: 0, scale: 1.0 };
    let mut req = Scripted { replies: vec![Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    summarize(four_big_turns(), None, &budget, &mut req).await.unwrap();
    assert_eq!(req.seen, vec![8]);
}

#[tokio::test]
async fn overflow_sends_partial_drop_when_last_turn_still_large() {
    // 三回合：208、208、2008。超限後目標 1,212 → 丟掉前兩回合，剩最後一回合（2008 > 1,212）仍照樣送出。
    let long =|c: char| HistoryEntry::User { text: c.to_string().repeat(4_000) };
    let long_a = |c: char| HistoryEntry::Assistant { text: c.to_string().repeat(4_000), usage: None, tool_calls: Vec::new(), thinking: Vec::new() };
    let entries = vec![
        user(&sized("a")), assistant(&sized("b")),
        user(&sized("c")), assistant(&sized("d")),
        long('e'), long_a('f'),
    ];
    let mut req = Scripted { replies: vec![Err(overflow()), Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    let out = summarize(entries, None, &SummaryBudget::unbounded(), &mut req).await.unwrap();
    assert_eq!(out.text, "S");
    assert_eq!(req.seen, vec![6, 2]);
}

#[tokio::test]
async fn overflow_with_only_one_turn_cannot_reduce_after_one_request() {
    // 對照組：只有一個回合 → 沒有任何可丟的項目 → CannotReduce，只送一次。
    let long = |c: char| HistoryEntry::User { text: c.to_string().repeat(4_000) };
    let long_a = |c: char| HistoryEntry::Assistant { text: c.to_string().repeat(4_000), usage: None, tool_calls: Vec::new(), thinking: Vec::new() };
    let mut req = Scripted { replies: vec![Err(overflow())], seen: Vec::new() };
    let err = summarize(vec![long('e'), long_a('f')], None, &SummaryBudget::unbounded(), &mut req).await.unwrap_err();
    assert_eq!(err, CompactError::CannotReduce);
    assert_eq!(req.seen, vec![2]);
}

#[tokio::test]
async fn overflow_halves_only_the_history_not_the_base() {
    // 基底 20,000 大於歷史的一半；10 回合歷史 2,080。第二次目標 = 基底 + 歷史 1,040 → 保留 5 回合（10 則）。
    let entries: Vec<HistoryEntry> = (0..10)
        .flat_map(|_| [user(&sized("u")), assistant(&sized("a"))])
        .collect();
    let budget = SummaryBudget { window: 30_000, limit: 20_000, base_tokens: 20_000, scale: 1.0 };
    let mut req = Scripted { replies: vec![Err(overflow()), Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    summarize(entries, None, &budget, &mut req).await.unwrap();
    assert_eq!(req.seen, vec![20, 10]);
}

#[tokio::test]
async fn scale_is_floored_at_one_so_pre_trim_still_works() {
    // 估算約 500K，但回報用量只有 32K（2a 只送 32K 歷史）→ 比例不得低於 1；窗口 200K → 先丟到不大於 167K。
    let usage = Usage { input_tokens: 32_000, cache_creation_input_tokens: 0, cache_read_input_tokens: 0, output_tokens: 0, api_duration_ms: 0, stop_reason: None };
    let entries = vec![
        HistoryEntry::User { text: "a".repeat(2_000_000) },
        HistoryEntry::Assistant { text: "ok".into(), usage: Some(usage), tool_calls: Vec::new(), thinking: Vec::new() },
        user("u2"),
        assistant("ok"),
    ];
    let m = auto::measure(&entries, 0, 0);
    assert_eq!(m.scale(), 1.0);
    let budget = SummaryBudget::new(200_000, 0, m.scale());
    assert_eq!(budget.limit, 167_000);
    let mut req = Scripted { replies: vec![Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    summarize(entries.clone(), None, &budget, &mut req).await.unwrap();
    assert_eq!(req.seen, vec![2]);
    // 對照組：窗口 1,000,000 ≥ 約 500K → 不先丟，整段送出。
    let budget = SummaryBudget::new(1_000_000, 0, m.scale());
    let mut req = Scripted { replies: vec![Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    summarize(entries, None, &budget, &mut req).await.unwrap();
    assert_eq!(req.seen, vec![4]);
}

#[tokio::test]
async fn chinese_history_is_measured_by_reported_usage() {
    // 中文估算偏低：第一回合的回報用量 9,000 → scale 約 28，以用量判斷超過窗口 5,000 而先丟最舊回合。
    let zh = "測".repeat(1_200);
    let entries = vec![
        user(&zh),
        HistoryEntry::Assistant { text: "好".into(), usage: Some(Usage { input_tokens: 9_000, cache_creation_input_tokens: 0, cache_read_input_tokens: 0, output_tokens: 0, api_duration_ms: 0, stop_reason: None }), tool_calls: Vec::new(), thinking: Vec::new() },
        user("u2"),
        assistant("ok"),
    ];
    let m = auto::measure(&entries, 0, 0);
    let budget = SummaryBudget { window: 5_000, limit: 4_000, base_tokens: 0, scale: m.scale() };
    let mut req = Scripted { replies: vec![Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    summarize(entries.clone(), None, &budget, &mut req).await.unwrap();
    assert_eq!(req.seen, vec![2]);
    // 對照組：窗口 20,000 ≥ 用量 9,010 → 不丟。
    let budget = SummaryBudget { window: 20_000, limit: 16_000, base_tokens: 0, scale: m.scale() };
    let mut req = Scripted { replies: vec![Ok(reply("<summary>S</summary>"))], seen: Vec::new() };
    summarize(entries, None, &budget, &mut req).await.unwrap();
    assert_eq!(req.seen, vec![4]);
}

#[tokio::test]
async fn single_turn_overflow_cannot_reduce_without_retry() {
    let mut req = Scripted { replies: vec![Err(overflow())], seen: Vec::new() };
    assert_eq!(summarize(vec![user("u1")], None, &SummaryBudget::unbounded(), &mut req).await.unwrap_err(), CompactError::CannotReduce);
    assert_eq!(req.seen.len(), 1);
}

#[tokio::test]
async fn unclosed_summary_retries_then_keeps_tail_without_tags() {
    let mut req = Scripted { replies: vec![Ok(reply("<summary>cut")), Ok(reply("<summary>cut again"))], seen: Vec::new() };
    let out = summarize(vec![user("u1")], None, &SummaryBudget::unbounded(), &mut req).await.unwrap();
    assert_eq!(out.text, "cut again");
    assert_eq!(req.seen.len(), 2);
}

#[tokio::test]
async fn missing_summary_retries_once_then_uses_full_text() {
    let mut req = Scripted { replies: vec![Ok(reply("<analysis>x</analysis>plain")), Ok(reply("still plain"))], seen: Vec::new() };
    let out = summarize(vec![user("u1")], None, &SummaryBudget::unbounded(), &mut req).await.unwrap();
    assert_eq!(out.text, "still plain");
    assert_eq!(req.seen.len(), 2);
}

#[tokio::test]
async fn empty_or_tool_only_reply_fails_without_retry() {
    let mut req = Scripted { replies: vec![Ok(reply("   "))], seen: Vec::new() };
    assert!(matches!(summarize(vec![user("u1")], None, &SummaryBudget::unbounded(), &mut req).await, Err(CompactError::Failed(_))));
    assert_eq!(req.seen.len(), 1);
    let mut tool_only = reply("");
    tool_only.tool_calls.push(oh_my_moda_model::traits::ToolCall { id: "1".into(), name: "Bash".into(), args: serde_json::json!({}) });
    let mut req = Scripted { replies: vec![Ok(tool_only)], seen: Vec::new() };
    let err = summarize(vec![user("u1")], None, &SummaryBudget::unbounded(), &mut req).await.unwrap_err();
    assert_eq!(err.to_string(), "Error during compaction: model returned tool calls instead of a summary");
}

#[tokio::test]
async fn no_messages_sends_no_request() {
    let mut req = Scripted { replies: Vec::new(), seen: Vec::new() };
    assert_eq!(summarize(Vec::new(), None, &SummaryBudget::unbounded(), &mut req).await.unwrap_err().to_string(), "Error: No messages to compact");
    assert!(req.seen.is_empty());
}

#[tokio::test]
async fn whitespace_only_summary_tail_fails_instead_of_succeeding() {
    let mut req = Scripted { replies: vec![Ok(reply("<summary>   ")), Ok(reply("<summary>\n  "))], seen: Vec::new() };
    let err = summarize(vec![user("u1")], None, &SummaryBudget::unbounded(), &mut req).await.unwrap_err();
    assert_eq!(err.to_string(), "Error during compaction: model returned an empty summary");
}
