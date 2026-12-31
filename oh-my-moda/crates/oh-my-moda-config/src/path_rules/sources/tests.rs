//! FR-298-08、12 的單元測試：根目錄以暫存目錄代替，不受執行環境的 `/lib` 等目錄影響。
use super::*;
use crate::path_rules::{evaluate, normalize, AccessKind, FileAccess};
use crate::permission_rules::RuleDecision;
use crate::settings::PermissionsSettings;

/// `root`＝假的檔案系統根目錄、`p`＝會話起始目錄。
struct Tree {
    _dir: tempfile::TempDir,
    root: PathBuf,
    p: PathBuf,
}

fn tree(in_root: &[&str], in_p: &[&str]) -> Tree {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let (root, p) = (base.join("root"), base.join("p"));
    for (at, dirs) in [(&root, in_root), (&p, in_p)] {
        std::fs::create_dir_all(at).unwrap();
        dirs.iter().for_each(|d| std::fs::create_dir_all(at.join(d)).unwrap());
    }
    Tree { _dir: dir, root, p }
}

fn settings(list: RuleList, rules: &[&str]) -> Settings {
    let mut s = Settings::default();
    let rules = rules.iter().map(|r| r.to_string()).collect();
    match list {
        RuleList::Deny => s.permissions.deny = rules,
        RuleList::Ask => s.permissions.ask = rules,
        RuleList::Allow => s.permissions.allow = rules,
    }
    s
}

impl Tree {
    /// 依序合併各層（低→高），判準以 `root` 為根目錄。
    fn merged(&self, layers: &[(&str, &Path, Settings)]) -> PermissionsSettings {
        let judge = |path: &str, base: &Path, strict: bool| is_suspect(path, base, &self.root, strict);
        let sources = RuleSources::build(layers.iter().map(|(l, p, s)| (*l, *p, s)), &self.p, &judge);
        let all = |pick: fn(&PermissionsSettings) -> &Vec<String>| layers.iter().flat_map(|(_, _, s)| pick(&s.permissions).clone()).collect();
        PermissionsSettings { deny: all(|p| &p.deny), ask: all(|p| &p.ask), allow: all(|p| &p.allow), sources, ..Default::default() }
    }

    fn judge(&self, permissions: &PermissionsSettings, tool: &str, kind: AccessKind, raw: &str) -> RuleDecision {
        let path = normalize::absolute(raw, &self.p, None);
        let roots = Roots { start: self.p.clone(), extra: vec![self.root.clone()], ..Default::default() };
        evaluate(permissions, tool, &FileAccess { kind, raw, path: &path }, &roots)
    }

    fn reads(&self, permissions: &PermissionsSettings, raw: &str) -> bool {
        self.judge(permissions, "Read", AccessKind::Read, raw) == RuleDecision::Unmatched
    }
}

/// AC-298-44：連續存在的層數。欄位：根目錄有的、起點有的、規則路徑、一般判準、較嚴的判準。
#[test]
fn ac_298_44_counts_existing_levels() {
    for (in_root, in_p, path, file, strict) in [
        (&["lib"][..], &[][..], "/lib/**", true, true),
        (&["lib"], &["lib"], "/lib/**", false, true),
        (&[], &["lib"], "/lib/**", false, false),
        (&[], &[], "/lib/**", false, false),
        (&["a/b"], &["a"], "/a/b/c", true, true),
        (&["a"], &["a/b"], "/a/b", false, true),
        (&["a"], &[], "/**", false, false),
        (&["a"], &[], "/*.txt", false, false),
        (&["a"], &[], "/**/a", false, false),
        (&["a"], &[], "/a?/x", false, false),
        (&["a"], &[], "/./a//x", true, true),
        (&["a b"], &[], "/a\\ b/x", true, true),
        (&["a"], &[], "/", false, false),
    ] {
        let t = tree(in_root, in_p);
        let got = [false, true].map(|strict| is_suspect(path, &t.p, &t.root, strict));
        assert_eq!(got, [file, strict], "{path} 根目錄 {in_root:?} 起點 {in_p:?}");
    }
}

/// AC-298-44：疑似的 deny、ask 保留舊比對；不是疑似的只比對起點下。
#[test]
fn ac_298_44_only_suspects_keep_the_old_matching() {
    let project = Path::new(".claude/settings.json");
    for list in [RuleList::Deny, RuleList::Ask] {
        for (in_p, layer, blocks_root) in [(&[][..], "project", true), (&["lib"], "project", false), (&["lib"], "managed", true)] {
            let t = tree(&["lib"], in_p);
            let p = t.merged(&[(layer, project, settings(list, &["Read(/lib/**)"]))]);
            assert_eq!(!t.reads(&p, "/lib/x"), blocks_root, "{list} {layer} {in_p:?}");
            assert!(!t.reads(&p, "lib/x"), "起點下一律比對：{list} {layer} {in_p:?}");
            assert!(t.reads(&p, "sub/lib/x"), "不比對其他深度：{list} {layer} {in_p:?}");
            assert_eq!(p.sources.suspect_start(list, "Read(/lib/**)"), blocks_root.then(session_start));
        }
    }
}

