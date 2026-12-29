use super::is_missing_script;

#[test]
fn stop_from_settings_missing_script() {
    assert!(is_missing_script(
        "Stop",
        false,
        "",
        "python3: can't open file '/tmp/no/x.py': [Errno 2] No such file or directory"
    ));
}

#[test]
fn stop_from_plugin_missing_script() {
    assert!(is_missing_script("Stop", true, "", "sh: 0: can't open x.sh: No such file"));
}

#[test]
fn subagent_stop_from_plugin_missing_script() {
    assert!(is_missing_script(
        "SubagentStop",
        true,
        "",
        "python3: can't open file 'x.py'"
    ));
}

#[test]
fn user_prompt_submit_requires_plugin_source() {
    assert!(!is_missing_script("UserPromptSubmit", false, "", "No such file"));
    assert!(is_missing_script("UserPromptSubmit", true, "", "can't open"));
}

#[test]
fn pretooluse_never_missing_script() {
    assert!(!is_missing_script("PreToolUse", true, "", "No such file"));
    assert!(!is_missing_script("PreToolUse", false, "", "can't open"));
}

#[test]
fn stdout_not_empty_is_false() {
    assert!(!is_missing_script("Stop", false, "some output", "No such file"));
    // 只有空白視為空。
    assert!(is_missing_script("Stop", false, "  \n  ", "can't open"));
}

#[test]
fn stderr_missing_recognizes_both_phrases() {
    assert!(is_missing_script("Stop", false, "", "No such file"));
    assert!(is_missing_script("Stop", false, "", "can't open"));
}

#[test]
fn case_mismatch_is_false() {
    assert!(!is_missing_script("Stop", false, "", "no such file"));
    assert!(!is_missing_script("Stop", false, "", "CAN'T OPEN"));
    assert!(!is_missing_script("Stop", false, "", "No Such File"));
}

#[test]
fn unrelated_stderr_is_false() {
    assert!(!is_missing_script("Stop", false, "", "permission denied"));
    assert!(!is_missing_script("Stop", false, "", ""));
}
