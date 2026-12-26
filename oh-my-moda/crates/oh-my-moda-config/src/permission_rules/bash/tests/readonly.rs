//! 靠規則放行的段落之後，唯讀的段落何時還能免規則（D-172 修正輪 1）。實際執行的結果見 `tests/d172_readonly_fuzz.rs`。

use std::path::Path;

use super::{allows, temp};
use crate::permission::readonly::tests::builtins::SETS_PATH;

/// 有引數的命令都由這條規則放行；沒有引數的只能靠唯讀判定。
const RULES: [&str; 1] = ["Bash(* *)"];

#[track_caller]
fn check(cwd: &Path, first: &[&str], expected: bool) {
    for first in first {
        for then in ["ls", "id", "ls | id"] {
            for command in [format!("{first} && {then}"), format!("{first}; {then}"), format!("{first}\n{then}")] {
                assert_eq!(allows(cwd, true, &RULES, &command), expected, "{command}");
            }
        }
    }
}

#[test]
fn only_external_programs_keep_the_shell_unchanged() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    check(cwd, &["touch x", "cp a b", "cargo build", "/usr/bin/printf -v x", "timeout 5 touch x", "nice -n 1 touch x", "command touch x", "time touch x", "LANG=C touch x", "env A=1 touch x"], true);
    check(cwd, &[
        "printf -v PATH .", "command printf -v PATH .", "builtin printf -v PATH .", "time printf -v PATH .", "command -- printf -v PATH .", "command -p printf -v PATH .",
        "LANG=C printf -v PATH .", "let PATH=1", "wait -p PATH", "read PATH", "read -r PATH", "command read PATH", "mapfile -t PATH", "getopts a PATH", "export PATH=.",
        "declare PATH=.", "hash -p x ls", "enable -n echo", "alias ls=x", "unset PATH", "set -f", "shopt -s x", "trap x EXIT", "chdir sub", "pushd sub", "ulimit -f 1",
        "umask 0", "compgen -V PATH", "fc -s", "! printf -v PATH .", "command -v ls", "env printf x", "timeout 5 printf x", "xargs printf", "test -v x", "kill -l x",
    ], false);
}

/// 內建命令寫入檔案時，之後的路徑也不能再判定。
#[test]
fn writes_by_builtins_change_files_too() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    std::fs::write(cwd.join("a.txt"), "x").unwrap();
    let rules = ["Bash(touch *)"];
    for command in ["echo x > @o && strings * && touch z", "printf x > y; cat a.txt; touch z", "touch x && cat a.txt", "pwd > y; cat a.txt; touch z"] {
        assert!(!allows(cwd, true, &rules, command), "{command}");
    }
    for command in ["echo x > y && touch z && ls", "touch z && ls > /dev/null", "echo x > /dev/null && cat a.txt && touch z", "cat a.txt 2>/dev/null && touch z"] {
        assert!(allows(cwd, true, &rules, command), "{command}");
    }
}

/// 會把 PATH 改成 `3` 的寫法不論在哪一段，都不得放行（修正輪 2 第 2、3 點）。
#[test]
fn nothing_runs_after_path_may_have_changed() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    let rules = ["Bash(touch *)", "Bash(cargo *)"];
    let mut commands: Vec<String> = SETS_PATH.iter().flat_map(|c| ["; ls; touch y", "; touch y", " && touch y"].map(|then| format!("{c}{then}"))).collect();
    commands.extend(SETS_PATH.iter().map(|c| format!("touch y && {c}; ls")));
    for part in ["$((PATH=3))", "\"$[PATH=3]\"", "${x[PATH=3]}", "${PATH:PATH=3:1}", ">x$((PATH=3))", "<x$((PATH=3))", "{PATH}</dev/null", "2>/dev/null$((PATH=3))"] {
        commands.push(format!("cargo build {part} && ls"));
    }
    commands.extend(["a[PATH=3]=1 cargo build && ls", "A=$((PATH=3)) cargo build && ls", "A=1 a[PATH]=1 cargo build && ls", "pwd -P; touch y"].map(String::from));
    let wrong: Vec<_> = commands.iter().filter(|c| allows(cwd, true, &rules, c)).collect();
    assert!(wrong.is_empty(), "不應放行：{wrong:#?}");
}

#[test]
fn everyday_builtins_need_no_rule() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    std::fs::write(cwd.join("a"), "x").unwrap();
    for command in ["printf '%s\\n' x", "printf '%5.2f\\n' 3.14", "printf '%d%%\\n' 5", "test -f a && cat a", "[ -d sub ] && ls sub", "echo done", "echo $((1+2)) $HOME", ": x", "[ 1 = 2 ]", "pwd"] {
        assert!(allows(cwd, false, &["Bash(touch *)"], &format!("{command} && touch y")), "{command}");
    }
    assert!(allows(cwd, false, &["Bash(cargo *)"], "cargo build && ls"));
    assert!(allows(cwd, false, &["Bash(cargo *)"], "cargo build $((1+2)) && ls"));
}

/// `[[`、`test` 只接受沒有展開、不會計算變數內容的寫法（FR-320-09 的 C22、C23）；看不見的字元須由使用者看過。
#[test]
fn builtins_are_judged_by_their_arguments() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    let free = |command: &str| allows(cwd, false, &["Bash(touch *)"], &format!("{command} && touch y"));
    for command in ["[[ -n a ]]", "[[ a ]]", "[[ ! -f a ]]", "[[ a == b* ]]", "[[ a -nt b ]]", "[[ 1 -eq 1 ]]", "[[ a =~ b ]]", "[[ -v a ]]", "[[ -t 1 ]]", "[ a == b ]", "echo '$[1]' *", "echo 說明 🚀"] {
        assert!(free(command), "{command}");
    }
    for command in [
        "[[ x -eq 1 ]]", "[[ -v a[0] ]]", "[[ $HOME != / ]]", "test $((1+2)) -eq 3", "[ $HOME = a ]", "test -n \"$HOME\"", "[[ $HOME -eq 1 ]]", "[[ a", "[ a", "test *", "[ -f a* ]", "test -$HOME", "printf *", "printf $HOME",
        "echo a\u{202e}b", "true a\u{200b}b", ": a\u{8}b", "test 'a\u{202e}b'",
    ] {
        assert!(!free(command), "{command}");
    }
}
