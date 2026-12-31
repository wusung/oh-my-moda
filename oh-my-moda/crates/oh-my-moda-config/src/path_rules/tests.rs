use super::*;

fn roots() -> Roots {
    Roots { start: "/p".into(), extra: vec!["/add".into()], home: Some("/h".into()), ..Default::default() }
}

fn perms(list: RuleList, rule: &str) -> PermissionsSettings {
    let mut p = PermissionsSettings::default();
    match list {
        RuleList::Allow => p.allow.push(rule.into()),
        RuleList::Ask => p.ask.push(rule.into()),
        RuleList::Deny => p.deny.push(rule.into()),
    }
    p
}

fn hit(list: RuleList, rule: &str, tool: &str, kind: AccessKind, raw: &str) -> bool {
    let path = normalize::absolute(raw, Path::new("/p"), Some(Path::new("/h")));
    evaluate(&perms(list, rule), tool, &FileAccess { kind, raw, path: &path }, &roots()) != RuleDecision::Unmatched
}
fn deny_read(rule: &str, raw: &str) -> bool {
    hit(RuleList::Deny, rule, "Read", AccessKind::Read, raw)
}
fn allow_write(rule: &str, raw: &str) -> bool {
    hit(RuleList::Allow, rule, "Write", AccessKind::Write, raw)
}

/// FR-298-03、04：規則 × 工具 × 清單。
#[test]
fn rule_to_tool_mapping() {
    use AccessKind::*;
    let tools = [("Read", Read), ("Grep", Search), ("Glob", Search), ("Write", Write), ("Edit", Write), ("NotebookEdit", Write)];
    let expect = |list, rule: &str, want: &str| {
        let got: String = tools.iter().map(|(t, k)| if hit(list, rule, t, *k, "x") { '1' } else { '0' }).collect();
        assert_eq!(got, want, "{list} {rule}");
    };
    expect(RuleList::Deny, "Read(x)", "111110");
    expect(RuleList::Ask, "Read(x)", "111000");
    expect(RuleList::Allow, "Read(x)", "111000");
    for list in [RuleList::Deny, RuleList::Ask, RuleList::Allow] {
        expect(list, "Edit(x)", "000111");
        expect(list, "fs", "000000"); // 已移除的工具：不得影響其他工具（D-182）
    }
    for rule in ["Read", "Read(*)"] {
        expect(RuleList::Deny, rule, "100110");
        expect(RuleList::Ask, rule, "100000");
        expect(RuleList::Allow, rule, "100000");
    }
    for rule in ["Edit", "Edit(*)"] {
        expect(RuleList::Deny, rule, "000010");
        expect(RuleList::Ask, rule, "000010");
        expect(RuleList::Allow, rule, "000010");
    }
    expect(RuleList::Deny, "Write", "000100");
    expect(RuleList::Allow, "Write", "000100");
    expect(RuleList::Deny, "Grep", "010000");
}

/// allow 一律只走新比對：舊比對會命中的寫法不得放行。
#[test]
fn allow_never_uses_text_matching() {
    for (rule, raw) in [("Write(x)", "x"), ("Write(**)", "x"), ("Edit(../o/x)", "../o/x"), ("Edit(src/*)", "src/../o"), ("Edit(*)", "x"), ("Edit(/)", "/x"), ("Edit(~)", "~/x")] {
        assert!(!allow_write(rule, raw), "{rule} {raw}");
    }
    assert!(!hit(RuleList::Allow, "Edit(src/*)", "Edit", AccessKind::Write, "src/a/../../o"));
    for rule in ["Grep(**)", "Glob(**)", "fs(**)", "Write(x)", "Edit(../x)", "Edit(/a/x)", "Read(x)", "Edit([b-a])"] {
        if let parse::Form::Path { text, .. } = parse::parse(rule, RuleList::Allow) {
            assert!(text.is_none(), "{rule}");
        }
        assert!(!matches!(parse::parse(rule, RuleList::Allow), parse::Form::OwnText), "{rule}");
    }
}

