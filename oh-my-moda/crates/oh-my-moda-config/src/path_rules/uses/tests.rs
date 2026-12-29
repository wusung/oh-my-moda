//! `!` 例外（FR-298-09、CC C14）。每個案例同時以單檔判定、`Restrictions`、`HiddenPaths` 驗證。
use std::path::Path;

use super::super::{evaluate, normalize, AccessKind, FileAccess, HiddenPaths, Restrictions, RuleSources};
use super::*;
use crate::permission_rules::RuleDecision;
use crate::settings::Settings;

fn roots() -> Roots {
    Roots { start: "/p".into(), extra: vec!["/add".into()], home: Some("/h".into()), ..Default::default() }
}

fn put(p: &mut PermissionsSettings, list: RuleList, rules: &[&str]) {
    let target = match list {
        RuleList::Allow => &mut p.allow,
        RuleList::Ask => &mut p.ask,
        RuleList::Deny => &mut p.deny,
    };
    target.extend(rules.iter().map(|r| r.to_string()));
}

/// 每個元素是一個設定檔（層, 規則）；`None` 表示不記錄來源。
fn merged(list: RuleList, files: &[(Option<&str>, &[&str])]) -> PermissionsSettings {
    let mut all = PermissionsSettings::default();
    let mut layers = Vec::new();
    for (layer, rules) in files {
        put(&mut all, list, rules);
        if let Some(layer) = layer {
            let mut s = Settings::default();
            put(&mut s.permissions, list, rules);
            layers.push((*layer, s));
        }
    }
    all.sources = RuleSources::from_layers(layers.iter().map(|(l, s)| (*l, Path::new("/h/.ommd/settings.json"), s)));
    all
}

fn blocked(p: &PermissionsSettings, raw: &str) -> bool {
    let path = normalize::absolute(raw, Path::new("/p"), None);
    let access = FileAccess { kind: AccessKind::Read, raw, path: &path };
    let one = evaluate(p, "Read", &access, &roots());
    let many = Restrictions::new(p, roots).map_or(RuleDecision::Unmatched, |r| r.evaluate("Read", &access));
    assert_eq!(one, many, "{raw}");
    if p.ask.is_empty() {
        assert_eq!(HiddenPaths::new(p, &roots()).hides(&path), one != RuleDecision::Unmatched, "{raw}");
    }
    one != RuleDecision::Unmatched
}

