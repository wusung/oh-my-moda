//! 命令是否確定由外部程式執行，不會改變目前 shell 的狀態（變數、別名、目錄…）。

use super::prefix::restrict_positions;
use super::segment::assignment;
use crate::bash_script::Token;
use crate::permission::readonly::is_exported_function;

/// dash 與 bash 的內建命令與保留字，依字母序。
///
/// 來源：bash 5.3.9 的 `compgen -b`、`compgen -k`；dash 0.5.12 手冊的 Builtins 一節，並以 `type` 逐一核對
/// （只有 dash 有的是 `chdir`）。
#[rustfmt::skip]
const SHELL_WORDS: [&str; 84] = [
    "!", ".", ":", "[", "[[", "]]", "alias", "bg", "bind", "break", "builtin", "caller", "case", "cd", "chdir", "command", "compgen", "complete",
    "compopt", "continue", "coproc", "declare", "dirs", "disown", "do", "done", "echo", "elif", "else", "enable", "esac", "eval", "exec",
    "exit", "export", "false", "fc", "fg", "fi", "for", "function", "getopts", "hash", "help", "history", "if", "in", "jobs", "kill", "let", "local",
    "logout", "mapfile", "popd", "printf", "pushd", "pwd", "read", "readarray", "readonly", "return", "select", "set", "shift",
    "shopt", "source", "suspend", "test", "then", "time", "times", "trap", "true", "type", "typeset", "ulimit", "umask", "unalias", "unset", "until",
    "wait", "while", "{", "}",
];

/// 只執行後面的命令，本身不改變 shell。
const TRANSPARENT: [&str; 2] = ["command", "time"];

/// 白名單：去除每一層前綴後的名稱都要確定是外部程式，看不懂就不是。
pub(super) fn is_external(words: &[Token]) -> bool {
    let found = restrict_positions(words);
    // `a[…]=1` 的索引會當成算術計算
    let last = found.at.last().copied().unwrap_or_default();
    let indexed = |w: &Token| assignment(&w.raw).is_some_and(|(name, _)| name.contains('['));
    if found.gave_up || found.split.is_some() || words[..last].iter().any(indexed) {
        return false;
    }
    let names = found.at.iter().enumerate().map(|(i, at)| (i + 1 == found.at.len(), &words[*at]));
    names.filter(|(_, word)| assignment(&word.raw).is_none()).all(|(last, word)| {
        let name = word.plain.as_str();
        let plain = word.raw == word.plain && word.expansions.is_empty() && !name.is_empty() && !name.contains(['*', '?', '[']);
        let shell = SHELL_WORDS.contains(&name) && (last || !TRANSPARENT.contains(&name));
        plain && !shell && !is_exported_function(name)
    })
}
