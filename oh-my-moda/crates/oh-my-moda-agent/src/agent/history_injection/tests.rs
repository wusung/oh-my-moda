use super::*;
use crate::agent::tests::{isolated_home, set_home, HOME_LOCK};
use crate::history::{HistoryEntry, HistoryRecorder};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::sync::Arc;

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

fn user(t: &str) -> HistoryEntry {
    HistoryEntry::User { text: t.to_string() }
}

fn assistant(t: &str) -> HistoryEntry {
    HistoryEntry::Assistant { text: t.to_string(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() }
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
    rec.commit_compaction("SUM".into(), crate::history::boundary_line(1, 1, 1, None)).unwrap();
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
