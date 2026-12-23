//! SA-321：以真實檔案系統（暫存目錄）驗證連結的判定。
use super::super::*;
use super::DirCache;
use std::os::unix::fs::symlink;

struct Tree {
    _dir: tempfile::TempDir,
    base: PathBuf,
}

/// `p`＝起始目錄、`o`＝外部目錄、`h`＝家目錄。
fn tree() -> Tree {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    for d in ["p/src", "p/.git", "o/in", "h"] {
        std::fs::create_dir_all(base.join(d)).unwrap();
    }
    Tree { _dir: dir, base }
}

impl Tree {
    fn at(&self, rel: &str) -> PathBuf {
        self.base.join(rel)
    }
    fn link(&self, target: &str, name: &str) {
        symlink(target, self.at(name)).unwrap();
    }
    fn roots(&self) -> Roots {
        Roots { start: self.at("p"), home: Some(self.at("h")), ..Default::default() }
    }
    /// `<B>` 代入暫存目錄（不含開頭斜線）。
    fn rules(&self, rules: &[&str]) -> Vec<String> {
        let base = self.base.display().to_string();
        rules.iter().map(|r| r.replace("<B>", base.trim_start_matches('/'))).collect()
    }
    fn judge(&self, permissions: PermissionsSettings, roots: &Roots, tool: &str, kind: AccessKind, rel: &str) -> RuleDecision {
        let path = self.at(rel);
        evaluate(&permissions, tool, &FileAccess { kind, raw: path.to_str().unwrap(), path: &path }, roots)
    }
    fn allows(&self, roots: &Roots, rules: &[&str], tool: &str, rel: &str) -> bool {
        let p = PermissionsSettings { allow: self.rules(rules), ..Default::default() };
        matches!(self.judge(p, roots, tool, AccessKind::Write, rel), RuleDecision::Allow(_))
    }
    fn denies(&self, roots: &Roots, rule: &str, rel: &str) -> bool {
        let p = PermissionsSettings { deny: self.rules(&[rule]), ..Default::default() };
        matches!(self.judge(p, roots, "Read", AccessKind::Read, rel), RuleDecision::Deny(_))
    }
}

#[test]
fn allow_needs_every_place_but_not_the_same_rule() {
    let t = tree();
    t.link("../../o", "p/src/out");
    let allows = |rules: &[&str]| t.allows(&t.roots(), rules, "Write", "p/src/out/x");
    assert!(!allows(&["Edit(src/**)"]));
    assert!(!allows(&["Edit(//<B>/o/**)"]));
    assert!(allows(&["Edit(src/**)", "Edit(//<B>/o/**)"]));
    assert!(allows(&["Write"]), "只寫工具名涵蓋所有位置");
    assert!(!allows(&["Edit(//<B>/p/src/out/**)"]), "allow 不解析規則內的連結");
}

#[test]
fn deny_covers_where_the_rule_leads() {
    let t = tree();
    t.link("../o", "p/d");
    t.link("../o", "h/d");
    for rule in ["Read(//<B>/p/d/**)", "Read(/<B>/p/d/in)", "Read(~/d/**)", "Read(//<B>/p/d/i*)", "Read(//<B>/p/d/in/)"] {
        assert!(t.denies(&t.roots(), rule, "o/in/x"), "{rule}");
    }
    assert!(t.denies(&t.roots(), "Read(//<B>/p/d/in/**)", "O/IN/x"), "實際位置也不分大小寫");
    assert!(!t.denies(&t.roots(), "Read(//<B>/p/d/in/**)", "o/other"));
    assert!(!t.denies(&t.roots(), "Read(d/**)", "o/in/x"), "相對規則只擋連結路徑");
    assert!(t.denies(&t.roots(), "Read(d/**)", "p/d/in/x"));
    t.link("loop", "p/loop");
    assert!(t.denies(&t.roots(), "Read(//<B>/p/loop/**)", "p/loop/x"), "固定部分無法解析時沿用原規則");
}

