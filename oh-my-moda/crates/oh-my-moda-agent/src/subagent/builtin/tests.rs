use super::*;

#[test]
fn builtin_prompts_do_not_include_subagent_suffix() {
    // D-085：內建類型的 prompt 登記時不得帶子代理後綴，後綴僅於
    // 以子代理身份執行（Agent::is_subagent）時才疊加。
    for agent_type in builtin_agent_types() {
        assert!(
            !agent_type.prompt.contains(SUBAGENT_SUFFIX),
            "內建類型 {} 的 prompt 不得內建子代理後綴",
            agent_type.name
        );
    }
}

#[test]
fn default_builtin_prompt_excludes_subagent_suffix() {
    let default_prompt = builtin_agent_types()
        .iter()
        .find(|t| t.name == DEFAULT_SUBAGENT_TYPE)
        .expect("default 內建類型應存在")
        .prompt
        .clone();
    assert!(!default_prompt.contains("You are a subagent"));
    assert!(!default_prompt.contains(SUBAGENT_SUFFIX));
}
