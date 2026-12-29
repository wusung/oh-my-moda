use super::*;

#[test]
fn only_listed_commands_are_allowed() {
    for command in registry::COMMANDS {
        assert_eq!(refusal(command.name).is_none(), ALLOWED.contains(&command.name), "{}", command.name);
    }
    for input in ["/run touch x", "/run\ttouch x", "/context", "/context all", "/skill deploy", "/config", "/permissions add allow Bash"] {
        assert!(refusal(input).is_some(), "{input}");
    }
}

#[test]
fn allowed_names_exist() {
    assert!(ALLOWED.iter().all(|name| registry::find(name).is_some()));
}

#[test]
fn unknown_names_and_top_level_skills_are_refused() {
    // D-102：頂層 /<技能> 不在判定表內，遠端不得解析為本機技能腳本（review FAIL：安全問題）。
    for input in ["/no-such-command", "/deploy x", "/qadir", "/deploy\tx"] {
        assert!(refusal(input).is_some(), "{input}");
    }
    assert_eq!(refusal("/help"), None);
}
