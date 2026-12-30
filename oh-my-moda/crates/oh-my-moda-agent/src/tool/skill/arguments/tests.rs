use super::{Expander, Names};

fn expand_with(body: &str, args: &str, names: Names) -> String {
    let mut expander = Expander::new(args, names);
    let text = expander.expand(body);
    text + &expander.unused_arguments().unwrap_or_default()
}

fn expand(body: &str, args: &str) -> String {
    expand_with(body, args, Names::default())
}

/// AC-302-10（S15、S16）：具名參數與變數。
#[test]
fn named_arguments_and_variables() {
    let arguments = ["issue", "a", "a-b", ""].map(String::from);
    let names = Names { arguments: &arguments, variables: &[("CLAUDE_SKILL_DIR", "/s/$0".to_string())] };
    let cases = [
        ("$issue/$a/$a-b", "12 dev x", "12/dev/x"),
        ("$issue-$a.", "12 dev", "12-dev."),
        ("$issues $issue_ $a $0", "12", "$issues $issue_ $a 12"),
        ("${CLAUDE_SKILL_DIR}/r $0", "12", "/s/$0/r 12"),
        ("\\${CLAUDE_SKILL_DIR} $0", "12", "${CLAUDE_SKILL_DIR} 12"),
        ("$HOME ${HOME} ${issue} ${ $issue", "12", "$HOME ${HOME} ${issue} ${ 12"),
        ("$issue", "'$a' b", "$a"),
    ];
    for (body, args, want) in cases {
        assert_eq!(expand_with(body, args, names), want, "{body} / {args}");
    }
    let appended = expand_with("${CLAUDE_SKILL_DIR}", "x", names);
    assert_eq!(appended, "/s/$0\n\nARGUMENTS: x", "變數不算收到參數");
}

#[test]
fn placeholders() {
    let cases = [
        ("a $ARGUMENTS b", "A1 B2", "a A1 B2 b"),
        ("$ARGUMENTS[1]/$ARGUMENTS[0]", "A1 B2", "B2/A1"),
        ("$0-$1", "\"hello world\" second", "hello world-second"),
        ("$0|$1", "'a b' c\\ d", "a b|c d"),
        ("x $ARGUMENTS", "", "x "),
        ("$ARGUMENTS[x] ", "A", "A[x] "),
        ("中文 $0。", "值", "中文 值。"),
    ];
    for (body, args, want) in cases {
        assert_eq!(expand(body, args), want, "{body} / {args}");
    }
}

#[test]
fn unfilled_and_non_placeholders_stay_literal() {
    for body in ["costs $5.00", "$ARGUMENTS[3]", "$HOME $1abc $", "$99999999999999999999999"] {
        assert_eq!(expand(body, ""), body);
        assert_eq!(expand(body, "a"), format!("{body}\n\nARGUMENTS: a"));
    }
}

#[test]
fn escapes() {
    assert_eq!(expand(r"\$0 $0", "v"), "$0 v");
    assert_eq!(expand(r"\\$0", "v"), r"\\v");
    assert_eq!(expand(r"\$HOME $0", "v"), r"\$HOME v");
}

#[test]
fn argument_values_are_not_expanded_again() {
    assert_eq!(expand("$0 $1", "$1 '$ARGUMENTS'"), "$1 $ARGUMENTS");
    assert_eq!(expand("$ARGUMENTS", "$0"), "$0");
}
