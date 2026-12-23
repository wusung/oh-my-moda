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
