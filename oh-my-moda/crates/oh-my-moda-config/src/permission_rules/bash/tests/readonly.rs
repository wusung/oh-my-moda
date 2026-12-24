//! 靠規則放行的段落之後，唯讀的段落何時還能免規則（D-172 修正輪 1）。實際執行的結果見 `tests/d172_rules_fuzz.rs`。

use std::path::Path;

use super::{allows, temp};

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
