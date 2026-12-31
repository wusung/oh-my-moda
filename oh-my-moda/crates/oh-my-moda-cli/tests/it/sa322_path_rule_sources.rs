//! SA-322／REQ-298 階段 C（FR-298-08、09、12）：單一斜線的起點、`!` 例外、疑似絕對路徑。
#![cfg(unix)]

use crate::d148_support::*;
use serde_json::{json, Value};

const PROJECT: &str = "<P>/.claude/settings.json";
const LOCAL: &str = "<P>/.claude/settings.local.json";
const USER: &str = "<H>/.ommd/settings.json";
const USER_CLAUDE: &str = "<H>/.claude/settings.json";
const MANAGED: &str = "<B>/managed/settings.json";
const CUSTOM: &str = "<B>/conf/settings.json";

fn bypass() -> Value {
    json!({"defaultMode": "bypassPermissions"})
}

/// 把 `rules` 寫進 `file` 的 `list`；使用者層的主要設定檔由執行時寫入，改為傳回要合併的權限。
fn layer(env: &Env, file: &str, list: &str, rules: &[&str]) -> Value {
    let mut permissions = bypass();
    if file == USER {
        permissions[list] = json!(rules);
    } else {
        let rules: Vec<String> = rules.iter().map(|r| env.rule(r)).collect();
        env.put(file, &json!({ "permissions": { list: rules } }).to_string());
    }
    permissions
}

/// 測試用的名稱在根目錄不存在，否則「沒有警告」與「不擋」的預期不成立。
fn assert_absent_from_root(names: &[&str]) {
    names.iter().for_each(|n| assert!(!std::path::Path::new(n).exists(), "執行環境已有 {n}"));
}

fn denied(run: &Run) -> Vec<bool> {
    (0..run.results.len()).map(|i| run.denied(i)).collect()
}

fn no_notes(run: &Run, rule: &str) {
    assert_eq!(run.warnings(rule), 0, "{rule}: {}", run.stderr);
    assert!(!run.stderr.contains("尚不支援"), "{}", run.stderr);
    let hinted = run.results.iter().any(|(text, is_error)| *is_error && text.contains("請改用"));
    assert!(!hinted, "拒絕訊息不附改寫建議：{:?}", run.results);
}

/// AC-298-40：同一條規則放在各來源，只擋該來源起點下的檔。
#[test]
fn ac_298_40_start_depends_on_the_source() {
    assert_absent_from_root(&["/secret.txt"]);
    let files = [
        "<P>/secret.txt", "<P>/sub/secret.txt", "<O>/secret.txt", "<B>/managed/secret.txt",
        "<B>/conf/secret.txt", "<H>/.ommd/secret.txt", "<H>/.claude/secret.txt",
    ];
    let calls = files.map(read);
    let rule = "Read(/secret.txt)";
    for (file, flags, only) in [
        (Some(PROJECT), vec![], 0),
        (Some(LOCAL), vec![], 0),
        (Some(MANAGED), vec![], 0),
        (None, vec!["--disallowed-tools", rule], 0),
        (Some(CUSTOM), vec!["--settings", CUSTOM], 4),
        (Some(USER), vec![], 5),
        (Some(USER_CLAUDE), vec![], 6),
    ] {
        let env = Env::new();
        files.iter().for_each(|f| env.put(f, SECRET));
        env.control(&calls);
        let permissions = file.map_or_else(bypass, |f| layer(&env, f, "deny", &[rule]));
        let args = [flags, vec!["--add-dir", "<O>"]].concat();
        let run = env.run(permissions, &args, &calls);
        let want: Vec<bool> = (0..files.len()).map(|i| i == only).collect();
        assert_eq!(denied(&run), want, "{file:?}: {:?}", run.results);
        no_notes(&run, rule);
    }
}

#[test]
fn ac_298_40_only_below_the_start() {
    assert_absent_from_root(&["/src"]);
    let env = Env::new();
    for f in ["<P>/src/a.txt", "<P>/sub/src/a.txt"] {
        env.put(f, SECRET);
    }
    let calls = [read("src/a.txt"), read("<P>/src/a.txt"), read("sub/src/a.txt"), read("ok.txt"), read("<O>/secret.txt")];
    env.control(&calls);
    for (rule, want) in [("Read(/src/**)", [true, true, false, false, false]), ("Read(/**)", [true, true, true, true, false])] {
        let run = env.run(layer(&env, PROJECT, "deny", &[rule]), &[], &calls);
        assert_eq!(denied(&run), want, "{rule}: {:?}", run.results);
        no_notes(&run, rule);
    }
}

/// 以 default 模式執行寫入，回傳各呼叫是否放行。
fn writes(env: &Env, permissions: Value, paths: &[&str]) -> (Vec<bool>, Run) {
    let mut permissions = permissions;
    permissions["defaultMode"] = json!("default");
    let calls: Vec<_> = paths.iter().map(|p| write(p)).collect();
    let run = env.run(permissions, &[], &calls);
    (run.results.iter().map(|r| !r.1).collect(), run)
}

