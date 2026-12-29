use super::*;

fn active(minutes: u64) -> Option<GoalState> {
    Some(GoalState { condition: "c".into(), checkin_minutes: minutes, ..GoalState::default() })
}

#[test]
fn classify_known_errors() {
    assert_eq!(classify_error("HTTP 401 Unauthorized"), GoalErrorKind::Unrecoverable);
    assert_eq!(classify_error("No space left on device"), GoalErrorKind::Unrecoverable);
    assert_eq!(classify_error("credit balance is too low"), GoalErrorKind::Unrecoverable);
    assert_eq!(classify_error("prompt is too long"), GoalErrorKind::Unrecoverable);
    assert_eq!(classify_error("model_not_found"), GoalErrorKind::Unrecoverable);
    assert_eq!(classify_error("HTTP 429 rate limit"), GoalErrorKind::Pause);
    assert_eq!(classify_error("Stop hook terminated the turn"), GoalErrorKind::Pause);
    assert_eq!(classify_error("connection reset by peer"), GoalErrorKind::Transient);
}

#[test]
fn classify_overflow_is_unrecoverable() {
    // LiteLLM 樣式（批次 3，AC-310-06）：關鍵字在第 200 字之後仍偵測到。
    assert_eq!(
        classify_error("litellm.ContextWindowExceededError: maximum context 200000"),
        GoalErrorKind::Unrecoverable
    );
    let pad = "x".repeat(250);
    assert_eq!(
        classify_error(&format!("{pad} litellm.ContextWindowExceededError: maximum context 200000")),
        GoalErrorKind::Unrecoverable
    );
    // 兩則新訊息（D-3）。
    assert_eq!(
        classify_error("context limit reached"),
        GoalErrorKind::Unrecoverable
    );
    assert_eq!(
        classify_error("could not be reduced below the context limit"),
        GoalErrorKind::Unrecoverable
    );
    // 連續壓縮後仍滿：重試只會再壓縮一次。
    assert_eq!(classify_error(crate::compact::auto::THRASH_MESSAGE), GoalErrorKind::Unrecoverable);
    // 對照：HTTP 503 仍為 Transient（不進入 overflow 路徑）。
    assert_eq!(classify_error("HTTP 503 Service Unavailable"), GoalErrorKind::Transient);
    assert_eq!(classify_error("upstream timed out"), GoalErrorKind::Transient);
}

#[test]
fn unrecoverable_clears_goal() {
    // AC-091-09：auth 失敗 → goal 自動清除且訊息含固定字串。
    let mut g = active(30);
    match handle_round_error(&mut g, "authentication failed") {
        Some(GoalErrorAction::Cleared(m)) => assert!(m.contains("Goal cleared after an unrecoverable error")),
        other => panic!("unexpected {other:?}"),
    }
    assert!(g.is_none());
}

#[test]
fn transient_retries_up_to_three_then_pauses() {
    let mut g = active(30);
    for _ in 0..GOAL_MAX_RETRIES {
        assert!(matches!(handle_round_error(&mut g, "timeout"), Some(GoalErrorAction::Retry(_))));
    }
    assert!(matches!(handle_round_error(&mut g, "timeout"), Some(GoalErrorAction::Paused(_))));
    assert!(g.is_some());
}

#[test]
fn zero_checkin_minutes_disables_retry() {
    // AC-091-08：0 → 無自動重試，直接暫停；rate limit 也直接暫停。
    let mut g = active(0);
    assert!(matches!(handle_round_error(&mut g, "timeout"), Some(GoalErrorAction::Paused(_))));
    assert!(matches!(handle_round_error(&mut g, "429"), Some(GoalErrorAction::Paused(_))));
    assert!(g.is_some());
}

#[test]
fn no_active_goal_is_noop() {
    let mut g: Option<GoalState> = None;
    assert!(handle_round_error(&mut g, "401").is_none());
}
