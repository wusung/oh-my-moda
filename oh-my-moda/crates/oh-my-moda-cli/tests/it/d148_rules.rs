//! D-148／REQ-298 AC-298-07～15：路徑寫法、起點、工具對應與警告。
#![cfg(unix)]

use crate::d148_support::*;
use serde_json::json;
use crate::d148_support;

fn denied(run: &Run) -> Vec<bool> {
    (0..run.results.len()).map(|i| run.denied(i)).collect()
}

#[test]
fn ac_298_07_all_seven_spellings_are_denied() {
    let env = Env::new();
    let calls = SEVEN.map(read);
    let ctl = env.control(&calls);
    assert!(ctl.results.iter().all(|(t, _)| t.contains(SECRET)));
    let run = env.deny(&["Read(secret.txt)"], &calls);
    assert_eq!(denied(&run), [true; 7], "{:?}", run.results);
    assert!(run.results[0].0.contains("Read(secret.txt)") && run.results[0].0.contains(&env.settings_file()), "NFR-298-05：{}", run.results[0].0);
}

#[test]
fn ac_298_08_rule_roots() {
    let env = Env::new();
    let calls = ["secret.txt", "sub/deep/secret.txt", "<O>/secret.txt", "<H>/secret.txt"].map(read);
    env.control(&calls);
    for (rule, want) in [
        ("Read(secret.txt)", [true, true, false, false]),
        ("Read(//**/secret.txt)", [true, true, true, true]),
        ("Read(~/secret.txt)", [false, false, false, true]),
        ("Read(//<P>/secret.txt)", [true, false, false, false]),
        ("Read(sub)", [false, true, false, false]),
    ] {
        let run = env.deny(&[rule], &calls);
        assert_eq!(denied(&run), want, "{rule}");
        assert!(run.results.iter().all(|(t, e)| *e || t.contains(SECRET)), "{rule}");
    }
}

#[test]
fn ac_298_09_additional_directories_and_cd() {
    let env = Env::new();
    let calls = [read("<O>/secret.txt"), ("bash", json!({"command": "cd sub"})), read("<P>/secret.txt"), read("secret.txt")];
    let bypass = json!({"defaultMode": "bypassPermissions"});
    let ctl = env.run(bypass, &["--add-dir", "<O>"], &calls);
    assert!([0, 2, 3].iter().all(|i| ctl.results[*i].0.contains(SECRET)));
    let deny = json!({"defaultMode": "bypassPermissions", "deny": ["Read(secret.txt)"]});
    assert_eq!(denied(&env.run(deny, &["--add-dir", "<O>"], &calls)), [true, false, true, true]);
}

#[test]
fn ac_298_10_read_deny_blocks_creating_the_file() {
    for call in [write("new.txt"), write("./new.txt")] {
        let env = Env::new();
        env.control(&[call.clone()]);
        assert!(env.get("<P>/new.txt").is_some());
        std::fs::remove_file(env.path("<P>/new.txt")).unwrap();
        assert!(env.deny(&["Read(new.txt)"], &[call]).denied(0));
        assert!(env.get("<P>/new.txt").is_none());
    }
}

#[test]
fn ac_298_11_glob_and_grep_on_a_denied_directory() {
    let env = Env::new();
    let calls = [glob("**/*.txt"), glob("secrets/*"), grep("secrets"), glob("<P>/s*/*.txt"), glob("sub/../secrets/k.txt")];
    let ctl = env.control(&calls);
    assert!(ctl.results.iter().all(|(t, _)| t.contains("k.txt")), "{:?}", ctl.results);
    let run = env.deny(&["Read(secrets/**)"], &calls);
    assert_eq!(denied(&run), [false, true, true, false, true], "{:?}", run.results);
    assert!(run.results[0].0.contains("ok.txt") && !run.results[0].0.contains("secrets"), "{}", run.results[0].0);
    assert!(run.results[3].0.contains("sub/a.txt") && !run.results[3].0.contains("secrets"), "{}", run.results[3].0);
}

