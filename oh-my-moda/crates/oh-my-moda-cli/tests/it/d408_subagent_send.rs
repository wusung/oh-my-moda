//! D-408：`ommd subagent send` 是另一個行程，查不到先前建立的子代理，維持回報找不到。

use crate::d217_support::Sandbox;
use std::process::Stdio;

#[test]
fn d408_a_new_process_does_not_find_the_subagent() {
    let sb = Sandbox::new();
    let run = |args: &[&str]| {
        let out = sb.command(9, args).stdin(Stdio::null()).output().unwrap();
        (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let (created, stderr) = run(&["subagent", "create", "--agent", "default"]);
    let id = created.lines().find_map(|l| l.strip_prefix("Created subagent: ")).unwrap_or_else(|| panic!("{created}{stderr}"));
    let (stdout, stderr) = run(&["subagent", "send", id.trim(), "hello"]);
    assert!(stderr.contains("Subagent not found") && !stdout.contains("Message sent"), "{stdout}{stderr}");
}
