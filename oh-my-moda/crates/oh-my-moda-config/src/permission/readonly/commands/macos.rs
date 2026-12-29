//! macOS 的清單（D-272）：同名程式的選項與 GNU 不同，另列一份，不沿用 Linux 的。
//!
//! 只列 macOS 手冊中確定唯讀、而且是否取值與這裡相同的短選項；沒列出的命令與選項一律詢問。
//! 長選項只有部分程式與版本支援，一律不列。

use super::*;
use crate::permission::readonly::options;

/// 兩個平台是同一個程式、shell 內建，或引數不會被當成檔案的命令，沿用 [`super::COMMANDS`]。
/// `find`、`sed` 由 `special` 逐一核對引數，接受的寫法在 BSD 版意義相同。
const SHARED: &[&str] = &[
    "[", "basename", "dirname", "echo", "false", "find", "git", "hostname", "id", "jq", "node", "printf", "pwd", "python3", "rg", "sed",
    "seq", "sleep", "test", "tr", "true", "type", "uname", "whoami",
];

/// `-f`、`-t` 在 `stat`、`-T` 在 `ls` 是否取值都與 GNU 相反，弄錯就會把路徑當成選項的值而沒有檢查。
#[rustfmt::skip]
const COMMANDS: &[Row] = &[
    reads("cat", flags("benstuv", &[])),
    reads("cmp", flags("ls", &[])),
    reads("comm", flags("123", &[])),
    reads("cut", values(flags("s", &[]), "bcdf", &[])),
    own("date", date),
    no_glob(lists("df", flags("aHhiklmnP", &[]))),
    lists("du", values(flags("acHhkLmPsx", &[]), "d", &[])),
    reads("fold", values(flags("bs", &[]), "w", &[])),
    Row { args: Args::Search(pattern(files(values(flags("abcEFGhHiIlLnoqrsvwx", &[]), "ABem", &[]), "f", &[]))), env: &["GREP_OPTIONS"], ..reads("grep", Spec::NONE) },
    reads("head", digits(values(Spec::NONE, "cn", &[]))),
    also(lists("ls", flags("aAcCdFghiklLmnopqrRsStTuUx1", &[])), special::ls),
    reads("paste", values(flags("s", &[]), "d", &[])),
    lists("readlink", flags("fn", &[])),
    lists("realpath", flags("q", &[])),
    reads("rev", Spec::NONE),
    no_glob(reads("sort", flags("bfhnru", &[]))),
    lists("stat", values(flags("Lnqrsx", &[]), "ft", &[])),
    reads("tail", digits(values(flags("fF", &[]), "cn", &[]))),
    also(no_glob(reads("uniq", flags("cdiu", &[]))), special::no_operands),
    no_glob(lists("uptime", Spec::NONE)),
    reads("wc", flags("clmw", &[])),
    no_glob(lists("which", flags("a", &[]))),
];

pub(super) fn find(name: &str) -> Option<&'static Row> {
    let rows = if SHARED.contains(&name) { super::COMMANDS } else { COMMANDS };
    rows.iter().find(|row| row.name == name)
}

/// 只接受 `-u` 與 `+格式`：其他引數可能設定系統時間。
fn date(args: &[ShellWord], _: &Scope) -> Checked {
    let known = |word: &ShellWord| word.text() == "-u" || word.text().starts_with('+');
    if args.iter().all(known) { Ok(()) } else { Err("date arguments other than -u and +format".to_string()) }
}

/// BSD 程式遇到第一個檔案引數就不再解析選項：`head a -n ../b` 會讀 `-n` 與 `../b`，GNU 則當成選項與它的值。
/// 檔案引數之後還有 `-` 開頭的字詞時一律詢問。
pub(in crate::permission::readonly) fn check_order(name: &str, args: &[ShellWord], spec: &Spec) -> Checked {
    if SHARED.contains(&name) {
        return Ok(());
    }
    let spec = Spec { pattern: &[], ..*spec };
    let late = |i: usize| args[i].text().starts_with('-') && options::parse(&args[..i], &spec).is_ok_and(|p| !p.operands.is_empty());
    if (1..args.len()).any(late) { Err(format!("{name} with an option after a file argument")) } else { Ok(()) }
}