#[test]
fn start_extra_and_home_behind_links() {
    let t = tree();
    for (target, name) in [("p", "pl"), ("o", "ol"), ("h", "hl")] {
        t.link(target, name);
    }
    let linked = Roots { start: t.at("pl"), extra: vec![t.at("ol")], home: Some(t.at("hl")), ..Default::default() };
    let known = Roots { start_link: Some(t.at("pl")), ..t.roots() };
    for roots in [&linked, &known] {
        for path in ["p/src/a", "pl/src/a"] {
            assert!(t.allows(roots, &["Edit(src/**)"], "Write", path), "{path}");
            assert!(t.denies(roots, "Read(src/a)", path), "{path}");
        }
        assert!(!t.allows(roots, &["Edit(src/**)"], "Write", "o/src/a"));
    }
    for path in ["o/k", "ol/k"] {
        assert!(t.denies(&linked, "Read(k)", path), "{path}");
        assert!(!t.allows(&linked, &["Edit(k)"], "Write", path), "{path}");
    }
    for path in ["h/k", "hl/k"] {
        assert!(t.denies(&linked, "Read(~/k)", path) && t.allows(&linked, &["Edit(~/k)"], "Write", path), "{path}");
    }
}

#[test]
fn links_to_protected_files_are_never_allowed() {
    let t = tree();
    t.link(".git/config", "p/ok.txt");
    for rules in [&["Edit"][..], &["Edit(*)"], &["Edit(ok.txt)"], &["Edit(**)"], &["Edit(ok.txt)", "Edit(.git/config)"]] {
        for tool in ["Edit", "Write"] {
            assert!(!t.allows(&t.roots(), rules, tool, "p/ok.txt"), "{rules:?} {tool}");
        }
    }
    assert!(t.allows(&t.roots(), &["Edit"], "Edit", "p/.git/config"), "直接指定時不變");
}

/// 指向 worktree 豁免位置的連結不算受保護，與 D-135 相同；豁免位置內再連出去的仍算。
#[test]
fn worktree_exemption_applies_to_both_places() {
    let t = tree();
    std::fs::create_dir_all(t.at("p/.claude/worktrees/w")).unwrap();
    t.link(".claude/worktrees/w", "p/wt");
    t.link("../../settings.json", "p/.claude/worktrees/w/out");
    for path in ["p/wt/a", "p/.claude/worktrees/w/a"] {
        assert!(t.allows(&t.roots(), &["Edit(**)"], "Write", path), "{path}");
    }
    for path in ["p/wt/out", "p/.claude/worktrees/w/out", "p/wt/.git/x"] {
        assert!(!t.allows(&t.roots(), &["Edit(**)"], "Write", path), "{path}");
    }
}

/// 受保護路徑的限制只影響 allow；deny、ask 規則照常生效。
#[test]
fn deny_and_ask_still_match_protected_paths() {
    let t = tree();
    t.link(".git", "p/g");
    for rule in ["Edit(.git/**)", "Edit(**)", "Edit(//<B>/p/.git/config)", "Edit(//<B>/p/g/**)"] {
        for path in ["p/.git/config", "p/g/config"] {
            let rules = t.rules(&[rule]);
            let judge = |p| t.judge(p, &t.roots(), "Edit", AccessKind::Write, path);
            let allow = vec!["Edit".to_string()];
            let deny = PermissionsSettings { deny: rules.clone(), allow: allow.clone(), ..Default::default() };
            assert_eq!(judge(deny), RuleDecision::Deny(rules[0].clone()), "{path}");
            let ask = PermissionsSettings { ask: rules.clone(), allow, ..Default::default() };
            assert_eq!(judge(ask), RuleDecision::Ask(rules[0].clone()), "{path}");
        }
    }
}

#[test]
fn unresolvable_paths() {
    let t = tree();
    t.link("b", "p/a");
    t.link("a", "p/b");
    t.link("gone", "p/dangling");
    assert!(unresolvable(&t.at("p/a/x")).unwrap().contains("cannot resolve path"));
    assert_eq!(unresolvable(&t.at("p/dangling")), None);
    assert_eq!(unresolvable(&t.at("p/none/x")), None);
    assert!(!t.allows(&t.roots(), &["Write", "Edit(//**)"], "Write", "p/a"));
    assert!(t.denies(&t.roots(), "Read(gone)", "p/dangling"));
}

