use super::PreToolUseDecision::{Allow, Ask, Defer, Deny, Unset};
use super::*;
use serde_json::json;

fn verdict(decision: PreToolUseDecision, input: Option<u8>) -> HookVerdict {
    HookVerdict { decision, updated_input: input.map(|n| json!({ "n": n })), ..Default::default() }
}

fn merged(items: Vec<(PreToolUseDecision, Option<u8>)>) -> (PreToolUseDecision, Option<u64>) {
    let got = merge(items.into_iter().map(|(d, i)| verdict(d, i)).collect());
    (got.decision, got.updated_input.and_then(|v| v["n"].as_u64()))
}

#[test]
fn strictest_decision_wins_in_any_order() {
    let ordered = [Unset, Allow, Defer, Ask("a".into()), Deny("d".into())];
    for (i, low) in ordered.iter().enumerate() {
        for high in &ordered[i..] {
            for pair in [[low, high], [high, low]] {
                assert_eq!(merged(pair.map(|d| (d.clone(), None)).to_vec()).0, *high);
            }
        }
    }
    assert_eq!(merge(Vec::new()), Merged::default());
}

#[test]
fn first_reason_of_equal_decisions_is_kept() {
    assert_eq!(merged(vec![(Allow, None), (Ask("1".into()), None), (Ask("2".into()), None)]).0, Ask("1".into()));
    assert_eq!(merged(vec![(Deny("1".into()), None), (Deny("2".into()), None)]).0, Deny("1".into()));
}

#[test]
fn rewrite_prefers_the_winning_decision_then_the_last() {
    let ask = || Ask("a".into());
    assert_eq!(merged(vec![(Allow, Some(1)), (Allow, Some(2))]).1, Some(2));
    assert_eq!(merged(vec![(ask(), Some(1)), (Allow, Some(2))]).1, Some(1));
    assert_eq!(merged(vec![(ask(), None), (Allow, Some(2)), (Unset, Some(3))]).1, Some(3));
    assert_eq!(merged(vec![(Unset, Some(1))]), (Unset, Some(1)));
    assert_eq!(merged(vec![(Deny("d".into()), None), (Allow, Some(2))]).1, None);
}

/// 來源與理由取自同一個 hook。
#[test]
fn source_follows_the_winner() {
    let plugin = HookVerdict { source: HookSource::Plugin("p".into()), ..verdict(Ask("a".into()), None) };
    assert_eq!(merge(vec![verdict(Allow, None), plugin]).source, HookSource::Plugin("p".into()));
}

/// SA-346 批次 1c：單一 hook 的 `end` 與 `stop_reason` 都會生效。
#[test]
fn end_flag_of_single_hook() {
    let mut v = verdict(Deny("d".into()), None);
    v.end = true;
    v.stop_reason = Some("sr".into());
    let m = merge(vec![v]);
    assert!(m.end);
    assert_eq!(m.stop_reason, Some("sr".into()));
}

/// 勝出的 hook 不結束，較後的 hook 結束時，以較後的 hook 為準。
#[test]
fn end_flag_of_second_hook_when_first_wins() {
    let a = verdict(Deny("d".into()), None);
    let mut b = verdict(Allow, None);
    b.end = true;
    b.stop_reason = Some("sr".into());
    let m = merge(vec![a, b]);
    assert!(m.end);
    assert_eq!(m.stop_reason, Some("sr".into()));
}

/// 多個 hook 結束時，取第一個給出 `stopReason` 的理由（依設定順序）。
#[test]
fn end_reason_takes_first_ending_hook() {
    let a = verdict(Allow, None);
    let mut b = verdict(Allow, None);
    b.end = true;
    b.stop_reason = Some("first".into());
    let mut c = verdict(Allow, None);
    c.end = true;
    c.stop_reason = Some("second".into());
    let m = merge(vec![a, b, c]);
    assert!(m.end);
    assert_eq!(m.stop_reason, Some("first".into()));
}

/// 對照：沒有任何 hook 結束時，`end` 為假且無理由。
#[test]
fn end_flag_false_when_none_end() {
    let m = merge(vec![verdict(Deny("d".into()), None), verdict(Allow, None)]);
    assert!(!m.end);
    assert_eq!(m.stop_reason, None);
}

/// 每個 hook 的訊息都保留，包含勝出的那個，順序同設定。
#[test]
fn system_messages_keep_every_hook_in_order() {
    let with = |decision, text: &str| HookVerdict { system_message: Some(text.into()), ..verdict(decision, None) };
    assert_eq!(merge(vec![with(Unset, "A")]).system_messages, ["A"]);
    let mixed = vec![with(Deny("d".into()), "A"), verdict(Allow, None), with(Unset, "B"), with(Allow, "C")];
    assert_eq!(merge(mixed).system_messages, ["A", "B", "C"]);
}
