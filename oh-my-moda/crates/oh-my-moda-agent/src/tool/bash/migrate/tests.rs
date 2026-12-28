use super::*;

#[test]
fn sleep_as_first_word_is_blocked() {
    assert!(first_word_is_sleep("sleep 5"));
    assert!(first_word_is_sleep("A=1 sleep 5"));
    assert!(!first_word_is_sleep("sleeper"));
    assert!(!first_word_is_sleep("echo sleep"));
}

#[test]
fn cwd_changing_builtins_are_detected() {
    assert!(changes_cwd("cd /tmp && x"));
    assert!(changes_cwd("(cd a; b)"));
    assert!(changes_cwd("pushd x"));
    assert!(!changes_cwd("echo abcd"));
}
