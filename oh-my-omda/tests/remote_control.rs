use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_remote_control_session_name_prefix_rejects_colon() {
    // Test that a prefix containing ':' is rejected.
    let mut cmd = Command::cargo_bin("oh-my-omda").unwrap();
    cmd.args(["remote-control", "--remote-control-session-name-prefix", "invalid:prefix"]);
    cmd.assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("--remote-control-session-name-prefix only allows [A-Za-z0-9._-]"));
}