/// deny 不得比同一寫法的 allow 窄，否則換個寫法就會被 allow 放行。
#[test]
fn single_slash_deny_covers_what_allow_covers() {
    // 單一斜線以起始目錄 `/p` 為起點（FR-298-08）
    for raw in ["x", "./x", "/p/x", "s/../x"] {
        assert!(allow_write("Edit(/x)", raw), "{raw}");
        assert!(hit(RuleList::Deny, "Edit(/x)", "Write", AccessKind::Write, raw), "{raw}");
        assert!(!allow_write("Edit(/p/x)", raw), "不再是絕對路徑：{raw}");
        assert!(hit(RuleList::Deny, "Edit(/p/x)", "Write", AccessKind::Write, raw), "來源不明時照舊擋下：{raw}");
    }
    assert!(deny_read("Read(/p/*.txt)", "/p/s/a.txt"), "舊比對的 * 可跨越 /");
    assert!(!hit(RuleList::Allow, "Read(/p/*.txt)", "Read", AccessKind::Read, "/p/s/a.txt"));
}

#[test]
fn parent_dir_and_write_rules_keep_text_matching_for_deny() {
    assert!(deny_read("Read(../o/x)", "../o/x"));
    assert!(!deny_read("Read(../o/x)", "/o/x"));
    assert!(hit(RuleList::Deny, "Write(x)", "Write", AccessKind::Write, "x"));
    assert!(!hit(RuleList::Deny, "Write(x)", "Edit", AccessKind::Write, "x"));
    assert!(hit(RuleList::Ask, "Write(s/*)", "Write", AccessKind::Write, "s/a/b"));
    assert!(hit(RuleList::Deny, "Grep(**)", "Grep", AccessKind::Search, "s"));
    assert!(!hit(RuleList::Deny, "Grep(s)", "Grep", AccessKind::Search, "s"));
    assert!(!deny_read("Read(!x)", "x"));
}

/// NFR-298-02：新比對不得多放行受保護路徑；改版前就放行的不變。
#[test]
fn allow_does_not_newly_cover_protected_paths() {
    for raw in [".git/hooks/p", "~/.claude/settings.json", "s/.GIT/x", ".bashrc", "/p/.config/git/x", "ommd.json"] {
        assert!(!allow_write("Edit(//**)", raw), "{raw}");
        assert!(!allow_write("Edit(**)", raw), "{raw}");
    }
    assert!(allow_write("Edit(**)", ".claude/worktrees/w/a"));
    assert!(allow_write("Edit(**)", ".config/x"));
    assert!(hit(RuleList::Allow, "Edit(.git/x)", "Edit", AccessKind::Write, ".git/x"), "改版前即放行");
    assert!(allow_write("Write", ".git/x"), "只寫工具名不變");
}

#[test]
fn hidden_paths_follow_deny_read_rules_only() {
    let hidden = |rule: &str| HiddenPaths::new(&perms(RuleList::Deny, rule), &roots());
    assert!(hidden("Read(s/**)").hides(Path::new("/p/s")));
    assert!(hidden("Read(s/**)").hides(Path::new("/add/s/x")));
    assert!(hidden("Read(k)").hides(Path::new("/p/a/../k")));
    assert!(hidden("Read(/p/k)").hides(Path::new("/p/k")));
    assert!(!hidden("Read(k)").hides(Path::new("/o/k")));
    for rule in ["Read", "Edit(k)", "Grep(k)", "Read(../k)"] {
        assert!(!hidden(rule).hides(Path::new("/p/k")), "{rule}");
    }
}

/// NFR-298-03：100 條規則的單次判定。數值另見 PR；這裡只防止量級退步（debug 版、放寬上限）。
#[test]
fn hundred_rules_stay_fast() {
    let mut p = PermissionsSettings::default();
    for i in 0..34 {
        p.deny.push(format!("Read(dir{i}/**/file*.txt)"));
        p.ask.push(format!("Edit(//opt/x{i}/**)"));
        p.allow.push(format!("Edit(src{i}/**/*.rs)"));
    }
    let path = PathBuf::from("/p/a/b/c/d/e/file.rs");
    let access = FileAccess { kind: AccessKind::Write, raw: "a/b/c/d/e/file.rs", path: &path };
    let started = std::time::Instant::now();
    for _ in 0..200 {
        assert_eq!(evaluate(&p, "Write", &access, &roots()), RuleDecision::Unmatched);
    }
    let each = started.elapsed() / 200;
    println!("102 條規則單次判定：{each:?}");
    assert!(each < std::time::Duration::from_millis(20), "{each:?}");
}
