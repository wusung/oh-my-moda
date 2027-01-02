use super::super::HookSource;
use super::{HookVerdict, PreSkillShellDecision, PreSkillShellOutcome, merge, parse, rank};

fn verdict(decision: PreSkillShellDecision) -> HookVerdict {
    HookVerdict {
        decision,
        source: HookSource::Settings,
        failure: None,
        denied_by_failure: false,
    }
}

/// `{"continue": false}` 停止回合，無 stopReason 時用預設文字（CC：`-p` 回 1）。
#[test]
fn parse_continue_false_uses_default_stop_reason() {
    assert_eq!(
        parse(r#"{"continue": false}"#).unwrap(),
        PreSkillShellDecision::Stop("Execution stopped by PreSkillShellCommand hook".to_string())
    );
}

#[test]
fn parse_continue_false_uses_stop_reason() {
    assert_eq!(
        parse(r#"{"continue": false, "stopReason": "STOPR"}"#).unwrap(),
        PreSkillShellDecision::Stop("STOPR".to_string())
    );
}

/// `decision: block`，無 reason 時用預設文字。
#[test]
fn parse_decision_block_uses_default_reason() {
    assert_eq!(
        parse(r#"{"decision": "block"}"#).unwrap(),
        PreSkillShellDecision::Deny("Blocked by hook".to_string())
    );
}

#[test]
fn parse_decision_block_uses_reason() {
    assert_eq!(
        parse(r#"{"decision": "block", "reason": "WHYBLOCK"}"#).unwrap(),
        PreSkillShellDecision::Deny("WHYBLOCK".to_string())
    );
}

#[test]
fn parse_decision_approve_is_allow() {
    assert_eq!(
        parse(r#"{"decision": "approve"}"#).unwrap(),
        PreSkillShellDecision::Allow
    );
}

/// `permissionDecision: deny`，無 reason 時用預設文字（FR-113-03）。
#[test]
fn parse_permission_decision_deny_uses_default_reason() {
    assert_eq!(
        parse(r#"{"hookSpecificOutput": {"permissionDecision": "deny"}}"#).unwrap(),
        PreSkillShellDecision::Deny("denied by PreSkillShellCommand hook".to_string())
    );
}

#[test]
fn parse_permission_decision_deny_uses_reason() {
    assert_eq!(
        parse(r#"{"hookSpecificOutput": {"permissionDecision": "deny", "permissionDecisionReason": "WHYDENY"}}"#).unwrap(),
        PreSkillShellDecision::Deny("WHYDENY".to_string())
    );
}

#[test]
fn parse_permission_decision_ask() {
    assert_eq!(
        parse(r#"{"hookSpecificOutput": {"permissionDecision": "ask"}}"#).unwrap(),
        PreSkillShellDecision::Deny(
            "the hook asked for approval, which a skill can't wait for".to_string()
        )
    );
}

#[test]
fn parse_permission_decision_defer() {
    assert_eq!(
        parse(r#"{"hookSpecificOutput": {"permissionDecision": "defer"}}"#).unwrap(),
        PreSkillShellDecision::Deny(
            "the hook changed the command, which isn't supported here".to_string()
        )
    );
}

/// `updatedInput` 不支援，一律擋下（CC 實測）。
#[test]
fn parse_updated_input_is_deny() {
    assert_eq!(
        parse(r#"{"hookSpecificOutput": {"updatedInput": "echo x"}}"#).unwrap(),
        PreSkillShellDecision::Deny(
            "the hook changed the command, which isn't supported here".to_string()
        )
    );
}

/// `hookEventName` 與本事件不符，擋下（FR-113-03）。
#[test]
fn parse_wrong_hook_event_name_is_deny() {
    assert_eq!(
        parse(r#"{"hookSpecificOutput": {"hookEventName": "PreToolUse"}}"#).unwrap(),
        PreSkillShellDecision::Deny(String::new())
    );
}

/// 空物件與純文字皆視為沒有決策（失敗時預設放行）。
#[test]
fn parse_empty_and_plain_text_are_none() {
    assert_eq!(parse("{}").unwrap(), PreSkillShellDecision::None);
    assert_eq!(parse("hello").unwrap(), PreSkillShellDecision::None);
}

/// 壞 JSON 不視為決策（預設放行）。
#[test]
fn parse_bad_json_is_none() {
    assert_eq!(parse("{bad json").unwrap(), PreSkillShellDecision::None);
}

/// `decision` 與 `hookSpecificOutput` 並存時，取嚴格度較高的決策（Deny > Allow）。
#[test]
fn parse_combined_takes_stricter_decision() {
    assert!(matches!(
        parse(r#"{"decision": "approve", "hookSpecificOutput": {"permissionDecision": "deny"}}"#)
            .unwrap(),
        PreSkillShellDecision::Deny(_)
    ));
}

/// 合併：Stop > Deny > Allow > None。
#[test]
fn merge_ranking() {
    assert!(matches!(
        merge(vec![
            verdict(PreSkillShellDecision::Allow),
            verdict(PreSkillShellDecision::Deny("d".into())),
        ])
        .decision,
        PreSkillShellDecision::Deny(_)
    ));
    assert!(matches!(
        merge(vec![
            verdict(PreSkillShellDecision::Deny("d".into())),
            verdict(PreSkillShellDecision::Allow),
        ])
        .decision,
        PreSkillShellDecision::Deny(_)
    ));
    assert!(matches!(
        merge(vec![
            verdict(PreSkillShellDecision::Deny("d".into())),
            verdict(PreSkillShellDecision::Stop("s".into())),
        ])
        .decision,
        PreSkillShellDecision::Stop(_)
    ));
    assert!(matches!(
        merge(vec![
            verdict(PreSkillShellDecision::Stop("s".into())),
            verdict(PreSkillShellDecision::Deny("d".into())),
        ])
        .decision,
        PreSkillShellDecision::Stop(_)
    ));
    assert_eq!(
        merge(vec![verdict(PreSkillShellDecision::None)]),
        PreSkillShellOutcome::default()
    );
}

/// 無符合 hook 時回傳預設結果。
#[test]
fn merge_empty_is_default() {
    assert_eq!(merge(Vec::new()), PreSkillShellOutcome::default());
}

/// 權重順序。
#[test]
fn rank_orders() {
    assert!(
        rank(&PreSkillShellDecision::Stop("".into()))
            > rank(&PreSkillShellDecision::Deny("".into()))
    );
    assert!(rank(&PreSkillShellDecision::Deny("".into())) > rank(&PreSkillShellDecision::Allow));
    assert!(rank(&PreSkillShellDecision::Allow) > rank(&PreSkillShellDecision::None));
}

/// `condition` 存在時，明示放行退回無決策（D-405：尚未支援 `if` 比對）。
#[test]
fn withhold_approval_turns_allow_into_none() {
    let mut d = PreSkillShellDecision::Allow;
    d.withhold_approval();
    assert_eq!(d, PreSkillShellDecision::None);
}

#[test]
fn withhold_approval_keeps_deny() {
    let mut d = PreSkillShellDecision::Deny("x".into());
    d.withhold_approval();
    assert_eq!(d, PreSkillShellDecision::Deny("x".into()));
}