#[test]
fn hidden_paths_follow_links() {
    let t = tree();
    t.link("../o", "p/d");
    t.link("../o/in/k", "p/f");
    t.link("self", "p/self");
    let hidden = |rule: &str| HiddenPaths::new(&PermissionsSettings { deny: t.rules(&[rule]), ..Default::default() }, &t.roots());
    let h = hidden("Read(//<B>/o/in/**)");
    for path in ["p/f", "p/d/in/k", "p/d/in", "p/self", "p/src/../d/in/k"] {
        assert!(h.hides(&t.at(path)), "{path}");
    }
    assert!(!h.hides(&t.at("p/d/other")) && !h.hides(&t.at("p/src")));
    assert!(hidden("Read(//<B>/p/d/in/**)").hides(&t.at("o/in/k")));
    // `d/..` 是 `o` 的上層，不是 `p`。
    assert!(hidden("Read(//<B>/h/**)").hides(&t.at("p/d/../h/k")));
    assert!(!HiddenPaths::default().hides(&t.at("p/self")), "沒有規則時不解析");
}

#[test]
fn directory_cache_agrees_with_full_resolution() {
    let t = tree();
    t.link("../o", "p/d");
    t.link("d/in", "p/e");
    t.link("x", "p/x");
    let cache = DirCache::default();
    for path in ["p/d/in/a", "p/d/in/b", "p/e", "p/e/a", "p/x", "p/x/a", "p/none/a", "p/d/..", "p/d/../h"] {
        assert_eq!(cache.real(&t.at(path)), super::real(&t.at(path)), "{path}");
    }
}

/// NFR-298-03 的量測：只印數值，不設上限（結果受機器負載影響）。
/// `cargo test --release -p oh-my-moda-config --lib -- --ignored --nocapture measure_one_decision`
#[test]
#[ignore = "手動量測"]
fn measure_one_decision() {
    let t = tree();
    std::fs::create_dir_all(t.at("p/a/b/c/d/e")).unwrap();
    std::fs::write(t.at("p/a/b/c/d/e/file.rs"), "").unwrap();
    t.link("a/b", "p/lnk");
    t.link("../o", "p/d");
    let mix = |deny: &str, ask: &str| {
        let rules = |rule: &str| (0..34).map(|i| rule.replace("{i}", &i.to_string())).collect::<Vec<_>>();
        let fill = |rule: &str| t.rules(&rules(rule).iter().map(String::as_str).collect::<Vec<_>>());
        PermissionsSettings { deny: fill(deny), ask: fill(ask), allow: fill("Edit(src{i}/**/*.rs)"), ..Default::default() }
    };
    for (name, permissions) in [
        ("相對規則", mix("Read(dir{i}/**/file*.txt)", "Edit(gen{i}/**)")),
        ("34 條 // 規則", mix("Read(dir{i}/**/file*.txt)", "Edit(//opt/x{i}/**)")),
        ("68 條 // 規則，都經過連結", mix("Read(//<B>/p/d/in/x{i}/**)", "Edit(//<B>/p/d/in/y{i}/**)")),
    ] {
        for rel in ["p/a/b/c/d/e/file.rs", "p/lnk/c/d/e/file.rs"] {
            let path = t.at(rel);
            let access = FileAccess { kind: AccessKind::Write, raw: path.to_str().unwrap(), path: &path };
            let mut times: Vec<_> = (0..500)
                .map(|_| {
                    let started = std::time::Instant::now();
                    assert_eq!(evaluate(&permissions, "Write", &access, &t.roots()), RuleDecision::Unmatched);
                    assert!(unresolvable(&path).is_none());
                    started.elapsed()
                })
                .collect();
            times.sort();
            println!("{name}｜{rel}：中位數 {:?}、p99 {:?}、最大 {:?}", times[250], times[495], times[499]);
        }
    }
}
