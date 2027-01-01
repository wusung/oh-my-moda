use super::*;

#[test]
fn only_parameter_items_become_deny_rules() {
    let listed = [
        "Bash",
        "Bash(rm *)",
        "Bash(command:rm)",
        "Bash(run_in_background:true)",
        "Agent(model:opus)",
        "mcp__s__t(repo:x)",
        "mcp__s(repo:x)",
        "mcp__s__*(repo:x)",
    ]
    .map(String::from);
    assert_eq!(rules(Some(&listed)), ["Bash(run_in_background:true)", "Agent(model:opus)", "mcp__s__t(repo:x)"]);
    assert!(rules(None).is_empty());
}
