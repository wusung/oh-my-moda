//! 只列出與判定檔案，不執行任何命令。

use std::os::unix::fs::symlink;
use std::time::Instant;

use tempfile::TempDir;

use super::*;
use crate::path_rules::{AccessKind, FileAccess};

/// `home/p`（cwd）內有 `secret.txt`、`ok.txt`、`sub/`、`secrets/k.txt`，以及連結 `dlnk → ../o`。
struct Fx {
    _tmp: TempDir,
    base: PathBuf,
}

impl Fx {
    fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-sa323-").tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for d in ["home/p/sub", "home/p/secrets", "home/o/in"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        for f in ["home/p/secret.txt", "home/p/ok.txt", "home/p/secrets/k.txt", "home/o/a"] {
            std::fs::write(base.join(f), "x").unwrap();
        }
        symlink("../o", base.join("home/p/dlnk")).unwrap();
        Fx { _tmp: tmp, base }
    }

    /// 存取清單：`R:`／`W:`／`RW:`（適用 `Read`、`Edit`、兩者）加上相對 cwd 的路徑；cwd 以外為絕對路徑（`@` 為測試目錄）。
    fn list(&self, command: &str) -> Vec<String> {
        let (cwd, home) = (self.base.join("home/p"), self.base.join("home"));
        let show = |f: CommandFile| {
            let usage = match f.usage {
                CommandUse::Read => "R",
                CommandUse::Write => "W",
                CommandUse::Both => "RW",
            };
            let path = f.path.strip_prefix(&cwd).map_or_else(|_| f.path.display().to_string(), |p| p.display().to_string());
            format!("{usage}:{}", path.replace(self.base.to_str().unwrap(), "@"))
        };
        files(Default::default(), &command.replace('@', self.base.to_str().unwrap()), &cwd, Some(&home)).into_iter().map(show).collect()
    }

    fn expect(&self, cases: &[(&str, &[&str])]) {
        for (command, want) in cases {
            assert_eq!(self.list(command), *want, "{command}");
        }
    }

    fn judge(&self, deny: &[&str], ask: &[&str], command: &str) -> Option<Restriction> {
        let list = |rules: &[&str]| rules.iter().map(|r| r.to_string()).collect();
        let permissions = PermissionsSettings { deny: list(deny), ask: list(ask), allow: vec!["Read(**)".into()], ..Default::default() };
        let (cwd, home) = (self.base.join("home/p"), self.base.join("home"));
        let roots = Roots { start: cwd.clone(), home: Some(home.clone()), ..Default::default() };
        restriction(&permissions, Default::default(), command, &cwd, Some(&home), || roots)
    }
}

/// D-225 修正輪 4：先存放、之後才執行的命令也受檔案規則限制。
#[test]
fn commands_run_later() {
    let fx = Fx::new();
    for command in [
        "eval 'cat secret.txt'", "x='a[`cat secret.txt`]'; ((x))", "x=$(cat <<'E'\ncat secret.txt\nE\n); eval \"$x\"", "bash <<'E'\ncat secret.txt\nE",
        "cd sub; trap 'cat ../secret.txt' EXIT",
    ] {
        let found = fx.judge(&["Read(secret.txt)"], &[], command);
        assert!(matches!(found, Some(Restriction { decision: RuleDecision::Deny(_), .. })), "{command:?} {found:?}");
    }
    for command in ["echo 'cat secret.txt'", "x='cat secret.txt'; echo \"$x\"", "eval 'cat ok.txt'"] {
        assert_eq!(fx.judge(&["Read(secret.txt)"], &[], command), None, "{command:?}");
    }
}

