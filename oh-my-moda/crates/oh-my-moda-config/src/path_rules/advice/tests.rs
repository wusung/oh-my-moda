use super::*;
use crate::permission_rules::check_rule_in;

#[test]
fn suggestions() {
    let s = |r: &str| suggestion(r).unwrap_or_default();
    assert_eq!(s("Write(src/**)"), "Edit(src/**)");
    assert_eq!(s("NotebookEdit(a)"), "Edit(a)");
    assert_eq!(s("Grep(a)"), "Read(a)");
    assert_eq!(s("Glob(/a/b)"), "Read(//a/b)");
    assert_eq!(s("fs(a)"), "Read(a)（讀取、列出）或 Edit(a)（寫入）");
    assert_eq!(s("Read(/a/*.txt)"), "Read(//a/*.txt)");
    assert_eq!(s("Edit(//a/../b)"), "Edit(//b)");
    let up = std::env::current_dir().unwrap().parent().unwrap().join("o/x");
    assert_eq!(s("Read(../o/x)"), format!("Read(/{})", up.display()));
    for rule in ["Read(a)", "Read(//a)", "Read(~/a)", "Write", "Write(*)", "Bash(a)"] {
        assert_eq!(suggestion(rule), None, "{rule}");
    }
}

/// 每條寫法恰好走一種提醒：不生效，或只比對文字。
#[test]
fn each_form_is_reported_once() {
    use RuleList::*;
    let state = |rule: &str, list| (check_rule_in(rule, list).is_err(), text_only_note(rule, list).is_some());
    for tool in ["Write", "NotebookEdit", "Grep", "Glob", "fs"] {
        assert_eq!(state(&format!("{tool}(a)"), Allow), (true, false), "{tool}");
        for list in [Ask, Deny] {
            let kept = matches!(tool, "Write" | "NotebookEdit");
            assert_eq!(state(&format!("{tool}(a)"), list), (!kept, kept), "{tool} {list}");
            assert_eq!(state(&format!("{tool}(**)"), list), (false, true), "{tool} {list}");
        }
        assert_eq!(state(&format!("{tool}(*)"), Allow), (false, false), "{tool}");
    }
    assert_eq!(state("Read(/a)", Deny), (false, false));
    assert_eq!(state("Read(/a)", Allow), (false, false));
    assert_eq!(state("Read(../a)", Deny), (false, true));
    assert_eq!(state("Read(../a)", Allow), (true, false));
    assert_eq!(state("Read(!../a)", Deny), (true, false));
    for rule in ["Read(**)", "Read(*secret.txt)", "Read(!a)", "Read(!/a)", "Edit(src/**)", "Bash(git *)", "Skill(a)"] {
        assert_eq!(state(rule, Deny), (false, false), "{rule}");
    }
}
