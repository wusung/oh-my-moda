use super::*;

fn roots() -> Roots {
    Roots { start: "/p".into(), extra: vec!["/add".into()], home: Some("/h".into()), ..Default::default() }
}

fn check(anchor: Anchor, pattern: &str, list: RuleList, yes: &[&str], no: &[&str]) {
    let m = PathPattern::new(anchor, pattern).unwrap();
    let hit = |p: &str| m.matches(Path::new(p), &roots(), list, AccessKind::Read);
    yes.iter().for_each(|p| assert!(hit(p), "{pattern} {list} 應符合 {p}"));
    no.iter().for_each(|p| assert!(!hit(p), "{pattern} {list} 不應符合 {p}"));
}

#[test]
fn relative_patterns() {
    let deny = |p: &str, yes: &[&str], no: &[&str]| check(Anchor::Roots, p, RuleList::Deny, yes, no);
    for p in ["k", "./k", "**/k", ".//k"] {
        deny(p, &["/p/k", "/p/a/b/k", "/p/k/x", "/add/k", "/p/K"], &["/o/k", "/h/k", "/k", "/p/kk", "/p"]);
    }
    deny("*.txt", &["/p/a.txt", "/p/s/a.txt"], &["/p/a.txt.x", "/o/a.txt"]);
    deny("**", &["/p", "/p/a", "/p/a/b"], &["/o", "/pp"]);
    deny("a/b", &["/p/a/b", "/p/a/b/c"], &["/p/x/a/b", "/p/a"]);
    deny("a/*/c", &["/p/a/b/c"], &["/p/a/c", "/p/a/b/b/c"]);
    deny("a/**/c", &["/p/a/c", "/p/a/b/b/c"], &["/p/c"]);
    deny("a/**/b/**/c", &["/p/a/b/c", "/p/a/x/b/y/z/c"], &["/p/a/c"]);
    deny("s/**", &["/p/s", "/p/s/x", "/p/v/s/x"], &["/p/ss/x"]);
    deny("s/", &["/p/s", "/p/v/s/x"], &["/p/ss"]);
    deny("a//./b", &["/p/a/b"], &[]);
}

#[test]
fn allow_is_narrower() {
    let allow = |p: &str, yes: &[&str], no: &[&str]| check(Anchor::Roots, p, RuleList::Allow, yes, no);
    allow("s/**", &["/p/s/x", "/p/s/y/z"], &["/p/s", "/p/v/s/x", "/add/s/x", "/P/s/x"]);
    allow("k", &["/p/k", "/p/a/k", "/p/K"], &["/add/k", "/o/k"]);
    allow("s/", &["/p/s/x"], &["/p/s"]);
    let dir = PathPattern::new(Anchor::Roots, "s/**").unwrap();
    assert!(dir.matches(Path::new("/p/s"), &roots(), RuleList::Allow, AccessKind::Search));
}

#[test]
fn anchored_patterns() {
    check(Anchor::Filesystem, "p/k", RuleList::Deny, &["/p/k", "/p/k/x"], &["/p/s/k", "/k"]);
    check(Anchor::Filesystem, "**/k", RuleList::Deny, &["/k", "/o/a/k"], &["/o/kk"]);
    check(Anchor::Filesystem, "**", RuleList::Deny, &["/", "/x"], &[]);
    for list in [RuleList::Deny, RuleList::Allow] {
        check(Anchor::Source, "k", list, &["/p/k", "/p/k/x"], &["/p/s/k", "/add/k", "/k"]);
        check(Anchor::Source, "s/**", list, &["/p/s/x"], &["/p/v/s/x", "/add/s/x", "/s/x"]);
    }
    check(Anchor::Home, "k", RuleList::Deny, &["/h/k"], &["/h/s/k", "/p/k"]);
    check(Anchor::Home, "", RuleList::Deny, &["/h", "/h/a"], &["/p"]);
    check(Anchor::Home, "", RuleList::Allow, &[], &["/h", "/h/a"]);
}

#[test]
fn wildcards_inside_a_name() {
    let deny = |p: &str, yes: &[&str], no: &[&str]| check(Anchor::Roots, p, RuleList::Deny, yes, no);
    deny("a?c", &["/p/abc"], &["/p/ac", "/p/abbc"]);
    deny("a[b-d]", &["/p/ac", "/p/AC"], &["/p/ae", "/p/a"]);
    deny("a[!b]", &["/p/ac"], &["/p/ab", "/p/aB"]);
    deny("a[]x]", &["/p/a]", "/p/ax"], &["/p/ab"]);
    deny("a[b-]", &["/p/a-", "/p/ab"], &["/p/ac"]);
    deny("{a,b}(c)", &["/p/{a,b}(c)"], &["/p/a", "/p/b"]);
    deny("\\*x", &["/p/*x"], &["/p/ax"]);
    deny("*a*b*", &["/p/xaxbx", "/p/ab"], &["/p/ba"]);
    deny("a**b", &["/p/axxb"], &["/p/a/b"]);
    deny("機密*", &["/p/機密檔.txt"], &["/p/檔.txt"]);
}

#[test]
fn unparsable_patterns() {
    for p in [".", "./", "", "[b-a]", "[abc", "a\\"] {
        assert!(PathPattern::new(Anchor::Roots, p).is_none(), "{p}");
    }
}
