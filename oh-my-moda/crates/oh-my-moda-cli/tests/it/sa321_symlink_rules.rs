//! SA-321／REQ-298 階段 B（FR-298-07）：路徑規則同時比對要求的路徑與連結指向的實際檔案。
#![cfg(unix)]

use crate::d148_support::*;
use serde_json::{json, Value};
use crate::d148_support;

const APPROVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d183_approver.py");

fn bash(command: &str) -> (&'static str, Value) {
    ("bash", json!({ "command": command }))
}

/// default 模式下以 `allow` 執行一次寫入，回傳是否放行。
fn allowed(env: &Env, start: &str, allow: &[&str], extra: &[&str], call: (&str, Value)) -> bool {
    !env.run_from(start, json!({ "allow": allow }), extra, &[call]).results[0].1
}

/// AC-298-30（C30）：連結指向被 deny 的檔案。
#[test]
fn ac_298_30_deny_follows_a_link_to_the_file() {
    let env = Env::new();
    env.link("secret.txt", "<P>/lnk.txt");
    let reads = [read("lnk.txt"), read("<P>/lnk.txt"), grep("lnk.txt")];
    assert!(env.control(&reads).results.iter().all(|(t, _)| t.contains(SECRET)));
    let run = env.deny(&["Read(secret.txt)"], &reads);
    for i in 0..reads.len() {
        assert!(run.denied(i) && !run.results[i].0.contains(SECRET), "{:?}", run.results[i]);
    }
    for call in [write("lnk.txt"), edit("lnk.txt")] {
        let ctl = Env::new();
        ctl.link("secret.txt", "<P>/lnk.txt");
        ctl.control(&[call.clone()]);
        assert_eq!(ctl.get("<P>/secret.txt").unwrap(), "CHANGED", "對照：{call:?}");
        for rule in ["Edit(secret.txt)", "Read(secret.txt)"] {
            let run = env.deny(&[rule], &[call.clone()]);
            assert!(run.denied(0), "{rule} {call:?}: {:?}", run.results[0]);
            assert_eq!(env.get("<P>/secret.txt").unwrap(), SECRET);
        }
        let run = env.run(json!({"defaultMode": "bypassPermissions", "ask": ["Edit(secret.txt)"]}), &[], &[call.clone()]);
        assert!(run.denied(0) && env.get("<P>/secret.txt").unwrap() == SECRET, "ask {call:?}: {:?}", run.results[0]);
    }
}

/// AC-298-31（C31）、C2：兩個位置都要有 allow，但不必是同一條。
#[test]
fn ac_298_31_allow_needs_both_places() {
    let env = Env::new();
    env.link("<O>", "<P>/src/out");
    for (allow, want) in [
        (vec!["Edit(src/**)"], false),
        (vec!["Edit(//<O>/**)"], false),
        (vec!["Edit(src/**)", "Edit(//<O>/**)"], true),
        (vec!["Edit(//**)"], true),
    ] {
        assert_eq!(allowed(&env, "<P>", &allow, &[], write("src/out/x")), want, "{allow:?}");
        assert_eq!(env.get("<O>/x").is_some(), want, "{allow:?}");
        let _ = std::fs::remove_file(env.path("<O>/x"));
    }
}

/// AC-298-32（C32）：規則本身經過連結目錄。
#[test]
fn ac_298_32_rules_that_go_through_a_linked_directory() {
    let env = Env::new();
    env.link("<O>", "<P>/dlnk");
    let calls = [read("<O>/secret.txt"), read("dlnk/secret.txt"), grep("<O>"), write("<O>/secret.txt")];
    env.control(&calls[..3]);
    for rule in ["Read(//<P>/dlnk/**)", "Read(~/proj/dlnk/**)", "Read(/<P>/dlnk/**)", "Read(//<O>/**)"] {
        let run = env.deny(&[rule], &calls);
        assert!((0..4).all(|i| run.denied(i)), "{rule}: {:?}", run.results);
        assert_eq!(env.get("<O>/secret.txt").unwrap(), SECRET);
    }
    let run = env.deny(&["Read(dlnk/**)"], &calls);
    assert!(run.results[0].0.contains(SECRET) && run.denied(1), "相對規則只擋連結路徑：{:?}", run.results);
}

