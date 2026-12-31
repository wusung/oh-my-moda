use crate::history::{truncate_to_budget, HistoryEntry};
use super::*;
use crate::agent::tests::{isolated_home, set_home, HOME_LOCK};
use crate::history::HistoryRecorder;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::sync::Arc;

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User {
        text: text.to_string(),
    }
}

fn assistant(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant {
        thinking: Vec::new(),
        text: text.to_string(),
        usage: None,
        tool_calls: Vec::new(),
    }
}

/// 一個 turn = user + assistant，約 40 chars → 10 tokens + 8 overhead = 18 tokens。
fn turn_entries(n: usize) -> Vec<HistoryEntry> {
    (0..n)
        .flat_map(|i| [user(&format!("user {i}")), assistant(&format!("reply {i}"))])
        .collect()
}

#[test]
fn truncate_drops_oldest_whole_turns() {
    // 預算 50，每個 turn 約 18 tokens。10 個 turn = 180 > 50，應截斷舊的 turn。
    let entries = turn_entries(10);
    let outcome = truncate_to_budget(&entries, 50);
    assert!(outcome.truncated);
    assert!(outcome.dropped_messages > 0);
    assert!(outcome.dropped_tokens > 0);
    // 最新的 turn 應保留。
    assert!(outcome
        .kept
        .iter()
        .any(|e| matches!(e, HistoryEntry::User { text } if text == "user 9")));
    assert!(outcome
        .kept
        .iter()
        .any(|e| matches!(e, HistoryEntry::Assistant { text, .. } if text == "reply 9")));
}

#[test]
fn truncate_keeps_everything_when_under_budget() {
    let entries = turn_entries(2);
    let outcome = truncate_to_budget(&entries, 10_000);
    assert!(!outcome.truncated);
    assert_eq!(outcome.dropped_messages, 0);
    assert_eq!(outcome.dropped_tokens, 0);
    assert_eq!(outcome.kept.len(), 4);
}

#[test]
fn truncate_outcome_has_dropped_counts() {
    let entries = turn_entries(20);
    let outcome = truncate_to_budget(&entries, 100);
    assert!(outcome.truncated);
    assert!(outcome.dropped_messages > 0);
    assert!(outcome.dropped_tokens > 0);
    assert!(outcome.dropped_messages + outcome.kept.len() <= entries.len());
    assert!(outcome.kept.len() > 0, "至少保留最新 turn");
}

struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<serde_json::Value>>) -> Result<Generation, anyhow::Error> {
        unimplemented!()
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<
        Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        unimplemented!()
    }
}

#[test]
fn no_truncation_leaves_notice_flag_unset() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    let rec = HistoryRecorder::open(home.path().join("s.messages.jsonl"), vec![user("a"), assistant("b")]);
    let mut agent = Agent::new(Arc::new(NoModel), Arc::new(Settings::default()));
    agent.history_recorder = Some(rec);
    let mut loop_ = AgenticLoop::new(Arc::new(NoModel), HashMap::new(), Arc::new(Settings::default()));
    agent.inject_history(&mut loop_);
    assert!(!agent.history_budget_notice_shown.load(Ordering::SeqCst));
    assert_eq!(loop_.history.len(), 2);
}

#[test]
fn compacted_and_truncated_injects_summary_marker_then_newest_turn() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    let path = home.path().join("s.messages.jsonl");
    let rec = HistoryRecorder::open(path, Vec::new());
    rec.record(user("old"));
    rec.commit_compaction("SUM".into(), crate::history::boundary_line(1, 1, 1, None, "manual", 0), 0).unwrap();
    let big = |c: char| c.to_string().repeat(1000);
    for i in 0..3 {
        rec.record(user(&big(char::from(b'a' + i))));
        rec.record(assistant(&big('z')));
    }
    let newest = big('c');
    let mut agent = Agent::new(Arc::new(NoModel), Arc::new(Settings::default()));
    agent.history_recorder = Some(rec.clone());
    // SAFETY: HOME_LOCK is held; the budget is restored before the guard drops.
    unsafe { std::env::set_var("OMMD_HISTORY_BUDGET", "300") };
    let mut loop_ = AgenticLoop::new(Arc::new(NoModel), HashMap::new(), Arc::new(Settings::default()));
    agent.inject_history(&mut loop_);
    unsafe { std::env::remove_var("OMMD_HISTORY_BUDGET") };
    assert!(agent.history_budget_notice_shown.load(Ordering::SeqCst));
    assert_eq!(loop_.history[0].text, "SUM");
    assert!(loop_.history[1].text.starts_with(crate::history::TRUNCATION_MARKER_PREFIX));
    assert!(loop_.history[2].text.contains(&newest));
}
