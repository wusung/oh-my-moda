use super::*;
use crate::goal::{resolve_goal, set_goal};
use crate::history::{read_history, HistoryEntry, HistoryRecorder};

fn active(condition: &str) -> Option<GoalState> {
    let mut g = None;
    set_goal(&mut g, condition.to_string());
    g
}

#[test]
fn resume_restores_active_goal_with_timer_reset() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(HistoryEntry::User { text: "hi".into() });
    let mut goal = active("tests pass");
    {
        let g = goal.as_mut().unwrap();
        g.started_at = 1_000;
        g.rounds = 4;
        g.tokens = 1234;
        g.last_reason = Some("還沒跑測試".into());
        g.idle_rounds = 2;
        g.retries = 1;
    }
    record(Some(&rec), GoalEvent::NotYetMet, "tests pass", None, &goal);

    let restored = restore(&path).expect("active goal restored");
    assert!(restored.is_active());
    assert_eq!(restored.condition, "tests pass");
    assert_eq!((restored.rounds, restored.tokens), (4, 1234));
    assert_eq!(restored.last_reason.as_deref(), Some("還沒跑測試"));
    assert!(crate::goal::elapsed_seconds(restored.started_at) < 5, "timer reset");
    assert_eq!((restored.idle_rounds, restored.retries), (0, 0));
    // goal 行不進對話歷史。
    assert_eq!(read_history(&path).unwrap(), vec![HistoryEntry::User { text: "hi".into() }]);
}

#[test]
fn achieved_and_cleared_events_are_in_transcript() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    let mut goal = active("A");
    record(Some(&rec), GoalEvent::Set, "A", None, &goal);
    resolve_goal(&mut goal, GoalStatus::Met, Some("done".into()));
    record(Some(&rec), event_after_evaluation(&goal).unwrap(), "A", Some("done".into()), &goal);

    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(r#""type":"goal""#) && text.contains(r#""event":"achieved""#), "{text}");
    let restored = restore(&path).expect("resolved record kept");
    assert_eq!(restored.status, GoalStatus::Met);
    assert!(restored.outcome.is_some());

    record(Some(&rec), GoalEvent::Cleared, "A", None, &None);
    assert!(restore(&path).is_none(), "cleared goal is not restored");
}

#[test]
fn evaluation_event_mapping_and_missing_file() {
    assert_eq!(event_after_evaluation(&active("x")), Some(GoalEvent::NotYetMet));
    let mut g = active("x");
    resolve_goal(&mut g, GoalStatus::Impossible, None);
    assert_eq!(event_after_evaluation(&g), Some(GoalEvent::Failed));
    assert_eq!(event_after_evaluation(&None), None);
    assert!(restore(Path::new("/nonexistent/ommd-goal.jsonl")).is_none());
    assert!(restore_from_lines(vec![r#"{"type":"user","text":"x"}"#.to_string()]).is_none());
}
