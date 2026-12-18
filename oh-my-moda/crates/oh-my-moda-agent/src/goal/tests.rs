use super::*;

#[test]
fn parse_verdict_met() {
    let (v, r) = parse_verdict("Met：auth 測試全部通過。");
    assert_eq!(v, GoalVerdict::Met);
    assert_eq!(r, "auth 測試全部通過。");
}

#[test]
fn parse_verdict_impossible() {
    let (v, r) = parse_verdict("Impossible：檔案不存在也無法讀取內容。");
    assert_eq!(v, GoalVerdict::Impossible);
    assert_eq!(r, "檔案不存在也無法讀取內容。");
}

#[test]
fn parse_verdict_not_yet_met() {
    let (v, r) = parse_verdict("Not yet met：測試尚未執行。");
    assert_eq!(v, GoalVerdict::NotYetMet);
    assert_eq!(r, "測試尚未執行。");
}

#[test]
fn parse_verdict_case_insensitive() {
    let (v, _) = parse_verdict("met");
    assert_eq!(v, GoalVerdict::Met);
    let (v, _) = parse_verdict("IMPOSSIBLE");
    assert_eq!(v, GoalVerdict::Impossible);
    let (v, _) = parse_verdict("not yet met");
    assert_eq!(v, GoalVerdict::NotYetMet);
}

#[test]
fn parse_verdict_unknown_is_not_yet_met() {
    // NFR-091-04: an unparseable evaluator reply must not be misjudged as
    // Impossible; keep evaluating instead.
    let (v, r) = parse_verdict("garbage from evaluator");
    assert_eq!(v, GoalVerdict::NotYetMet);
    assert_eq!(r, "garbage from evaluator");
}

#[test]
fn build_evaluation_prompt_contains_condition() {
    let prompt = build_evaluation_prompt("all tests pass", "some conversation");
    assert!(prompt.contains("all tests pass"));
    assert!(prompt.contains("some conversation"));
    assert!(prompt.contains("Met"));
    assert!(prompt.contains("Impossible"));
    assert!(prompt.contains("Not yet met"));
}

#[test]
fn goal_state_default_is_active() {
    let g = GoalState::default();
    assert_eq!(g.status, GoalStatus::Active);
    assert_eq!(g.rounds, 0);
    assert_eq!(g.tokens, 0);
    assert_eq!(g.checkin_minutes, GOAL_DEFAULT_CHECKIN_MINUTES);
    assert_eq!(g.checkins_sent, 0);
    assert!(g.outcome.is_none());
}

#[test]
fn elapsed_seconds_is_non_negative() {
    let started = now_unix();
    let e = elapsed_seconds(started);
    assert!(e < 1000); // just started, should be a small number
}

#[test]
fn goal_max_condition_chars() {
    assert_eq!(GOAL_MAX_CONDITION_CHARS, 4000);
}
