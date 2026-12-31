use super::*;

fn has_text(rule: &str, list: RuleList) -> Option<bool> {
    match parse(rule, list) {
        Form::Path { text, .. } => Some(text.is_some()),
        _ => None,
    }
}

#[test]
fn only_forms_undefined_in_cc_keep_text() {
    for rule in ["Read(**)", "Read(*secret.txt)", "Read(./a)", "Read(//a)", "Read(~/a)", "Read(a..b)"] {
        assert_eq!(has_text(rule, RuleList::Deny), Some(false), "{rule}");
    }
    for rule in ["Read(/a)", "Read(../a)", "Read(~/../a)", "Edit(//a/../b)", "Edit([b-a])"] {
        assert_eq!(has_text(rule, RuleList::Deny), Some(true), "{rule}");
    }
    assert_eq!(has_text("Read(/a)", RuleList::Allow), Some(false));
}

#[test]
fn forms() {
    assert!(matches!(parse("Read(*)", RuleList::Deny), Form::Bare(t) if t == "read"));
    assert!(matches!(parse("Write(a)", RuleList::Ask), Form::OwnText));
    for (rule, list) in [("Write(a)", RuleList::Allow), ("Edit(../a)", RuleList::Allow), ("Read(!../a)", RuleList::Deny), ("Read(!)", RuleList::Deny), ("Read(a", RuleList::Deny)] {
        assert!(matches!(parse(rule, list), Form::Inert), "{rule}");
    }
    for rule in ["Read(!a)", "Read(!/a)", "Read(!//a)", "Read(!~/a)"] {
        for list in [RuleList::Deny, RuleList::Ask, RuleList::Allow] {
            assert!(matches!(parse(rule, list), Form::Exception { subject: Subject::Read, .. }), "{list} {rule}");
        }
    }
}
