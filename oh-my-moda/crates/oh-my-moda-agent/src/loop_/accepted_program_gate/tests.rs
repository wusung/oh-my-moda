//! SA-117：accept-program 允許清單 × Bash 權限閘門（受理前照一般流程、受理後放行、變更後拒絕）。

use super::*;
use oh_my_moda_config::accepted_programs::{AcceptedProgram, AcceptedPrograms};
use oh_my_moda_config::permission::{decide, Decision, ToolClass};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use serde_json::json;
use std::fs;
use std::path::PathBuf;

struct Fixture {
    dir: tempfile::TempDir,
    bin: PathBuf,
    prog: PathBuf,
    data_file: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let prog = bin.join("mytool");
    fs::write(&prog, "#!/bin/sh\necho v1\n").unwrap();
    let prog = prog.canonicalize().unwrap();
    let data_file = dir.path().join("accepted-programs.json");
    Fixture { dir, bin, prog, data_file }
}

fn accept(f: &Fixture) {
    let entry = AcceptedProgram {
        path: f.prog.to_string_lossy().into(),
        canonical_path: f.prog.to_string_lossy().into(),
        hash: oh_my_moda_config::accepted_programs::hash_file(&f.prog).unwrap(),
        size: fs::metadata(&f.prog).unwrap().len(),
        accepted_at: "2026-12-20T00:00:00Z".into(),
    };
    let list = AcceptedPrograms { programs: vec![entry] };
    fs::write(&f.data_file, serde_json::to_string(&list).unwrap()).unwrap();
}

fn gate(f: &Fixture, tool: &str, command: &str, rule: RuleDecision) -> RuleDecision {
    let path_env = f.bin.clone().into_os_string();
    apply_with(tool, &json!({"command": command}), f.dir.path(), Some(&path_env), &f.data_file, rule)
}

/// 非互動 Manual 模式（`ommd -p` 預設）下對 Bash（Other 類）的最終判定。
fn decide_manual(rule: &RuleDecision) -> Decision {
    decide(PermissionMode::Manual, PermissionPrompts::User, false, ToolClass::Other, rule, false, None, "Bash(mytool)")
}

#[test]
fn blocked_before_accept_allowed_after() {
    let f = fixture();
    let before = gate(&f, "bash", "mytool --version", RuleDecision::Unmatched);
    assert_eq!(before, RuleDecision::Unmatched);
    assert!(!matches!(decide_manual(&before), Decision::Allow), "受理前不得自動放行");

    accept(&f);
    let after = gate(&f, "bash", "mytool --version", RuleDecision::Unmatched);
    assert!(matches!(after, RuleDecision::Allow(ref r) if r.contains("accept-program")), "{after:?}");
    assert!(matches!(decide_manual(&after), Decision::Allow));
}

#[test]
fn changed_program_denied_even_with_allow_rule() {
    let f = fixture();
    accept(&f);
    fs::write(&f.prog, "#!/bin/sh\necho v2\n").unwrap();
    let rule = gate(&f, "bash", "mytool", RuleDecision::Allow("Bash(mytool:*)".into()));
    let RuleDecision::Deny(msg) = &rule else { panic!("expected Deny, got {rule:?}") };
    assert!(msg.contains("ommd accept-program"), "{msg}");
    assert!(matches!(decide_manual(&rule), Decision::Deny { .. }));
}

#[test]
fn explicit_rules_and_other_tools_untouched() {
    let f = fixture();
    accept(&f);
    let deny = RuleDecision::Deny("Bash(mytool:*)".into());
    assert_eq!(gate(&f, "bash", "mytool", deny.clone()), deny);
    let ask = RuleDecision::Ask("Bash(mytool:*)".into());
    assert_eq!(gate(&f, "bash", "mytool", ask.clone()), ask);
    assert_eq!(gate(&f, "read", "mytool", RuleDecision::Unmatched), RuleDecision::Unmatched);
}