/// deny 規則與工作目錄圍欄（SA-172）的過濾同時生效，互不取代。
#[test]
fn deny_rules_and_working_directory_fence_filter_together() {
    let env = Env::new();
    env.put("<O>/out.txt", "TOP-OUT");
    std::os::unix::fs::symlink(env.path("<O>/out.txt"), env.path("<P>/leak.txt")).unwrap();
    let calls = [glob("*.txt"), grep("."), grep("<O>"), glob("sub/../../../o/*.txt")];
    for (deny, fence) in [(false, false), (true, false), (false, true), (true, true)] {
        let rules = if deny { vec!["Read(secret.txt)"] } else { vec![] };
        let settings = json!({"defaultMode": "bypassPermissions", "deny": rules, "blockReadsOutsideWorkingDirectories": fence});
        let run = env.run(settings, &[], &calls);
        for (text, is_error) in &run.results[..2] {
            assert!(!is_error && text.contains("ok.txt"), "{text}");
            assert_eq!(text.contains("secret.txt"), !deny, "deny={deny} fence={fence}: {text}");
            assert_eq!(text.contains("leak.txt"), !fence, "deny={deny} fence={fence}: {text}");
        }
        for (text, is_error) in &run.results[2..] {
            assert_eq!(*is_error, fence, "deny={deny} fence={fence}: {text}");
        }
    }
}

/// safe mode 照常套用權限規則（D-174），路徑比對與啟動警告也要相同。
#[test]
fn safe_mode_applies_path_rules_and_warnings() {
    let env = Env::new();
    let rules = json!({"defaultMode": "bypassPermissions", "deny": ["Read(secret.txt)", "Write(ok.txt)"]});
    let run = env.run(rules, &["--safe-mode"], &[read("./secret.txt"), write("ok.txt"), read("ok.txt")]);
    assert_eq!(denied(&run), [true, true, false], "{:?}", run.results);
    assert_eq!(run.warnings("Write(ok.txt)"), 1, "{}", run.stderr);
}

#[test]
fn ac_298_12_case_insensitive() {
    let env = Env::new();
    env.control(&[read("secret.txt")]);
    assert!(env.deny(&["Read(SECRET.TXT)"], &[read("secret.txt")]).denied(0));
}

#[test]
fn ac_298_13_ask_edit_covers_write_even_in_bypass() {
    let env = Env::new();
    let perms = json!({"defaultMode": "bypassPermissions", "ask": ["Edit(src/**)"], "allow": ["Write"]});
    let run = env.run(perms, &[], &[write("src/n.ts"), write("y.txt")]);
    assert_eq!(denied(&run), [true, false], "{:?}", run.results);
    assert!(run.results[0].0.contains("需要核准"), "{}", run.results[0].0);
    assert!(env.get("<P>/src/n.ts").is_none() && env.get("<P>/y.txt").is_some());
}

#[test]
fn ac_298_14_existing_text_rules_still_deny_and_warn() {
    let env = Env::new();
    for (rule, call, hint) in [
        ("Write(secret.txt)", write("secret.txt"), "Edit(secret.txt)".to_string()),
        ("Read(/<P>/secret.txt)", read("<P>/secret.txt"), format!("Read(/{}/secret.txt)", env.fill("<P>"))),
        ("Read(../../o/secret.txt)", read("../../o/secret.txt"), format!("Read(/{}/secret.txt)", env.fill("<O>"))),
        ("Read(/<P>/*.txt)", read("<P>/sub/a.txt"), format!("Read(/{}/*.txt)", env.fill("<P>"))),
    ] {
        env.control(&[call.clone()]);
        let run = env.deny(&[rule], &[call]);
        assert!(run.denied(0) && run.results[0].0.contains(&hint), "{rule}: {:?}", run.results);
        assert_eq!(run.warnings(&env.rule(rule)), 1, "{rule}: {}", run.stderr);
        assert!(run.stderr.contains(&hint) && run.stderr.contains(&env.settings_file()), "{rule}: {}", run.stderr);
    }
    env.put("<P>/secret.txt", SECRET);
    for rule in ["Read(**)", "Read(*secret.txt)"] {
        let run = env.deny(&[rule], &[read("<O>/secret.txt"), read("secret.txt")]);
        assert_eq!(denied(&run), [false, true], "{rule}");
        assert_eq!(run.warnings(rule), 0, "{rule}: {}", run.stderr);
    }
}