/// AC-298-41：allow 的起點。
#[test]
fn ac_298_41_allow_depends_on_the_source() {
    assert_absent_from_root(&["/src"]);
    let rule = "Edit(/src/**)";
    for (file, want) in [(PROJECT, [true, false]), (USER, [false, false])] {
        let env = Env::new();
        let (allowed, run) = writes(&env, layer(&env, file, "allow", &[rule]), &["src/n.txt", "sub/src/n.txt"]);
        assert_eq!(allowed, want, "{file}: {:?}", run.results);
        assert_eq!([env.get("<P>/src/n.txt"), env.get("<P>/sub/src/n.txt")].map(|f| f.is_some()), want, "{file}");
        no_notes(&run, rule);
    }
    let env = Env::new();
    let (allowed, run) = writes(&env, layer(&env, PROJECT, "allow", &["Edit(/<P>/**)"]), &["<P>/a.txt"]);
    assert_eq!(allowed, [false], "{:?}", run.results);
    assert_eq!(run.warnings(&env.rule("Edit(/<P>/**)")), 1, "{}", run.stderr);
    let better = env.rule("Edit(//<P>/**)");
    assert!(run.stderr.contains(&better), "{}", run.stderr);
    let (allowed, run) = writes(&env, layer(&env, PROJECT, "allow", &["Edit(//<P>/**)"]), &["<P>/a.txt"]);
    assert_eq!(allowed, [true], "{:?}", run.results);
    no_notes(&run, &better);
}

/// 未受信任的專案寫了與使用者層相同的 allow：專案的起點不生效。
#[test]
fn an_untrusted_project_does_not_add_its_start() {
    let rule = "Edit(/src/**)";
    for trusted in [true, false] {
        let mut env = Env::new();
        env.untrusted = !trusted;
        layer(&env, PROJECT, "allow", &[rule]);
        let (allowed, run) = writes(&env, json!({ "allow": [rule] }), &["src/n.txt"]);
        assert_eq!(allowed, [trusted], "{:?}", run.results);
    }
}

/// AC-298-42：`!` 只排除同一個檔案中排在前面的相對規則。
#[test]
fn ac_298_42_exceptions() {
    assert_absent_from_root(&["/src"]);
    let env = Env::new();
    for f in ["<P>/src/ok.txt", "<P>/secrets/public/a.txt"] {
        env.put(f, "TOP-OPEN");
    }
    let calls = [read("ok.txt"), read("secret.txt"), read("sub/a.txt"), read("src/ok.txt"), read("secrets/public/a.txt")];
    env.control(&calls);
    let all = [true; 5];
    for (rules, want) in [
        (&["Read(*.txt)", "Read(!ok.txt)"][..], [false, true, true, false, true]),
        (&["Read(!ok.txt)", "Read(*.txt)"], all),
        (&["Read(secrets/**)", "Read(!secrets/public/**)"], [false, false, false, false, true]),
        (&["Read(/src/*.txt)", "Read(!ok.txt)"], [false, false, false, true, false]),
        (&["Read(/src/*.txt)", "Read(!src/ok.txt)"], [false, false, false, true, false]),
        (&["Read(/src/*.txt)", "Read(!/src/ok.txt)"], [false, false, false, true, false]),
        (&["Read(*.txt)", "Read(!/src/ok.txt)"], [true, true, true, false, true]),
    ] {
        for list in ["deny", "ask"] {
            let run = env.run(layer(&env, PROJECT, list, rules), &[], &calls);
            assert_eq!(denied(&run), want, "{list} {rules:?}: {:?}", run.results);
            rules.iter().for_each(|r| no_notes(&run, r));
        }
    }
    // `!/…` 放在使用者層，起點仍是啟動目錄；`!` 放在另一個設定檔則無效
    let env = Env::new();
    env.put("<P>/src/ok.txt", "TOP-OPEN");
    let run = env.run(layer(&env, USER, "deny", &["Read(*.txt)", "Read(!/src/ok.txt)"]), &[], &calls[..4]);
    assert_eq!(denied(&run), [true, true, true, false], "{:?}", run.results);
    layer(&env, PROJECT, "deny", &["Read(!ok.txt)"]);
    let run = env.run(layer(&env, USER, "deny", &["Read(*.txt)"]), &[], &calls[..4]);
    assert_eq!(denied(&run), [true; 4], "{:?}", run.results);
    no_notes(&run, "Read(!ok.txt)");
}

#[test]
fn ac_298_42_exceptions_in_the_allow_list() {
    let env = Env::new();
    let (allowed, run) = writes(&env, layer(&env, PROJECT, "allow", &["Edit(*.txt)", "Edit(!x.txt)"]), &["x.txt", "y.txt"]);
    assert_eq!(allowed, [false, true], "{:?}", run.results);
    no_notes(&run, "Edit(!x.txt)");
    let (allowed, _) = writes(&env, layer(&env, PROJECT, "allow", &["Edit(*.txt)"]), &["x.txt"]);
    assert_eq!(allowed, [true], "對照：沒有例外時放行");
}

