use super::*;
use oh_my_moda_model::traits::tool_name_limit::{ANTHROPIC_MESSAGES, OPENAI_COMPATIBLE};
use serde_json::json;

fn servers(list: &[(&str, &[&str])]) -> BTreeMap<String, Vec<Value>> {
    list.iter().map(|(s, tools)| (s.to_string(), tools.iter().map(|t| json!({"name": t})).collect())).collect()
}

fn names(tools: &[NamedTool]) -> Vec<&str> {
    tools.iter().map(|t| t.name.as_str()).collect()
}

#[test]
fn length_limit_depends_on_the_endpoint_type() {
    let at = |len: usize| "x".repeat(len - "mcp__s__".len());
    for limit in [OPENAI_COMPATIBLE, ANTHROPIC_MESSAGES] {
        let (fits, long) = (at(limit), at(limit + 1));
        let (tools, problems) = assign(&servers(&[("s", &[&fits, &long, "ok"])]), limit);
        assert_eq!(names(&tools), [format!("mcp__s__{fits}"), "mcp__s__ok".to_string()]);
        assert_eq!(problems.len(), 1);
        for part in ["'s'", &format!("'{long}'"), &(limit + 1).to_string(), &limit.to_string()] {
            assert!(problems[0].contains(part), "{part}: {}", problems[0]);
        }
    }
}

#[test]
fn collisions_drop_every_tool_involved() {
    let (tools, problems) = assign(&servers(&[("a.b", &["x", "y"]), ("a_b", &["x"]), ("c", &["p.q", "p_q", "r"])]), 128);
    assert_eq!(names(&tools), ["mcp__a_b__y", "mcp__c__r"]);
    assert_eq!(problems.len(), 2);
    assert!(problems[0].contains("'a.b'") && problems[0].contains("'a_b'"), "{}", problems[0]);
}

#[test]
fn number_of_tools_is_not_limited() {
    let many: Vec<String> = (0..500).map(|i| format!("t{i}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    assert_eq!(assign(&servers(&[("s", &many)]), 64).0.len(), 500);
}
