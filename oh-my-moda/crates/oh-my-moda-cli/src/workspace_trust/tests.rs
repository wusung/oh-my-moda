use super::*;
use clap::Parser;

fn needs(argv: &[&str]) -> bool {
    needs_trust(&Args::try_parse_from([&["ommd"], argv].concat()).unwrap())
}

#[test]
fn modes_that_apply_project_content_need_trust() {
    for argv in [
        &[][..], &["hi"], &["--continue"], &["--resume", "x"], &["--worktree"], &["--tmux"], &["--safe-mode"],
        &["--run"], &["--run", "-p"], &["--background", "hi"], &["--bg", "doctor"], &["--remote-control"],
        &["--vscode-insiders"], &["--from-pr", "1"],
    ] {
        assert!(needs(argv), "{argv:?}");
    }
}

#[test]
fn other_modes_do_not_ask() {
    for argv in [
        &["-p", "hi"][..], &["--background", "-p", "hi"], &["doctor"], &["setup-token"], &["attach", "x"],
        &["respawn", "--all"], &["--list-models"], &["--device-code-flow"], &["--remote-control-client", "h"],
        &["--from-pr", "1", "-p", "x"],
    ] {
        assert!(!needs(argv), "{argv:?}");
    }
}