/// Bash 與搜尋使用同一套例外。
#[test]
fn exceptions_apply_to_bash_and_search() {
    let env = Env::new();
    let bash = |command: &str| ("bash", json!({ "command": command }));
    let calls = [bash("cat ok.txt"), bash("cat secret.txt"), grep("."), glob("*.txt")];
    env.control(&calls);
    let run = env.run(layer(&env, PROJECT, "deny", &["Read(*.txt)", "Read(!ok.txt)"]), &[], &calls);
    assert_eq!(denied(&run), [false, true, false, false], "{:?}", run.results);
    for i in [0, 2] {
        assert!(run.results[i].0.contains("TOP-OK") && !run.results[i].0.contains(SECRET), "{:?}", run.results[i]);
    }
    assert!(run.results[3].0.contains("ok.txt") && !run.results[3].0.contains("secret.txt"), "{:?}", run.results[3]);
}

/// AC-298-43：疑似絕對路徑的 deny、ask 照舊擋下，並警告。
#[test]
fn ac_298_43_suspected_absolute_paths() {
    let env = Env::new();
    env.put("<O>/sub/a.txt", SECRET);
    let calls = [read("<O>/secret.txt"), read("<O>/sub/a.txt")];
    env.control(&calls);
    for list in ["deny", "ask"] {
        for (rule, want) in [("Read(/<O>/secret.txt)", [true, false]), ("Read(/<O>/*.txt)", [true, true])] {
            let run = env.run(layer(&env, PROJECT, list, &[rule]), &[], &calls);
            assert_eq!(denied(&run), want, "{list} {rule}: {:?}", run.results);
            let rule = env.rule(rule);
            let hint = rule.replacen('/', "//", 1);
            assert!(run.results[0].0.contains(&hint), "{:?}", run.results[0]);
            assert_eq!(run.warnings(&rule), 1, "{}", run.stderr);
            let line = run.stderr.lines().find(|l| l.contains(&format!("'{rule}'"))).unwrap();
            let start = format!("以 {} 為起點", env.fill("<P>"));
            assert!(line.contains(&hint) && line.contains(&start) && line.contains(&env.fill(PROJECT)), "{line}");
        }
        let run = env.run(layer(&env, PROJECT, list, &["Read(//<O>/secret.txt)"]), &[], &calls);
        assert_eq!(denied(&run), [true, false], "{:?}", run.results);
        no_notes(&run, &env.rule("Read(//<O>/secret.txt)"));
        let run = env.run(layer(&env, PROJECT, list, &["Read(/<O>/*.txt)", "Read(!secret.txt)"]), &[], &calls);
        assert!(run.denied(0), "例外不能排除舊比對：{:?}", run.results);
    }
}

/// AC-298-43：專案內有同名目錄。managed 與命令列兩邊都擋；專案層、local 層只擋專案內的。
/// 會話中新增的 deny、ask：ommd 的 `/permissions` 只寫設定檔，下次啟動才生效，因此不適用。
#[test]
fn ac_298_43_same_directory_inside_the_project() {
    let rule = "Read(/<O>/**)";
    for (file, list, both) in [
        (Some(MANAGED), "deny", true),
        (Some(MANAGED), "ask", true),
        (None, "deny", true),
        (Some(PROJECT), "deny", false),
        (Some(LOCAL), "deny", false),
    ] {
        let env = Env::new();
        env.put("<P><O>/secret.txt", SECRET);
        let calls = [read("<O>/secret.txt"), read("<P><O>/secret.txt")];
        env.control(&calls);
        let permissions = file.map_or_else(bypass, |f| layer(&env, f, list, &[rule]));
        let rule = env.rule(rule);
        let flags = ["--disallowed-tools", rule.as_str()];
        let run = env.run(permissions, if file.is_none() { &flags } else { &[] }, &calls);
        assert_eq!(denied(&run), [both, true], "{file:?} {list}: {:?}", run.results);
        assert_eq!(run.warnings(&rule), usize::from(both), "{file:?} {list}: {}", run.stderr);
    }
}

/// AC-298-43：專案內的同名路徑比系統多一層，之後系統上才建立該檔。
#[test]
fn ac_298_43_deeper_path_inside_the_project() {
    let env = Env::new();
    env.put("<P><O>/new/x.txt", SECRET);
    let rule = "Read(/<O>/new/x.txt)";
    let run = env.run(layer(&env, MANAGED, "deny", &[rule]), &[], &[read("<P><O>/new/x.txt")]);
    assert!(run.denied(0), "{:?}", run.results);
    assert_eq!(run.warnings(&env.rule(rule)), 1, "{}", run.stderr);
    env.put("<O>/new/x.txt", SECRET);
    let run = env.run(bypass(), &[], &[read("<O>/new/x.txt"), read("<O>/secret.txt")]);
    assert_eq!(denied(&run), [true, false], "{:?}", run.results);
}