#[test]
fn reading_commands() {
    Fx::new().expect(&[
        ("awk -F : -v x=1 '{print}' a b", &["R:a", "R:b"]),
        ("awk -f prog a", &["R:prog", "R:a"]),
        ("base64 -w 0 a", &["R:a"]),
        ("cat -n a - b", &["R:a", "R:b"]),
        ("cut -d , -f 1 a", &["R:a"]),
        ("diff -u a b", &["R:a", "R:b"]),
        ("grep pat a", &["R:a"]),
        ("grep -e pat a", &["R:a"]),
        ("grep -A 2 --include '*.c' -f list a", &["R:list", "R:a"]),
        ("grep -r pat", &["R:"]),
        ("grep pat", &[]),
        ("head -n 5 a", &["R:a"]),
        ("head -5 a", &["R:a"]),
        ("ls", &["R:"]),
        ("ls -la sub", &["R:sub"]),
        ("rg -t rust pat a", &["R:a"]),
        ("sed -n p a", &["R:a"]),
        ("sed -n -e p -f prog a", &["R:prog", "R:a"]),
        ("tail -c 5 a", &["R:a"]),
        ("wc -l a", &["R:a"]),
        ("cat < a", &["R:a"]),
        ("while read x; do :; done < a", &["R:a"]),
        ("echo $(<a)", &["R:a"]),
        ("timeout -k 1 5 sudo env X=1 cat a", &["R:a"]),
        ("env -C sub cat a", &["R:sub/a"]),
        ("/usr/bin/cat a", &["R:a"]),
    ]);
}

#[test]
fn writing_commands() {
    Fx::new().expect(&[
        ("echo x > a", &["W:a"]),
        ("echo x >> a 2>&1", &["W:a"]),
        ("cmd &> a", &["W:a"]),
        ("cmd <> a", &["R:a", "W:a"]),
        ("tee -a a b", &["W:a", "W:b"]),
        ("sed -i.bak s/a/b/ a", &["RW:a"]),
        ("sed -i -f prog a", &["R:prog", "RW:a"]),
        ("cp a b", &["RW:a", "W:b"]),
        ("cp a sub", &["RW:a", "W:sub", "W:sub/a"]),
        ("cp -t sub a x/b", &["RW:a", "RW:x/b", "W:sub", "W:sub/a", "W:sub/b"]),
        ("mv a b", &["RW:a", "W:b"]),
        ("ln a b", &["R:a", "W:b"]),
        ("ln -sf a b", &[]),
        ("ln --symbolic a b", &[]),
        ("touch -d now a", &["W:a"]),
        ("rm -rf -- a -b", &["W:a", "W:-b"]),
        ("mkdir -p a", &["W:a"]),
        ("rmdir a", &["W:a"]),
        ("xxd a b", &["R:a", "W:b"]),
        ("sort -o a a", &["W:a", "R:a"]),
        ("cat a > a", &["W:a", "R:a"]),
        ("sort -k 2 -o out a", &["W:out", "R:a"]),
        ("uniq a b", &["R:a", "W:b"]),
        ("cmd > /dev/null 2> /dev/stderr < /dev/stdin", &[]),
    ]);
}

/// 只有能確定的路徑列入；其他部分無法得知時不影響它們（C41）。
#[test]
fn unknown_parts_are_skipped_and_the_rest_is_kept() {
    Fx::new().expect(&[
        ("cat \"$X\" s*.txt a", &["R:a"]),
        ("$CMD a; cat b", &["R:b"]),
        ("cat a; echo 'unterminated", &["R:a"]),
        ("cd \"$X\" && cat a /b", &["R:/b"]),
        ("cd \"$X\"; cat a", &["R:a"]),
        ("F=a; cat \"$F\" ~/b $HOME/c {d,e}", &["R:a", "R:@/home/b", "R:@/home/c", "R:e", "R:d"]),
        ("python3 -c 'open(\"a\")'; truncate -s0 a; echo a; git log -- a", &[]),
    ]);
}

#[test]
fn directories_after_cd() {
    let fx = Fx::new();
    fx.expect(&[
        ("cd sub && cat ../a", &["R:a"]),
        ("(cd secrets; cat k.txt); cat b", &["R:secrets/k.txt", "R:b"]),
        ("cd missing; cat a", &["R:missing/a", "R:a"]),
        ("cat a | (cd sub; tee b)", &["R:a", "W:sub/b"]),
        // 規則可能寫連結路徑或實際位置，`..` 的兩種結果都列出
        ("cd dlnk && cat a", &["R:dlnk/a"]),
        ("cat dlnk/../a", &["R:a", "R:@/home/a"]),
    ]);
    let many = "cd a; cd b; cd c; cd d; cd e; cd f; cat x /y";
    assert_eq!(fx.list(many), ["R:/y"], "超過候選目錄上限時，絕對路徑仍要判定");
}

