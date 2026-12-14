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
