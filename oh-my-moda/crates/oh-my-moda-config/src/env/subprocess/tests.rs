use super::*;
use std::ffi::OsStr;

#[test]
fn removes_only_the_listed_variables() {
    let mut cmd = Command::new("true");
    remove_inherited_credentials(&mut cmd);
    let mut removed: Vec<_> = cmd.get_envs().map(|(k, v)| (k.to_owned(), v.is_none())).collect();
    let mut expected: Vec<_> = SENSITIVE_ENV_VARS.iter().map(|k| (OsStr::new(k).to_owned(), true)).collect();
    removed.sort();
    expected.sort();
    assert_eq!(removed, expected);
}

#[test]
fn value_set_after_removal_is_kept() {
    let mut cmd = Command::new("true");
    remove_inherited_credentials(&mut cmd);
    cmd.env("ANTHROPIC_API_KEY", "explicit");
    let value = cmd.get_envs().find(|(k, _)| *k == "ANTHROPIC_API_KEY").and_then(|(_, v)| v);
    assert_eq!(value, Some(OsStr::new("explicit")));
}