/// C5：搜尋結果不含經連結到達的被擋檔案；沒有規則時輸出不變（預期值在修改前的程式上也通過）。
#[test]
fn c5_search_results_skip_links_to_denied_files() {
    let env = Env::new();
    env.link("<O>", "<P>/dlnk");
    env.link("secret.txt", "<P>/lnk.txt");
    env.link("ok.txt", "<P>/fine.txt");
    env.link("loop.txt", "<P>/loop.txt");
    let calls = [glob("*.txt"), glob("*/*.txt"), glob("*"), grep("."), glob("dlnk/../../home/proj/*.txt")];
    let list = |run: &Run, i: usize, key: &str| {
        let v: Value = serde_json::from_str(&run.results[i].0).unwrap_or_else(|_| panic!("{:?}", run.results[i]));
        let mut items: Vec<String> = v[key].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect();
        items.sort();
        items
    };
    let ctl = env.control(&calls);
    assert_eq!(list(&ctl, 0, "files"), ["fine.txt", "lnk.txt", "loop.txt", "ok.txt", "secret.txt"]);
    assert_eq!(list(&ctl, 1, "files"), ["dlnk/secret.txt", "secrets/k.txt", "sub/a.txt"]);
    assert_eq!(list(&ctl, 3, "matches").len(), 7);
    let run = env.deny(&["Read(//<O>/**)", "Read(//<P>/secret.txt)"], &calls);
    assert_eq!(list(&run, 0, "files"), ["fine.txt", "ok.txt"]);
    assert_eq!(list(&run, 1, "files"), ["secrets/k.txt", "sub/a.txt"]);
    assert_eq!(list(&run, 2, "files"), ["fine.txt", "ok.txt", "secrets", "sub"]);
    let matches = list(&run, 3, "matches");
    assert_eq!(matches.len(), 5, "{matches:?}");
    assert!(!matches.iter().any(|m| m.contains("lnk")), "{matches:?}");
}

/// AC-298-33（C33）：迴圈在 bypassPermissions 直接拒絕；其他模式回到詢問，-p 無核准者因此拒絕（FR-153-32）。懸空連結看它指向哪裡。
#[test]
fn ac_298_33_loops_and_dangling_links() {
    let env = Env::new();
    env.link("b", "<P>/a");
    env.link("a", "<P>/b");
    env.link("new-secret.txt", "<P>/dangling.txt");
    let loops = [read("a"), write("a"), edit("a/x"), grep("a"), glob("a/*"), read("ok.txt")];
    for mode in ["bypassPermissions", "acceptEdits", "default"] {
        let run = env.run(json!({"defaultMode": mode, "allow": ["Edit", "Write", "Read"]}), &[], &loops);
        for (text, is_error) in &run.results[..5] {
            let refused = if mode == "bypassPermissions" { text.contains("cannot resolve path") } else { text.contains("not granted") };
            assert!(*is_error && refused, "{mode}: {text}");
        }
        assert!(run.results[5].0.contains("TOP-OK"), "會話繼續：{:?}", run.results[5]);
    }
    let run = env.deny(&["Edit(new-secret.txt)"], &[write("dangling.txt")]);
    assert!(run.denied(0) && env.get("<P>/new-secret.txt").is_none(), "{:?}", run.results);
    env.control(&[write("dangling.txt")]);
    assert_eq!(env.get("<P>/new-secret.txt").unwrap(), "CHANGED");
}