#[test]
fn ac_298_15_forms_that_do_not_match_paths_warn_once() {
    let env = Env::new();
    let forms = [("Write", "Edit(a/b)"), ("NotebookEdit", "Edit(a/b)"), ("Grep", "Read(a/b)"), ("Glob", "Read(a/b)"), ("fs", "Read(a/b)")];
    for list in ["allow", "ask", "deny"] {
        let rules: Vec<String> = forms.iter().map(|(t, _)| format!("{t}(a/b)")).collect();
        let run = env.run(json!({ list: rules }), &[], &[read("ok.txt")]);
        for (tool, hint) in forms {
            let rule = format!("{tool}(a/b)");
            assert_eq!(run.warnings(&rule), 1, "{list} {rule}: {}", run.stderr);
            let line = run.stderr.lines().find(|l| l.contains(&format!("'{rule}'"))).unwrap();
            assert!(line.contains(hint) && line.contains(&env.settings_file()), "{list}: {line}");
        }
    }
    let run = env.run(json!({}), &["--disallowed-tools", "Write(a/b) fs(a/b)"], &[read("ok.txt")]);
    assert_eq!((run.warnings("Write(a/b)"), run.warnings("fs(a/b)")), (1, 1), "{}", run.stderr);
}

#[test]
fn d392_glob_deny_checks_path_param() {
    let env = Env::new();
    // path 指向被 deny 的目錄 → 拒絕（AC-250-05-01）。
    let calls = [
        ("glob", json!({"pattern": "*.txt", "path": "<P>/sub"})),
        ("glob", json!({"pattern": "*.txt", "path": "<P>/secrets"})),
        // path 指向非 deny 目錄 → 不拒絕。
        ("glob", json!({"pattern": "*.txt", "path": "<P>"})),
    ];
    let ctl = env.control(&calls);
    assert!(!ctl.denied(0) && !ctl.denied(1) && !ctl.denied(2), "{:?}", ctl.results);
    let run = env.deny(&["Read(sub/**)", "Read(secrets/**)"], &calls);
    assert_eq!(denied(&run), [true, true, false], "{:?}", run.results);
    // 不帶 path 的 glob 不會因 path 被拒（sub 內檔被 per-file 濾除，不拒絕整次呼叫）。
    let run2 = env.deny(&["Read(sub/**)"], &[("glob", json!({"pattern": "**/*.txt"}))]);
    assert!(!run2.denied(0), "{:?}", run2.results);
    assert!(
        run2.results[0].0.contains("ok.txt") && !run2.results[0].0.contains("sub/"),
        "{}",
        run2.results[0].0
    );
}

#[test]
fn d392_glob_block_reads_checks_path_param() {
    let env = Env::new();
    let settings = json!({"defaultMode": "bypassPermissions", "blockReadsOutsideWorkingDirectories": true});
    // path 指向工作目錄外 → blockReads 拒絕（AC-250-05-01）。
    let run = env.run(settings, &[], &[("glob", json!({"pattern": "*.txt", "path": "<O>"}))]);
    assert!(run.denied(0), "{:?}", run.results);
    // 對照：同樣的 path、不開 blockReads → 不拒絕。
    let ctl = env.run(json!({"defaultMode": "bypassPermissions"}), &[], &[("glob", json!({"pattern": "*.txt", "path": "<O>"}))]);
    assert!(!ctl.denied(0), "{:?}", ctl.results);
    assert!(ctl.results[0].0.contains("secret.txt"), "{}", ctl.results[0].0);
}