#[test]
fn deny_wins_over_ask_and_the_first_file_is_reported() {
    let fx = Fx::new();
    let hit = fx.judge(&["Read(secret.txt)"], &["Read(ok.txt)"], "cat ok.txt secrets/k.txt secret.txt").unwrap();
    assert_eq!(hit.decision, RuleDecision::Deny("Read(secret.txt)".into()));
    assert_eq!(hit.path, fx.base.join("home/p/secret.txt"));
    let hit = fx.judge(&["Edit(secret.txt)"], &["Read(ok.txt)"], "cat ok.txt secret.txt").unwrap();
    assert_eq!(hit.decision, RuleDecision::Ask("Read(ok.txt)".into()));
    // 任一個可能的目錄命中就算；一定會成功的 `cd` 只看新目錄
    assert!(fx.judge(&["Read(//**/p/secret.txt)"], &[], "cd missing; cat secret.txt").is_some());
    assert!(fx.judge(&["Read(//**/p/secret.txt)"], &[], "cd sub; cat secret.txt").is_none());
    // 只比對文字的規則
    assert!(fx.judge(&["Read(../o/a)"], &[], "cat ../o/a").is_some());
    // 只寫工具名、CC 不比對路徑的寫法與 Bash 規則都不適用檔案
    for rule in ["Read", "Edit", "Read(*)", "Write(secret.txt)", "Bash(secret.txt)", "Grep(secret.txt)"] {
        assert!(fx.judge(&[rule], &[rule], "cat secret.txt; rm secret.txt").is_none(), "{rule}");
    }
}

/// D-223：每種用途只受對應的規則限制，deny 與 ask 相同；檔案工具的 deny `Read` 仍擋寫入。
#[test]
fn each_use_obeys_only_its_rules() {
    let fx = Fx::new();
    let table = [
        ("echo x > secret.txt", false, true),
        ("cp secret.txt b", true, true),
        ("cat secret.txt", true, false),
        ("ln secret.txt b", true, false),
        ("ln ok.txt secret.txt", false, true),
        ("ln -s secret.txt b; ln -s ok.txt secret.txt", false, false),
        // 分別讀與寫同一個檔案：兩種規則都適用
        ("sort -o secret.txt secret.txt", true, true),
        ("cmd <> secret.txt", true, true),
    ];
    for (command, read, edit) in table {
        for (rule, hit) in [("Read(secret.txt)", read), ("Edit(secret.txt)", edit)] {
            let deny = hit.then(|| RuleDecision::Deny(rule.into()));
            assert_eq!(fx.judge(&[rule], &[], command).map(|r| r.decision), deny, "deny {rule} {command}");
            let ask = hit.then(|| RuleDecision::Ask(rule.into()));
            assert_eq!(fx.judge(&[], &[rule], command).map(|r| r.decision), ask, "ask {rule} {command}");
        }
    }
    let permissions = PermissionsSettings { deny: vec!["Read(secret.txt)".into()], ..Default::default() };
    let path = fx.base.join("home/p/secret.txt");
    let roots = Roots { start: fx.base.join("home/p"), ..Default::default() };
    let access = FileAccess { kind: AccessKind::Write, raw: "secret.txt", path: &path };
    for tool in ["Write", "Edit"] {
        assert_eq!(crate::path_rules::evaluate(&permissions, tool, &access, &roots), RuleDecision::Deny("Read(secret.txt)".into()));
    }
}