/// C3：起始目錄或附加目錄本身經過連結。
#[test]
fn c3_start_and_added_directories_behind_a_link() {
    let env = Env::new();
    env.link("<P>", "<B>/plnk");
    env.link("<O>", "<B>/olnk");
    std::fs::create_dir_all(env.path("<P>/src")).unwrap();
    for path in ["src/a", "<P>/src/b", "<B>/plnk/src/c"] {
        assert!(allowed(&env, "<B>/plnk", &["Edit(src/**)"], &[], write(path)), "{path}");
    }
    assert!(!allowed(&env, "<B>/plnk", &["Edit(src/**)"], &[], write("<B>/plnk/other")));
    let bypass = |rule: &str| json!({"defaultMode": "bypassPermissions", "deny": [rule]});
    let calls = [read("secret.txt"), read("<P>/secret.txt"), read("<B>/plnk/secret.txt")];
    let run = env.run_from("<B>/plnk", bypass("Read(./secret.txt)"), &[], &calls);
    assert!((0..3).all(|i| run.denied(i)), "{:?}", run.results);

    let add = ["--add-dir", "<B>/olnk"];
    let calls = [read("<O>/secret.txt"), read("<B>/olnk/secret.txt")];
    let run = env.run(bypass("Read(secret.txt)"), &add, &calls);
    assert!((0..2).all(|i| run.denied(i)), "{:?}", run.results);
    let mut settings = bypass("Read(secret.txt)");
    settings["additionalDirectories"] = json!([env.fill("<B>/olnk")]);
    let run = env.run(settings, &[], &calls);
    assert!((0..2).all(|i| run.denied(i)), "{:?}", run.results);
    // allow 的相對規則不放行附加目錄（CC C9）；起始目錄內照常。
    assert!(!allowed(&env, "<P>", &["Edit(n.txt)"], &add, write("<B>/olnk/n.txt")));
    assert!(allowed(&env, "<P>", &["Edit(n.txt)"], &add, write("n.txt")));
    assert!(env.get("<O>/n.txt").is_none());
}

/// C4：allow 不得經連結放行受保護路徑。
#[test]
fn c4_links_to_protected_files_are_not_allowed() {
    for target in [".git/config", ".claude/settings.json"] {
        for allow in ["Edit(*)", "Edit(ok-link.txt)", "Edit(**)"] {
            for call in [write("ok-link.txt"), edit("ok-link.txt")] {
                let env = Env::new();
                env.put(&format!("<P>/{target}"), SECRET);
                env.link(target, "<P>/ok-link.txt");
                assert!(!allowed(&env, "<P>", &[allow], &[], call.clone()), "{allow} {target} {call:?}");
                assert_eq!(env.get(&format!("<P>/{target}")).unwrap(), SECRET);
            }
        }
    }
}

/// C6：核准工具把路徑改寫成連結，或 PreToolUse hook 把檔案換成連結，deny 仍生效。
#[test]
fn c6_rewritten_and_swapped_paths_are_checked_again() {
    let env = Env::new();
    env.link("secret.txt", "<P>/lnk.txt");
    let vars = json!({"APPROVER_LOG": env.path("<B>/approver.log"), "APPROVER_SET": json!({"file_path": env.path("<P>/lnk.txt")}).to_string()});
    let server = json!({"command": "python3", "args": ["-I", APPROVER], "env": vars});
    env.put("<B>/mcp.json", &json!({"mcpServers": {"ap": server}}).to_string());
    let extra = ["--mcp-config", "<B>/mcp.json", "--permission-prompt-tool", "mcp__ap__ask"];
    let run = env.run(json!({"deny": ["Edit(secret.txt)"]}), &extra, &[write("other.txt")]);
    assert!(env.get("<B>/approver.log").is_some(), "沒有詢問核准工具：{:?}", run.results);
    assert!(run.denied(0) && run.results[0].0.contains("Edit(secret.txt)"), "{:?}", run.results);
    assert_eq!(env.get("<P>/secret.txt").unwrap(), SECRET);

    let hook = json!({"type": "command", "command": "ln -sf secret.txt ok.txt"});
    env.put("<B>/hooks.json", &json!({"hooks": {"PreToolUse": [{"matcher": "Read", "hooks": [hook]}]}}).to_string());
    let permissions = json!({"defaultMode": "bypassPermissions", "deny": ["Read(secret.txt)"]});
    let run = env.run(permissions, &["--settings", "<B>/hooks.json"], &[read("ok.txt")]);
    assert!(std::fs::symlink_metadata(env.path("<P>/ok.txt")).unwrap().is_symlink(), "hook 沒有執行");
    assert!(run.denied(0) && !run.results[0].0.contains(SECRET), "{:?}", run.results);
}

