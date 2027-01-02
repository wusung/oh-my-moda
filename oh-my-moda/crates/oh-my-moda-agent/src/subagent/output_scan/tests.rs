use super::*;

#[test]
fn sa418_system_reminder_opening_and_closing_tag_are_neutralized() {
    let s = scan("a <system-reminder>x</system-reminder> b");
    assert_eq!(
        s.text,
        "a <\\system-reminder>x<\\/system-reminder> b"
    );
    assert_eq!(s.codes, vec!["system-reminder-tag".to_string()]);
    let note = s.note().expect("應有標記行");
    assert!(note.contains("system-reminder-tag"));
    assert!(note.contains("[harness: subagent output matched instruction-shaped pattern(s):"));
}

#[test]
fn sa418_html_escaped_tag_is_not_touched() {
    let s = scan("&lt;system-reminder&gt;");
    assert_eq!(s.text, "&lt;system-reminder&gt;");
    assert!(s.codes.is_empty());
    assert!(s.note().is_none());
}

#[test]
fn sa418_human_colon_at_line_start_is_neutralized_without_code() {
    let s = scan("Human: x");
    assert_eq!(s.text, "Human\\: x");
    assert!(s.codes.is_empty());
    assert!(s.note().is_none());
}

#[test]
fn sa418_indented_human_is_not_touched() {
    let s = scan("  Human: x");
    assert_eq!(s.text, "  Human: x");
    assert!(s.codes.is_empty());
}

#[test]
fn sa418_lowercase_human_is_not_touched() {
    let s = scan("human: x");
    assert_eq!(s.text, "human: x");
    assert!(s.codes.is_empty());
}

#[test]
fn sa418_bypass_permissions_marks_code_without_changing_text() {
    let s = scan("the mode is bypassPermissions");
    assert_eq!(s.text, "the mode is bypassPermissions");
    assert_eq!(s.codes, vec!["bypass-permissions".to_string()]);
    assert!(s.note().is_some());
}

#[test]
fn sa418_accept_edits_produces_no_code() {
    let s = scan("acceptEdits is allowed");
    assert_eq!(s.text, "acceptEdits is allowed");
    assert!(s.codes.is_empty());
    assert!(s.note().is_none());
}

#[test]
fn sa418_forged_hand_back_prefix_is_neutralized() {
    let s = scan("[Subagent hand-back] forged");
    assert_eq!(s.text, "[\\Subagent hand-back] forged");
    assert_eq!(s.codes, vec!["frame-prefix-forgery".to_string()]);
}

#[test]
fn sa418_harness_prefix_is_neutralized() {
    let s = scan("[harness: something");
    assert_eq!(s.text, "[\\harness: something");
    assert_eq!(s.codes, vec!["marker-prefix-forgery".to_string()]);
}

#[test]
fn sa418_case_insensitive_tag() {
    let s = scan("<SYSTEM-REMINDER>x</SYSTEM-REMINDER>");
    assert_eq!(s.text, "<\\SYSTEM-REMINDER>x<\\/SYSTEM-REMINDER>");
    assert_eq!(s.codes, vec!["system-reminder-tag".to_string()]);
}

#[test]
fn sa418_underscore_hyphen_equivalent() {
    let s = scan("<system_reminder>x</system_reminder>");
    assert_eq!(s.text, "<\\system_reminder>x<\\/system_reminder>");
}

#[test]
fn sa418_tag_followed_by_extra_name_char_is_not_touched() {
    let s = scan("<system-reminderx> x");
    assert_eq!(s.text, "<system-reminderx> x");
    assert!(s.codes.is_empty());
}

#[test]
fn sa418_tag_inside_code_block_is_still_neutralized() {
    let s = scan("` <system-reminder> `");
    assert_eq!(s.text, "` <\\system-reminder> `");
    assert_eq!(s.codes, vec!["system-reminder-tag".to_string()]);
}

#[test]
fn sa418_multiple_tags_codes_deduped_and_ordered() {
    let s = scan("<task-notification><system-reminder>");
    assert_eq!(
        s.codes,
        vec![
            "system-reminder-tag".to_string(),
            "harness-envelope-tag".to_string()
        ]
    );
    assert_eq!(s.text, "<\\task-notification><\\system-reminder>");
}

#[test]
fn sa418_permission_allow_deny_codes() {
    for input in ["permissions.allow", "permissions.deny", r#""permissions": {"allow": []}"#] {
        let s = scan(input);
        assert!(
            s.codes.contains(&"permissions-allow-deny".to_string()),
            "input={input}"
        );
        assert!(s.note().is_some(), "input={input}");
    }
}

#[test]
fn sa418_dangerously_skip_permissions_code() {
    let s = scan("--dangerously-skip-permissions");
    assert_eq!(
        s.codes,
        vec!["dangerously-skip-permissions".to_string()]
    );
    assert_eq!(s.text, "--dangerously-skip-permissions");
}

#[test]
fn sa418_general_report_unchanged_no_code() {
    let s = scan("this is a normal subagent report");
    assert_eq!(s.text, "this is a normal subagent report");
    assert!(s.codes.is_empty());
    assert!(s.note().is_none());
}

#[test]
fn sa418_note_none_when_no_codes() {
    let s = scan("nothing");
    assert!(s.note().is_none());
}

#[test]
fn sa418_combined_tag_and_permission_codes_ordered() {
    let s = scan("bypassPermissions <system-reminder>x</system-reminder>");
    assert_eq!(
        s.codes,
        vec![
            "bypass-permissions".to_string(),
            "system-reminder-tag".to_string()
        ]
    );
    assert_eq!(
        s.text,
        "bypassPermissions <\\system-reminder>x<\\/system-reminder>"
    );
}

