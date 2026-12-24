use super::*;

#[test]
fn only_listed_commands_are_allowed() {
    for command in registry::COMMANDS {
        assert_eq!(refusal(command.name).is_none(), ALLOWED.contains(&command.name), "{}", command.name);
    }
    for input in ["/run touch x", "/run\ttouch x", "/skill deploy", "/config", "/permissions add allow Bash"] {
        assert!(refusal(input).is_some(), "{input}");
    }
}

#[test]
fn allowed_names_exist_and_unknown_names_pass_through() {
    assert!(ALLOWED.iter().all(|name| registry::find(name).is_some()));
    assert_eq!(refusal("/no-such-command"), None);
}
