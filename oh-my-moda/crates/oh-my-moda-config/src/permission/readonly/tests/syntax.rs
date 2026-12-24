//! REQ-304 L1～L10（AC-304-03、04、16、19）。

use super::Fx;

#[test]
fn ac_304_03_l1_compound() {
    let fx = Fx::new();
    fx.read_only(&["ls && pwd", "ls || pwd", "ls; pwd", "ls | wc -l", "ls\npwd", "ls;", "ls &&\n\n pwd", "ls |\nwc -l", "\nls\n", "ls ; \n pwd"]);
    fx.asks(&["ls && touch z", "ls; rm a.txt", "touch z; ls", "ls | tee z", "ls &", "ls & pwd", "ls &touch z", "ls\ntouch z", "ls &&", "| ls", "ls ;; ls", "; ls", ""]);
}

#[test]
fn ac_304_03_l2_l3_expansions() {
    let fx = Fx::new();
    fx.read_only(&["echo $HOME", "echo \"$HOME\"", "echo ~", "echo '$X `x` $(x) \\'", "echo \"a $HOME b\"", "echo \"\\$X\"", "echo 'a\\\nb'", "echo x~ a~b"]);
    fx.asks(&[
        "echo $X", "echo $PWD", "echo $?", "echo ${X:-a}", "X=1; echo $X", "echo $((1+1))", "ls $(touch z)", "ls `touch z`", "ls \"$(touch z)\"",
        "ls <(touch z)", "echo ${HOME}", "echo $HOMEX", "echo $", "echo \"$\"", "echo $[1]", "echo \"${ touch z; }\"", "echo a=~", "echo a:~",
        "echo $1", "echo $@", "echo \"`touch z`\"",
    ]);
}

#[test]
fn ac_304_03_l4_redirections() {
    let fx = Fx::new();
    fx.read_only(&[
        "ls > /dev/null", "ls 2>/dev/null", "ls 2>&1", "cat < a.txt", "cat <<'EOF'\n$(touch z)\nEOF", "cat <<\"E\" | wc -l\nx\nE\npwd", "ls >/dev/null 2>&1",
        "ls >> /dev/null", "ls >&2", "cat </dev/null", "ls 2>/dev/null | wc -l", "cat <<'A' <<'B'\na\nA\nb\nB",
    ]);
    fx.asks(&[
        "ls > z", "ls >> z", "ls > /dev/stderr", "cat < ../../out/o.txt", "cat <<EOF\n$(touch z)\nEOF", "cat <<EOF\nx\nEOF", "cat <<< x", "ls &> /dev/null",
        "ls &>z", "ls >| z", "ls <> a.txt", "ls >&z", "ls >&3", "ls 3>/dev/null", "ls |& cat", "> z", "> /dev/null", "ls {fd}>/dev/null",
        "cat < *.txt", "ls > /dev/null/../z", "ls >'/dev/null'z", "cat <<'EOF'\nx", "cat <<-'EOF'\n\tEOF", "cat <<'E'\nE\ntouch z", "ls 2>&-",
        "ls > \\\n/dev/null", "ls >&1z", "cat <<'E'x\nEx",
    ]);
}

#[test]
fn ac_304_03_l5_variables() {
    let fx = Fx::new();
    fx.read_only(&["LANG=C ls", "NO_COLOR=1 ls", "LANG=en_US.UTF-8 NO_COLOR=1 ls", "LANG= ls", "LANG=C timeout 5 ls"]);
    fx.asks(&[
        "FOO=1 ls", "PATH=. ls", "LD_PRELOAD=./x ls", "GIT_PAGER=x git status", "GIT_DIR=x git status", "IFS=x", "unset PATH", "A=1", "LANG=C",
        "LANG=$X ls", "LANG=$HOME ls", "LANG=../x ls", "LANG+=x ls", "'LANG=C' ls", "ls | LANG=C", "command LANG=C ls",
    ]);
}

#[test]
fn ac_304_03_l6_wildcards() {
    let fx = Fx::new();
    fx.read_only(&["ls *.txt", "head *.txt", "cat *.txt", "grep L1 *", "wc -l *", "stat *", "diff *.txt", "ls s*/", "cat [ab].txt", "cat ?.txt", "ls nomatch*", "cat */c.txt"]);
    fx.asks(&[
        "find *", "sort *", "sed -n 1p *", "ls | uniq *", "file *", "rg L1 *", "git log *", "ls {a,b}", "echo *", "ls {a..c}", "date *", "* a.txt",
        "l? a.txt", "cd s*", "ls @(a|b)", "ls !(a)", "ls .*",
    ]);
}

#[test]
fn ac_304_03_l7_prefixes() {
    let fx = Fx::new();
    fx.read_only(&["timeout 5 ls", "command ls", "\\ls", "l\"s\"", "'ls'", "command echo x", "command timeout 5 ls"]);
    fx.asks(&[
        "! ls", "[[ -f a.txt ]]", "if true; then ls; fi", "while false; do ls; done", "until true; do ls; done", "case a in a) ls;; esac",
        "time ls", "nice ls", "nohup ls", "env ls", "stdbuf -o0 ls", "exec ls", "eval ls", "sh -c ls", "/bin/ls", "./ls", "( ls )", "{ ls; }",
        "for i in a; do ls; done", "f() { ls; }", "function f { ls; }", "coproc ls", "timeout 5", "timeout -s KILL 5 ls", "timeout 5s ls",
        "command -p ls", "command", "timeout 5 touch z", "command touch z", "timeout 5 cd sub", "timeout 5 command ls", "source a.txt", ". ./a.txt",
        "ls; fi", "ls )", "then ls", "$HOME", "~", "\"\"",
    ]);
}

/// AC-304-16、L9。
#[test]
fn ac_304_16_comments_and_quotes() {
    let fx = Fx::new();
    fx.read_only(&["ls # c\npwd", "echo '#' a#b", "ls # touch z", "# c\nls", "ls &&# c\npwd"]);
    fx.asks(&[
        "echo $'a'", "echo $\"a\"", "ls ~root", "echo ~+", "echo ~-", "ls \\\n-l", "ls # c\ntouch z", "ls #\\\ntouch z", "echo \"a\\\nb\"",
        "l\\\ns", "ls \\", "ls ~\"/x\"", "ls ~\\/x", "# c", "echo a\r", "echo a\u{b}", "echo a\u{7f}", "echo a\0", "ls\u{3000}-l", "ls\u{a0}x", "echo 'a\u{1b}'",
    ]);
}

/// AC-304-19：以 `sh` 執行時 `[[ … ]]` 一律不是唯讀。
#[test]
fn ac_304_19_double_brackets() {
    Fx::new().asks(&["[[ -f a.txt && 1 -lt 2 ]] && ls", "[[ -n $(touch pwn) ]]", "[[ 'a[$(touch pwn)]' -eq 0 ]]", "[[ a == a ]] > f", "[[ a ]]"]);
}
