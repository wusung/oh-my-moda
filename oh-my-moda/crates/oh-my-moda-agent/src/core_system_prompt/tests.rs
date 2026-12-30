use super::*;

#[test]
fn core_system_prompt_defines_ommd_identity() {
    let prompt = core_system_prompt();
    assert!(!prompt.is_empty());
    assert!(prompt.contains("ommd"));
    assert!(prompt.contains("terminal"));
}

#[test]
fn core_system_prompt_uses_concise_direct_professional_tone() {
    let prompt = core_system_prompt();
    // FR-237-01: concise, direct, professional; no emotional fluff
    assert!(prompt.contains("concise, direct, and professional"));
    assert!(!prompt.contains("greetings"));
    assert!(!prompt.contains("pleasantries"));
    assert!(!prompt.contains("emotional fluff"));
}

#[test]
fn core_system_prompt_is_concise_by_default() {
    let prompt = core_system_prompt();
    // FR-237-02: concise by default; details only on request; safety/error complete
    assert!(prompt.contains("concise by default"));
    assert!(prompt.contains("explicitly asks for them"));
    assert!(prompt.contains("safety and error information in full"));
}

#[test]
fn core_system_prompt_requires_confirmation_before_destructive_change() {
    let prompt = core_system_prompt();
    // FR-237-03: confirmation before deleting data or modifying shared/production systems
    assert!(prompt.contains("confirmation"));
    assert!(prompt.contains("deleting data"));
    assert!(prompt.contains("shared or production systems"));
    // NFR-237-01: orthogonal to the permission mode, never skipped
    assert!(prompt.contains("orthogonal to the permission mode"));
    assert!(prompt.contains("never skipped"));
}

#[test]
fn core_system_prompt_acts_once_enough_is_known() {
    let prompt = core_system_prompt();
    assert!(prompt.contains(
        "Once you know enough to act, act. Do not work out again what the conversation has already established, or reopen a decision the user has made."
    ));
}

#[test]
fn core_system_prompt_recommends_one_option() {
    let prompt = core_system_prompt();
    assert!(prompt.contains(
        "When comparing options, recommend one instead of listing every possibility."
    ));
}

#[test]
fn core_system_prompt_looks_before_delete_or_overwrite() {
    let prompt = core_system_prompt();
    assert!(prompt.contains("Before you delete or overwrite something, look at what is there."));
}

#[test]
fn core_system_prompt_warns_external_content_is_published() {
    let prompt = core_system_prompt();
    assert!(prompt.contains(
        "Content sent to an external service is published; it may stay cached or indexed even after it is deleted."
    ));
}

#[test]
fn core_system_prompt_reports_outcomes_accurately() {
    let prompt = core_system_prompt();
    assert!(prompt.contains(
        "Report outcomes accurately. If a test failed, say so and include the output. If you skipped a step, say which one. When something is done and verified, say so plainly."
    ));
}

#[test]
fn core_system_prompt_points_to_code_with_file_path_line_number() {
    let prompt = core_system_prompt();
    assert!(prompt.contains("write it as `file_path:line_number`"));
}

#[test]
fn core_system_prompt_no_todo_auto_suggestion_point() {
    let prompt = core_system_prompt();
    assert!(!prompt.contains("proactively suggest marking"));
    assert!(!prompt.contains("(REQ-241)"));
}

#[test]
fn every_title_is_on_its_own_line() {
    let prompt = core_system_prompt();
    for title in ["Tone", "Length and format", "Proactivity", "Working on a task"] {
        assert!(
            prompt.contains(&format!("\n{title}\n- ")),
            "標題 {title} 應獨佔一行，後面接一個 -\n: {prompt}"
        );
    }
}
