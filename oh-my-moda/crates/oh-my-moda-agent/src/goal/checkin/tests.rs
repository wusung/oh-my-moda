use super::*;

#[test]
fn checkin_minutes_default_and_override() {
    assert_eq!(checkin_minutes_from(None), 30);
    assert_eq!(checkin_minutes_from(Some("abc")), 30);
    assert_eq!(checkin_minutes_from(Some("10")), 10);
    assert_eq!(checkin_minutes_from(Some("0")), 0);
}

#[test]
fn zero_disables_retries_and_checkins() {
    // AC-091-08：CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0 → 無 check-in、無自動重試。
    assert!(!retries_enabled(0));
    assert!(retries_enabled(30));
    assert!(!checkin_due(0, 0, u64::MAX));
}

#[test]
fn interval_doubles_and_caps_at_four_times() {
    assert_eq!(interval_minutes(30, 0), 30);
    assert_eq!(interval_minutes(30, 1), 60);
    assert_eq!(interval_minutes(30, 2), 120);
    assert_eq!(interval_minutes(30, 3), 120);
    assert_eq!(interval_minutes(10, 9), 40);
}

#[test]
fn checkin_due_respects_interval_and_cap() {
    assert!(!checkin_due(30, 0, 29 * 60));
    assert!(checkin_due(30, 0, 30 * 60));
    assert!(!checkin_due(30, 1, 59 * 60));
    assert!(checkin_due(30, 1, 60 * 60));
    // AC-091-05：第 4 次主動 check-in 不再觸發。
    assert!(!checkin_due(30, 3, u64::MAX / 2));
}

#[test]
fn on_background_wait_sends_at_most_three_checkins() {
    let mut g = GoalState { condition: "c".into(), ..GoalState::default() };
    let tasks = vec!["subagent A (running)".to_string()];
    assert!(on_background_wait(&mut g, 1_000, &tasks).is_none());
    let mut now = 1_000;
    let mut sent = 0;
    for _ in 0..10 {
        now += 3 * 3600;
        if let Some(p) = on_background_wait(&mut g, now, &tasks) {
            assert!(p.contains("subagent A (running)"));
            sent += 1;
        }
    }
    assert_eq!(sent, 3);
    assert_eq!(g.checkins_sent, 3);
}
