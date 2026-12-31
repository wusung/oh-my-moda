use super::*;
use clap::Parser;

fn tightened(edit: impl FnOnce(&mut Settings)) -> Settings {
    let mut settings = Settings::default();
    edit(&mut settings);
    only_ask(&mut settings);
    settings
}

/// AC-047-08、AC-047-10：能自動核准的設定都不留下；收緊的設定原樣保留。
#[test]
fn only_restrictions_remain() {
    let s = tightened(|s| {
        s.permissions.allow = vec!["Bash(*)".into()];
        s.permissions.deny = vec!["Bash(touch *)".into()];
        s.permissions.ask = vec!["Read".into()];
        s.permissions.prompts = PermissionPrompts::Auto;
        s.permissions.prompt_tool = Some("mcp__a__b".into());
    });
    assert!(s.permissions.allow.is_empty() && s.permissions.prompt_tool.is_none());
    assert_eq!((s.permissions.deny.len(), s.permissions.ask.len()), (1, 1));
    assert!(s.permissions.prompts == PermissionPrompts::User);

    use PermissionMode::*;
    for (mode, kept) in [(BypassPermissions, Manual), (Auto, Manual), (AcceptEdits, Manual), (Accept, Manual), (Manual, Manual), (Plan, Plan), (DontAsk, DontAsk)] {
        assert_eq!(tightened(|s| s.permissions.mode = mode).permissions.mode, kept, "{mode:?}");
    }
    assert!(tightened(|s| s.permissions.mode = DontAsk).permissions.prompts == PermissionPrompts::Deny);
    assert!(tightened(|s| s.permissions.prompts = PermissionPrompts::Deny).permissions.prompts == PermissionPrompts::Deny);
    // D-406：遠端回合視為沒有人在終端機前。
    assert!(s.permissions.remote);
}

#[test]
fn flags_are_taken_from_the_command_line() {
    let args = Args::try_parse_from(["ommd", "--remote-control", "--permission-mode", "plan", "--disallowed-tools", "Bash", "--restricted"]).unwrap();
    let host = HostTools::from_args(&args);
    assert_eq!((host.permission_mode, host.disallowed.as_slice(), host.restricted), (Some(PermissionMode::Plan), ["Bash".to_string()].as_slice(), true));
}