/// 一次判定多個檔案的結果與逐檔呼叫 `path_rules::evaluate` 相同，包括經過連結的規則。
#[test]
fn restrictions_agree_with_evaluate() {
    let fx = Fx::new();
    let base = fx.base.display().to_string();
    let rules = [
        "Read(secret.txt)", "Read(secrets/**)", "Read(dlnk/**)", "Read(//@/home/p/dlnk/**)", "Read(~/o/**)", "Read(~/p/dlnk/a)",
        "Edit(//@/home/o/a)", "Edit(*.txt)", "Read(/@/home/o/a)", "Read(../o/a)", "Read(//**/k.txt)", "Edit(sub/)",
    ];
    let home = fx.base.join("home");
    let roots = Roots { start: home.join("p"), home: Some(home.clone()), ..Default::default() };
    for rule in rules.map(|r| r.replace("/@", &base)) {
        for in_deny in [true, false] {
            let (deny, ask) = if in_deny { (vec![rule.clone()], vec![]) } else { (vec![], vec![rule.clone()]) };
            let permissions = PermissionsSettings { deny, ask, ..Default::default() };
            let together = Restrictions::new(&permissions, || roots.clone()).unwrap();
            for raw in ["p/secret.txt", "p/ok.txt", "p/secrets/k.txt", "p/secrets", "p/dlnk/a", "p/dlnk", "o/a", "p/sub/x"] {
                for (kind, tool) in [(AccessKind::Read, "Read"), (AccessKind::Write, "Edit")] {
                    let path = home.join(raw);
                    let access = FileAccess { kind, raw, path: &path };
                    let single = crate::path_rules::evaluate(&permissions, tool, &access, &roots);
                    assert_eq!(together.evaluate(tool, &access), single, "{rule} {kind:?} {raw}");
                }
            }
        }
    }
}

/// NFR-298-03 的量測：`cargo test --release -p oh-my-moda-config --lib bash_files -- --ignored --nocapture`。
#[test]
#[ignore = "效能量測，以 release 版手動執行"]
fn measure_one_decision() {
    let fx = Fx::new();
    let command = (0..10).map(|i| format!("cat sub/f{i}.txt")).collect::<Vec<_>>().join(" && ");
    let kinds = [("相對", "Read(no{}/x/**)"), ("絕對", "Read(//srv/no{}/**)"), ("家目錄", "Read(~/no{}/**)")];
    let rules = |pattern: &str| (0..100).map(|i| pattern.replace("{}", &i.to_string())).collect::<Vec<_>>();
    let mixed = (0..100).map(|i| kinds[i % 3].1.replace("{}", &i.to_string())).collect();
    let bash = rules("Bash(no{} *)");
    let cases = kinds.iter().map(|(name, p)| (*name, rules(p))).chain([("混合", mixed), ("只有 Bash 規則", bash)]);
    for (name, rules) in cases {
        let rules: Vec<&str> = rules.iter().map(String::as_str).collect();
        let mut times: Vec<_> = (0..500)
            .map(|_| {
                let start = Instant::now();
                assert!(fx.judge(&rules, &[], &command).is_none());
                start.elapsed()
            })
            .collect();
        times.sort();
        println!("{name}：中位數 {:?}，p95 {:?}", times[250], times[475]);
    }
}

/// D-194：`-c` 腳本內的檔案也適用 `Read`、`Edit` 規則。
#[test]
fn files_inside_inline_scripts() {
    let fx = Fx::new();
    fx.expect(&[
        ("sh -c 'cat secret.txt'", &["R:secret.txt"]),
        ("bash -c 'cd sub && cat ../secret.txt > out'", &["W:sub/out", "R:secret.txt"]),
        ("sh -c 'cat \"$1\"' _ secret.txt", &["R:secret.txt"]),
        ("find . -exec sh -c 'rm secret.txt' \\;", &["W:secret.txt"]),
    ]);
    let denied = |r: Option<Restriction>| matches!(r, Some(Restriction { decision: RuleDecision::Deny(_), .. }));
    let asked = |r: Option<Restriction>| matches!(r, Some(Restriction { decision: RuleDecision::Ask(_), .. }));
    assert!(denied(fx.judge(&["Read(secret.txt)"], &[], "sh -c 'cat secret.txt'")));
    assert!(denied(fx.judge(&["Edit(secret.txt)"], &[], "bash -c 'echo x > secret.txt'")));
    assert!(asked(fx.judge(&[], &["Read(secret.txt)"], "sh -c 'cat secret.txt'")));
    assert!(asked(fx.judge(&[], &["Edit(secret.txt)"], "sh -c \"sh -c 'rm secret.txt'\"")));
    assert_eq!(fx.judge(&["Read(secret.txt)", "Edit(secret.txt)"], &[], "sh -c 'cat ok.txt'"), None);
}
