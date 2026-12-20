use super::*;

#[test]
fn first_press_hints_second_exits_then_force() {
    assert_eq!(action_for(1), Action::Hint);
    assert_eq!(action_for(2), Action::Exit);
    assert_eq!(action_for(3), Action::ForceExit);
}

#[test]
fn disabled_install_leaves_disposition_alone() {
    assert!(PromptSigint::install(false).is_none());
}
