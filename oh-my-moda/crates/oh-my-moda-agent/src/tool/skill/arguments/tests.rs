use super::expand;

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
