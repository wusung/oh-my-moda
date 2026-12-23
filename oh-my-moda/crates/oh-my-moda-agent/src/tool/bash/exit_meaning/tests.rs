use super::is_valid;

#[test]
fn exit_one_is_valid_for_listed_commands() {
    for cmd in [
        "grep x f", "rg x", "egrep x f", "fgrep x f", "find . -name x", "diff a b", "test -f x", "[ -f x ]", "/usr/bin/grep x f",
        "LC_ALL=C A='b c' grep x f", "git diff --exit-code", "git grep x", "git -C dir -c a.b=c --no-pager diff", "git --git-dir=/x grep y",
        "cat f | grep 'a;b|c'", "cd x && diff a b", "make; diff a b;", "false || diff a b", "echo \"a | b\"\ngrep x f\n",
    ] {
        assert!(is_valid(cmd, Some(1)), "{cmd}");
        assert!(!is_valid(cmd, Some(2)) && !is_valid(cmd, None), "{cmd}");
    }
}

#[test]
fn other_commands_and_unparsable_input_fail() {
    for cmd in [
        "sh -c 'diff a b'", "diff a b; false", "diff a b | tail", "grep x f && make", "echo 'x; grep y'", "git log", "git -C diff status", "git",
        "grep \"$x\" f", "(diff a b)", "diff a 'b", "A=1", "", "mygrep x",
    ] {
        assert!(!is_valid(cmd, Some(1)), "{cmd}");
        assert!(is_valid(cmd, Some(0)), "{cmd}");
    }
}