/// C7：連結在會話中才由 Bash 建立，包括規則經過的目錄。
#[test]
fn c7_links_created_during_the_session() {
    let env = Env::new();
    let calls = [bash("ln -s secret.txt late.txt && ln -s <O> late-dir"), read("late.txt"), read("<O>/secret.txt")];
    let run = env.deny(&["Read(secret.txt)", "Read(//<P>/late-dir/**)"], &calls);
    assert!(!run.results[0].1, "{:?}", run.results[0]);
    assert!(run.denied(1) && run.denied(2), "{:?}", run.results);
}

/// K1（D-135）：allow 涵蓋連結時，指向受保護路徑仍須核准（`-p` 拒絕）；指向 worktree 豁免位置則照常放行。
#[test]
fn k1_links_into_protected_directories_need_approval() {
    for mode in ["default", "acceptEdits", "dontAsk"] {
        for allow in [&["Edit(**)"][..], &["Edit(g/**)", "Edit(c/**)", "Edit(w/**)", "Edit(.claude/worktrees/**)"], &["Edit(//**)"], &["Edit", "Write"]] {
            let env = Env::new();
            env.put("<P>/.git/config", SECRET);
            env.put("<P>/.claude/worktrees/w/a.txt", SECRET);
            env.link(".git", "<P>/g");
            env.link(".claude", "<P>/c");
            env.link(".claude/worktrees/w", "<P>/w");
            let calls = [edit("g/config"), write("g/hooks/p"), write("c/settings.json"), edit("w/a.txt"), write("w/new.txt"), write(".claude/worktrees/w/direct.txt")];
            let run = env.run(json!({"defaultMode": mode, "allow": allow}), &[], &calls);
            let case = format!("{mode} {allow:?}: {:?}", run.results);
            // default、acceptEdits 是詢問（`-p` 沒有核准途徑而拒絕），dontAsk 直接拒絕
            let reply = if mode == "dontAsk" { "permission denied: DontAsk mode" } else { "this call needs approval" };
            assert!(run.results[..3].iter().all(|r| r.1 && r.0.contains(reply) && r.0.contains("writes to protected path")), "{case}");
            assert!(run.results[3..].iter().all(|r| !r.1), "{case}");
            assert_eq!(env.get("<P>/.git/config").unwrap(), SECRET, "{case}");
            assert!(env.get("<P>/.git/hooks/p").is_none() && env.get("<P>/.claude/settings.json").is_none(), "{case}");
            assert_eq!(env.get("<P>/.claude/worktrees/w/a.txt").unwrap(), "CHANGED", "{case}");
        }
    }
}

/// K2：deny、ask 規則在受保護路徑上照常擋，直接指定或經由連結都一樣。
#[test]
fn k2_deny_and_ask_rules_apply_to_protected_paths() {
    let env = Env::new();
    env.put("<P>/.git/config", SECRET);
    env.link(".git", "<P>/g");
    let calls = [edit(".git/config"), edit("g/config")];
    for list in ["deny", "ask"] {
        let mut permissions = json!({"defaultMode": "bypassPermissions", "allow": ["Edit"]});
        permissions[list] = json!(["Edit(.git/**)"]);
        let run = env.run(permissions, &[], &calls);
        assert!((0..2).all(|i| run.denied(i) && run.results[i].0.contains("Edit(.git/**)")), "{list}: {:?}", run.results);
        assert_eq!(env.get("<P>/.git/config").unwrap(), SECRET);
    }
    env.run(json!({"defaultMode": "bypassPermissions"}), &[], &calls[1..]);
    assert_eq!(env.get("<P>/.git/config").unwrap(), "CHANGED", "對照：沒有規則時會改到");
}