/// 三個來源的 allow 依一般判準；疑似的也只放行起點下（FR-298-12）。
#[test]
fn allow_never_reaches_the_absolute_path() {
    let writes = |t: &Tree, p: &PermissionsSettings, raw: &str| matches!(t.judge(p, "Write", AccessKind::Write, raw), RuleDecision::Allow(_));
    for (in_p, suspect) in [(&["lib"][..], false), (&[], true)] {
        let t = tree(&["lib"], in_p);
        for layer in ["managed", "project"] {
            let p = t.merged(&[(layer, Path::new("s.json"), settings(RuleList::Allow, &["Edit(/lib/**)"]))]);
            assert!(writes(&t, &p, "lib/x") && !writes(&t, &p, "/lib/x") && !writes(&t, &p, "sub/lib/x"), "{layer} {in_p:?}");
            assert_eq!(p.sources.suspect_start(RuleList::Allow, "Edit(/lib/**)").is_some(), suspect, "{layer} {in_p:?}");
        }
    }
}

/// FR-298-08：同一段文字在兩個來源各有起點，兩者都生效；接著換一組來源時不受前一組影響。
#[test]
fn each_source_keeps_its_own_start() {
    let t = tree(&[], &[]);
    let user = t.root.join("home/.ommd/settings.json");
    let custom = t.root.join("conf/s.json");
    let rule = || settings(RuleList::Deny, &["Read(/k)"]);
    let blocked = |layers: &[(&str, &Path, Settings)]| {
        let p = t.merged(layers);
        let files = [t.p.join("k"), t.root.join("home/.ommd/k"), t.root.join("conf/k"), t.root.join("k")];
        files.map(|f| !t.reads(&p, f.to_str().unwrap()))
    };
    let project = Path::new(".claude/settings.json");
    assert_eq!(blocked(&[("user", &user, rule())]), [false, true, false, false]);
    assert_eq!(blocked(&[("custom", &custom, rule())]), [false, false, true, false]);
    assert_eq!(blocked(&[("user", &user, rule()), ("project", project, rule())]), [true, true, false, false]);
    for layer in ["project", "local", "managed"] {
        assert_eq!(blocked(&[(layer, &custom, rule())]), [true, false, false, false], "{layer}");
    }
}

/// 沒有記錄來源的規則以會話起始目錄為起點；無法確定時 deny 也擋絕對路徑，allow 不放行。
#[test]
fn rules_without_a_source() {
    let t = tree(&[], &[]);
    let deny = settings(RuleList::Deny, &["Read(/none/k)"]).permissions;
    assert!(!t.reads(&deny, "none/k") && !t.reads(&deny, "/none/k") && t.reads(&deny, "sub/none/k"));
    let allow = settings(RuleList::Allow, &["Read(/none/k)"]).permissions;
    assert!(!t.reads(&allow, "none/k") && t.reads(&allow, "/none/k"));
}

/// 只留在來源記錄、已從清單移除的規則（例如未受信任專案的 allow）不生效。
#[test]
fn a_rule_that_left_the_list_is_not_revived() {
    let t = tree(&[], &[]);
    for (list, rule) in [(RuleList::Allow, "Read(/k)"), (RuleList::Deny, "Read(/k)")] {
        let mut p = t.merged(&[("project", Path::new("s.json"), settings(list, &[rule]))]);
        assert!(!t.reads(&p, "k"), "對照：{list}");
        (p.allow, p.deny) = (Vec::new(), Vec::new());
        assert!(t.reads(&p, "k"), "{list}");
    }
}

/// 命令列與頂層的 `disallowedTools`；managed 的 `allowedTools` 取代其他層的。
#[test]
fn tool_lists_are_recorded() {
    let t = tree(&["lib"], &["lib"]);
    let judge = |path: &str, base: &Path, strict: bool| is_suspect(path, base, &t.root, strict);
    let lists = |allowed: &str, disallowed: &str| Settings {
        allowed_tools: Some(vec![allowed.into()]),
        disallowed_tools: Some(vec![disallowed.into()]),
        ..Default::default()
    };
    let (managed, project) = (lists("Edit(/m/**)", "Bash Read(/lib/m)"), lists("Edit(/p/**)", "Read(/lib/p)"));
    let layers = [("managed", Path::new("m.json"), &managed), ("project", Path::new("p.json"), &project)];
    let mut sources = RuleSources::build(layers.into_iter(), &t.p, &judge);
    sources.add_operator(&["Edit(/lib/a)".into()], &["Read(/lib/c) Read(/none)".into()], &t.p, &judge);
    let known = |list, rule: &str| sources.iter().find_map(|s| s.find(list, rule));
    assert_eq!(known(RuleList::Allow, "Edit(/m/**)"), Some(false));
    assert_eq!(known(RuleList::Allow, "Edit(/p/**)"), None);
    for (rule, suspect) in [("Read(/lib/m)", true), ("Read(/lib/p)", false), ("Read(/lib/c)", true), ("Read(/none)", false)] {
        assert_eq!(known(RuleList::Deny, rule), Some(suspect), "{rule}");
    }
    assert_eq!(known(RuleList::Allow, "Edit(/lib/a)"), Some(false), "命令列的 allow 依一般判準");
}

/// AC-298-44：判定之後才建立目錄，同一會話的結果不變。這裡用實際的根目錄。
#[test]
fn ac_298_44_decided_once() {
    let t = tree(&["real"], &[]);
    let path = format!("{}/real/x", t.root.display());
    let rule = format!("Read({path})");
    assert!(!known_suspect(&rule));
    assert!(judged(&path, &t.p, false));
    std::fs::create_dir_all(t.p.join(path.trim_start_matches('/'))).unwrap();
    assert!(!is_suspect(&path, &t.p, Path::new("/"), false), "對照：重新計算時結果不同");
    assert!(judged(&path, &t.p, false) && known_suspect(&rule));
}
