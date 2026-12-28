//! 選項解析：`--` 位置與樣式移除（SA-333）。

use super::super::syntax::pipelines;
use super::{parse, Parsed, Spec};
use crate::bash_script::ShellWord;

/// `grep` 式：第一個引數是樣式，除非以 `-e`／`-f` 指定。
const PATTERN: Spec = Spec { flags: "n", values: "e", pattern: &["e", "regexp", "f", "file"], ..Spec::NONE };

/// 命令 `command` 的第一個簡單命令的引數（去掉命令名稱）。
fn args(command: &str) -> Vec<ShellWord> {
    let pipes = pipelines(command, None).unwrap();
    pipes[0].stages[0].words[1..].to_vec()
}

fn parsed(command: &str, spec: &Spec) -> Parsed {
    parse(&args(command), spec).unwrap()
}

#[test]
fn dashes_follow_pattern_removal() {
    // 樣式移除後，`--` 之前的運算元數跟著減 1，最小為 0
    assert_eq!(parsed("grep foo -- src", &PATTERN).dashes, Some(0));
    assert_eq!(parsed("grep foo HEAD -- src", &PATTERN).dashes, Some(1));
    assert_eq!(parsed("grep -- foo src", &PATTERN).dashes, Some(0));
    assert_eq!(parsed("grep foo a.txt", &PATTERN).dashes, None);
}

#[test]
fn dashes_with_explicit_pattern_are_kept() {
    // `-e` 指定樣式時不移除運算元
    assert_eq!(parsed("grep -e foo -- src", &PATTERN).dashes, Some(0));
    assert_eq!(parsed("grep -e foo a -- src", &PATTERN).dashes, Some(1));
}

#[test]
fn joined_long_values_need_equals_only_when_flagged() {
    let loose = Spec { long_values: &["lines"], ..Spec::NONE };
    let strict = Spec { joined: true, ..loose };
    // 預設：下一個引數是值
    assert_eq!(parsed("head --lines 5 a.txt", &loose).operands.len(), 1);
    // `joined`：沒有 `=` 就拒絕
    assert!(parse(&args("head --lines 5 a.txt"), &strict).is_err());
    assert_eq!(parsed("head --lines=5 a.txt", &strict).operands.len(), 1);
}