/// 規則、重新開放的檔案、仍擋下的檔案。
type Case<'a> = (&'a [&'a str], &'a [&'a str], &'a [&'a str]);

const CASES: &[Case] = &[
    (&["Read(*.txt)", "Read(!ok.txt)"], &["ok.txt", "s/ok.txt", "OK.txt", "/add/ok.txt"], &["a.txt", "s/a.txt", "/add/a.txt"]),
    (&["Read(!ok.txt)", "Read(*.txt)"], &[], &["ok.txt", "a.txt"]),
    (&["Read(*.txt)", "Read(!ok.txt)", "Read(ok.*)"], &[], &["ok.txt", "a.txt"]),
    (&["Read(*.txt)", "Read(!ok.txt)", "Read(*.txt)"], &[], &["ok.txt", "a.txt"]),
    // 整個目錄被擋時不能重新開放其中的檔案，除非先重新開放目錄
    (&["Read(secrets/**)", "Read(!secrets/public/**)"], &[], &["secrets/public/a", "secrets/k", "secrets"]),
    (&["Read(secrets)", "Read(!secrets/ok)"], &[], &["secrets/ok"]),
    (&["Read(secrets/*)", "Read(!secrets/public)"], &["secrets/public/a", "secrets/public"], &["secrets/k"]),
    (&["Read(secrets/**)", "Read(!secrets/ok)"], &["secrets/ok"], &["secrets/k", "secrets/d/ok"]),
    // `/`、`~/`、`//` 規則不受影響
    (&["Read(/src/*.txt)", "Read(!ok.txt)"], &[], &["src/ok.txt"]),
    (&["Read(/src/*.txt)", "Read(!src/ok.txt)"], &[], &["src/ok.txt"]),
    (&["Read(/src/*.txt)", "Read(!/src/ok.txt)"], &[], &["src/ok.txt"]),
    (&["Read(//p/*.txt)", "Read(!ok.txt)", "Read(!//p/ok.txt)"], &[], &["ok.txt"]),
    (&["Read(~/*.txt)", "Read(!ok.txt)", "Read(!~/ok.txt)"], &[], &["/h/ok.txt"]),
    // `!/…` 只看起始目錄，不看附加目錄
    (&["Read(*.txt)", "Read(!/src/ok.txt)"], &["src/ok.txt"], &["ok.txt", "s/src/ok.txt", "/add/src/ok.txt"]),
    (&["Read(*.txt)", "Read(!//src/ok.txt)"], &["src/ok.txt"], &["ok.txt"]),
    // 結尾 `/` 只重新開放目錄；無效的例外與另一種工具的例外都不算
    (&["Read(*k)", "Read(!k/)"], &["k/a"], &["k"]),
    (&["Read(*.txt)", "Read(!../p/ok.txt)", "Edit(!ok.txt)"], &[], &["ok.txt"]),
];

#[test]
fn ac_298_42_exceptions() {
    for (rules, open, closed) in CASES {
        for source in [Some("project"), Some("user"), None] {
            if source != Some("project") && rules[0].starts_with("Read(/src") {
                continue; // 起點隨來源不同，見 sources 的測試
            }
            for list in [RuleList::Deny, RuleList::Ask] {
                let p = merged(list, &[(source, rules)]);
                let first = merged(list, &[(source, &rules[..1])]);
                for file in *open {
                    assert!(!blocked(&p, file), "{rules:?} {source:?} {list} 應可讀 {file}");
                    assert!(blocked(&first, file), "對照：沒有例外時擋下 {file}（{rules:?}）");
                }
                closed.iter().for_each(|file| assert!(blocked(&p, file), "{rules:?} {source:?} {list} 應擋 {file}"));
            }
        }
    }
}

/// 例外只在同一個設定檔內有效；同一條規則寫在兩個檔時，只有兩邊都排除才開放。
#[test]
fn exceptions_stay_in_their_source() {
    let (all, ok): (&[&str], &[&str]) = (&["Read(*.txt)"], &["Read(!ok.txt)"]);
    let both: &[&str] = &["Read(*.txt)", "Read(!ok.txt)"];
    let (user, project) = (Some("user"), Some("project"));
    for (files, open) in [
        (&[(project, both)][..], true),
        (&[(user, both), (project, both)], true),
        (&[(user, all), (project, ok)], false),
        (&[(user, both), (project, all)], false),
        (&[(user, all), (None, ok)], false),
    ] {
        assert_eq!(!blocked(&merged(RuleList::Deny, files), "ok.txt"), open, "{files:?}");
        assert!(blocked(&merged(RuleList::Deny, files), "a.txt"), "{files:?}");
    }
}

/// allow 清單的例外：排除的檔案不放行；寧可少放行，被排除目錄內的檔案也不放行。
#[test]
fn allow_exceptions_only_narrow() {
    let allows = |rules: &[&str], source: Option<&str>, raw: &str| {
        let path = normalize::absolute(raw, Path::new("/p"), None);
        let access = FileAccess { kind: AccessKind::Write, raw, path: &path };
        matches!(evaluate(&merged(RuleList::Allow, &[(source, rules)]), "Write", &access, &roots()), RuleDecision::Allow(_))
    };
    for source in [Some("project"), Some("user"), None] {
        let rules = ["Edit(*.txt)", "Edit(!x.txt)", "Edit(!d/**)", "Edit(!/e/y.txt)"];
        for (raw, plain, narrowed) in
            [("a.txt", true, true), ("x.txt", true, false), ("s/x.txt", true, false), ("d/a.txt", true, false), ("e/y.txt", true, false), ("y.txt", true, true)]
        {
            assert_eq!((allows(&rules[..1], source, raw), allows(&rules, source, raw)), (plain, narrowed), "{source:?} {raw}");
        }
        assert!(allows(&["Edit(!x.txt)", "Edit(*.txt)"], source, "x.txt"), "排在前面的例外無效：{source:?}");
        assert!(!allows(&["Edit(!x.txt)"], source, "a.txt"), "只有例外時不放行任何檔案");
    }
}

/// 目錄之下是否可能有被擋的檔案：不看例外，寧可多算。
#[test]
fn directories_are_judged_without_exceptions() {
    let below = |rules: &[&str], dir: &str| {
        Restrictions::new(&merged(RuleList::Deny, &[(Some("project"), rules)]), roots).is_some_and(|r| r.may_read_below(Path::new(dir)))
    };
    assert!(below(&["Read(s/*.txt)", "Read(!s/*.txt)"], "/p/s"));
    assert!(below(&["Read(/none/s/**)"], "/p/none") && below(&["Read(/none/s/**)"], "/p"));
    assert!(!below(&["Read(/none/s/**)"], "/p/other") && !below(&["Read(/none/s/**)"], "/none"));
    assert!(!below(&["Read(!s/**)"], "/p/s"));
}
