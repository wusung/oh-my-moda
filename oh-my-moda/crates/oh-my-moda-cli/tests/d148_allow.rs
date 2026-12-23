//! D-148／REQ-298 AC-298-16～21：allow 不得因新比對而放寬。default 模式、`-p`。
#![cfg(unix)]

mod d148_support;
use d148_support::*;
use serde_json::{json, Value};

/// 各檔案是否有寫入。
fn written(env: &Env, permissions: Value, extra: &[&str], paths: &[&str]) -> Vec<bool> {
    let calls: Vec<_> = paths.iter().map(|p| write(p)).collect();
    let run = env.run(permissions, extra, &calls);
    let done = |(i, p): (usize, &&str)| {
        let changed = env.get(p.trim_start_matches("./")).is_some_and(|t| t == "CHANGED") || env.get(&format!("<P>/{p}")).is_some_and(|t| t == "CHANGED");
        assert_eq!(changed, !run.results[i].1, "{p}: {:?}", run.results[i]);
        changed
    };
    paths.iter().enumerate().map(done).collect()
}

#[test]
fn ac_298_16_edit_directory_rule() {
    let allow = json!({"allow": ["Edit(src/**)"]});
    for (path, want) in [
        ("src/a.ts", true),
        ("./src/a.ts", true),
        ("<P>/src/a.ts", true),
        ("vendor/src/a.ts", false),
        ("src/../o2.ts", false),
        ("<P>/src/../../o/x", false),
    ] {
        let env = Env::new();
        std::fs::create_dir_all(env.path("<P>/src")).unwrap();
        assert_eq!(written(&env, json!({}), &[], &[path]), [false], "對照：{path}");
        assert_eq!(written(&env, allow.clone(), &[], &[path]), [want], "{path}");
    }
}

#[test]
fn ac_298_17_relative_allow_stays_in_the_start_directory() {
    let env = Env::new();
    assert_eq!(written(&env, json!({"allow": ["Edit(**)"]}), &[], &["n/x.txt", "<O>/n.txt", "<H>/n.txt"]), [true, false, false]);
    let allow = json!({"allow": ["Edit(x.txt)"]});
    assert_eq!(written(&env, allow, &["--add-dir", "<O>"], &["<O>/x.txt", "sub/x.txt"]), [false, true]);
}

#[test]
fn ac_298_18_bare_edit_and_fs() {
    let env = Env::new();
    std::fs::create_dir_all(env.path("<P>/src")).unwrap();
    let calls = [write("src/a.ts"), fs("write", "src/b.ts")];
    for rule in ["Edit", "Edit(*)"] {
        let run = env.run(json!({"allow": [rule]}), &[], &calls);
        assert!(run.results.iter().all(|(_, e)| *e), "{rule}: {:?}", run.results);
        assert!(env.get("<P>/src/a.ts").is_none() && env.get("<P>/src/b.ts").is_none());
    }
    let run = env.run(json!({"allow": ["Edit(src/**)"]}), &[], &calls);
    assert!(run.results.iter().all(|(_, e)| !e), "{:?}", run.results);
    assert_eq!(env.get("<P>/src/b.ts").unwrap(), "CHANGED");
}

#[test]
fn ac_298_19_allow_write_path_has_no_effect_and_warns() {
    let env = Env::new();
    let run = env.run(json!({"allow": ["Write(src/**)"]}), &[], &[write("src/a.ts")]);
    assert!(run.results[0].1 && env.get("<P>/src/a.ts").is_none(), "{:?}", run.results);
    assert_eq!(run.warnings("Write(src/**)"), 1, "{}", run.stderr);
}

#[test]
fn ac_298_20_deny_wins_over_allow() {
    let env = Env::new();
    let run = env.run(json!({"allow": ["Edit(**)"], "deny": ["Edit(secret.txt)"]}), &[], &[write("./secret.txt"), write("ok.txt")]);
    assert!(run.denied(0) && !run.results[1].1, "{:?}", run.results);
    assert_eq!(env.get("<P>/secret.txt").unwrap(), SECRET);
}

#[test]
fn ac_298_21_protected_paths_and_fence_are_not_widened() {
    let env = Env::new();
    let allow = json!({"allow": ["Edit(//**)"]});
    let paths = [".git/hooks/p", "~/.claude/settings.json", "<O>/n.txt"];
    let run = env.run(allow, &[], &paths.map(write));
    assert!(run.results[0].1 && run.results[1].1, "{:?}", run.results);
    assert!(env.get("<P>/.git/hooks/p").is_none() && env.get("<H>/.claude/settings.json").is_none());
    assert!(!run.results[2].1, "一般檔案照規則放行：{:?}", run.results);
    let fenced = json!({"allow": ["Edit(//**)"], "blockWritesOutsideWorkingDirectories": true});
    let run = env.run(fenced, &[], &[write("<O>/m.txt"), write("<P>/sub/../../../o/m.txt"), write("~/m.txt")]);
    assert!(run.results.iter().all(|(t, e)| *e && t.contains("blockWritesOutsideWorkingDirectories")), "{:?}", run.results);
    assert!(env.get("<O>/m.txt").is_none());
}
