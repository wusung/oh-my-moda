//! bash 會再計算一次的文字（D-225，REQ-320 FR-320-09）：算式與陣列索引中的命令替換會執行，
//! 寫在單引號內也一樣。例如 `[[ 'a[$(cmd)]' -eq 0 ]]`、`a['$(cmd)']=1`、`let 'a[$(cmd)]'`。
//!
//! 文字也可以先存進變數，由後面的命令計算：`x='a[$(cmd)]'; ((x))`。因此分成兩件事：
//! - 計算點：[`computes`]（寫法）與 [`reevaluates`]（內建命令）。
//! - 文字：命令中有計算點時，deny、ask 比對所有字面文字中的命令替換（`restrict`）。
//!
//! 逐項實測見 `tests/reevaluated.rs`。

use super::segment::{base_name, join};
use crate::bash_script::{is_brace_substitution, Token};

const COMPARISONS: [&str; 6] = ["-eq", "-ne", "-lt", "-le", "-gt", "-ge"];
/// 把引數當成變數名稱、指定或算式的內建命令。
const BUILTINS: [&str; 7] = ["declare", "let", "local", "read", "typeset", "unset", "wait"];
/// 內容會再計算的變數：指定時當成算式，或由 `set -x`、下一層 shell 展開。
const SPECIAL: [&str; 5] = ["BASH_ENV", "HISTCMD", "OPTIND", "PS4", "RANDOM"];

/// 文字中是否提到內容會再計算的變數。
pub(super) fn names_special(text: &str) -> bool {
    text.starts_with("ENV=") || SPECIAL.iter().any(|name| text.contains(name))
}

/// 命令原文中是否有會計算變數內容的寫法：算式、陣列索引、`${x:位移}`、`${!x}`、`${x@P}`。
/// 固定的索引（`a[0]`、`a[@]`）不算。不理會引號，只會多算。
pub(super) fn computes(command: &str) -> bool {
    let text = command.replace("\\\n", "");
    ["((", "$[", "@P}"].iter().any(|s| text.contains(s)) || assigns_element(&text) || text.match_indices('{').any(|(i, _)| expands_element(&text[i + 1..]))
}

/// `a[…]=`、`([…]=`。索引中的引號一定在最近的 `[` 與 `]` 之間留下其他字元，只看這一段就夠。
fn assigns_element(text: &str) -> bool {
    ["]=", "]+="].iter().flat_map(|end| text.match_indices(end)).any(|(end, _)| {
        let Some(open) = text[..end].rfind('[') else { return true };
        let before = text[..open].chars().next_back();
        !is_digits(&text[open + 1..end]) || before.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '(' || c.is_whitespace()))
    })
}

/// `${` 或 `{`（檔案描述子變數）之後的內容。
fn expands_element(inner: &str) -> bool {
    if inner.starts_with('!') {
        return true;
    }
    let mut rest = inner.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || "_@*#?$-".contains(c));
    if let Some(indexed) = rest.strip_prefix('[') {
        let Some((index, after)) = indexed.split_once(']') else { return true };
        if !is_digits(index) && !matches!(index, "@" | "*") {
            return true;
        }
        rest = after;
    }
    rest.strip_prefix(':').is_some_and(|offset| !offset.starts_with(['-', '+', '=', '?']))
}

/// 內建命令是否會計算引數或變數的內容；`words` 從命令名稱開始。
pub(super) fn reevaluates(words: &[Token]) -> bool {
    let Some((name, args)) = words.split_first() else { return false };
    let flagged = |letters: &str| args.iter().any(|a| a.plain.starts_with(['-', '+']) && a.plain.contains(|c| letters.contains(c)));
    // 變數名稱含索引，或執行前無法得知
    let named = |args: &[Token]| {
        args.iter().any(|a| a.raw.split('=').next().is_some_and(|n| n.contains(['[', '$', '`'])) || a.plain.split('=').next().is_some_and(|n| n.contains('[')) || names_special(&a.plain))
    };
    match base_name(&name.plain) {
        "[[" => !(0..args.len()).all(|i| is_inert(args, i)),
        "[" | "test" => (0..args.len()).any(|i| matches!(args[i].plain.as_str(), "-v" | "-R") && !is_inert(args, i)),
        "let" => !args.iter().all(|a| is_integer(&a.plain)),
        "declare" | "export" | "local" | "readonly" | "typeset" => flagged("aAin") || named(args),
        "getopts" | "mapfile" | "read" | "readarray" | "unset" | "wait" => named(args),
        "printf" => args.first().is_some_and(|a| a.plain.starts_with("-v")) && named(&args[..args.len().min(2)]),
        "compgen" => flagged("W"),
        _ => false,
    }
}

/// 引數中之後才當成命令執行的文字：`trap '命令' EXIT`、`mapfile -C '命令'`、`alias x='命令'`。
pub(super) fn deferred(words: &[Token]) -> Vec<&str> {
    let Some((name, args)) = words.split_first() else { return Vec::new() };
    let mut plain = args.iter().map(|a| a.plain.as_str());
    match base_name(&name.plain) {
        "trap" => plain.find(|a| *a == "-" || !a.starts_with('-')).filter(|a| !matches!(*a, "-" | "")).into_iter().collect(),
        "compgen" | "complete" | "mapfile" | "readarray" => {
            let mut found = Vec::new();
            while let Some(arg) = plain.next() {
                let Some((_, code)) = arg.strip_prefix('-').and_then(|a| a.split_once('C')) else { continue };
                found.extend(if code.is_empty() { plain.next() } else { Some(code) });
            }
            found
        }
        "alias" => plain.filter_map(|a| a.split_once('=')).map(|(_, code)| code).collect(),
        _ => Vec::new(),
    }
}

/// 會當成整段命令執行的文字。
#[derive(Default)]
pub(super) struct Code {
    /// 直接寫在引數中的命令。
    pub text: Option<String>,
    /// 內容來自變數、標準輸入或行程替換：同一個命令中的任何文字都可能送到這裡。
    pub anything: bool,
}

/// `eval`、`bash -c`、`bash <<E`、`source <(…)`。`sh -c` 等由 D-220 處理。
pub(super) fn code(words: &[Token]) -> Code {
    let Some((name, args)) = words.split_first() else { return Code::default() };
    let given = |args: &[Token]| Code {
        text: (!args.is_empty()).then(|| join(args.iter().map(|a| a.plain.as_str()))),
        anything: args.iter().any(|a| !a.expansions.is_empty()),
    };
    // `<(…)`、`/dev/stdin`、`/dev/fd/N`
    let streamed = |a: &Token| a.raw.starts_with("<(") || a.plain.starts_with("/dev/");
    let stream = |anything: bool| Code { text: None, anything };
    match base_name(&name.plain) {
        "eval" => given(&args[usize::from(args.first().is_some_and(|a| a.plain == "--"))..]),
        "source" | "." => stream(args.iter().find(|a| a.plain != "--").is_some_and(streamed)),
        "bash" => {
            let (mut rest, mut inline) = (args, false);
            while let Some((option, after)) = rest.split_first().filter(|(a, _)| a.plain.starts_with(['-', '+'])) {
                rest = after;
                match option.plain.as_str() {
                    "-" | "--" => break,
                    "--help" | "--version" => return Code::default(),
                    "--rcfile" | "--init-file" => rest = after.get(1..).unwrap_or_default(),
                    long if long.starts_with("--") => {}
                    short if short.contains('s') && !short.contains('c') => return stream(true),
                    short => {
                        inline |= short.starts_with('-') && short.contains('c');
                        // `-o 選項`、`-O 選項`
                        let valued = short.chars().filter(|c| matches!(c, 'o' | 'O')).count();
                        rest = after.get(valued..).unwrap_or_default();
                    }
                }
            }
            match rest.first() {
                Some(_) if inline => given(&rest[..1]),
                Some(script) => stream(streamed(script)),
                None => stream(true),
            }
        }
        _ => Code::default(),
    }
}

/// `${x@P}`、`PS4` 會先把 `\044` 換成 `$`；沒有這種寫法時回傳 `None`。
pub(super) fn octal_decoded(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let (mut rest, mut found) = (text, false);
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        let code = rest.get(at + 1..at + 4).and_then(|d| u8::from_str_radix(d, 8).ok()).filter(u8::is_ascii);
        match code {
            Some(code) => {
                found = true;
                out.push(char::from(code));
                rest = &rest[at + 4..];
            }
            None => {
                out.push('\\');
                rest = &rest[at + 1..];
            }
        }
    }
    found.then(|| out + rest)
}

pub(super) fn is_test(name: &str) -> bool {
    matches!(name, "[[" | "[" | "test")
}

/// 會再計算的引數；`words` 從命令名稱開始。
pub(super) fn operands(words: &[Token]) -> Vec<&Token> {
    let Some((name, args)) = words.split_first() else { return Vec::new() };
    let plain = |i: usize| args.get(i).map(|w| w.plain.as_str()).unwrap_or_default();
    let name = base_name(&name.plain);
    if is_test(name) {
        let compared = |i: usize| COMPARISONS.contains(&plain(i));
        let named = |i: usize| matches!(plain(i), "-v" | "-R");
        let evaluated = |i: usize| compared(i + 1) || (i > 0 && (compared(i - 1) || named(i - 1)));
        return (0..args.len()).filter(|i| evaluated(*i)).map(|i| &args[i]).collect();
    }
    if BUILTINS.contains(&name) || (name == "printf" && plain(0).starts_with("-v")) {
        return args.iter().collect();
    }
    Vec::new()
}

/// 文字中是否有命令替換的寫法，不理會引號。
pub(super) fn has_substitution(text: &str) -> bool {
    text.contains("$(") || text.contains('`') || text.match_indices("${").any(|(i, _)| is_brace_substitution(&text[i..]))
}

/// 測試式是否沒有副作用，不需要規則（C22）：沒有展開，算式兩邊都是整數，`-v`、`-R` 後面是單純的名稱。
pub(super) fn is_plain_test(words: &[Token]) -> bool {
    let args = &words[1..];
    words.iter().all(|w| w.expansions.is_empty()) && (0..args.len()).all(|i| is_inert(args, i))
}

/// 測試式的第 `i` 個引數若是運算子，兩邊是否都不需要計算。
fn is_inert(args: &[Token], i: usize) -> bool {
    let at = |i: usize| args.get(i).map(|w| w.plain.as_str()).unwrap_or_default();
    match at(i) {
        op if COMPARISONS.contains(&op) => i > 0 && is_integer(at(i - 1)) && is_integer(at(i + 1)),
        "-v" | "-R" => is_name(at(i + 1)),
        _ => true,
    }
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

fn is_integer(text: &str) -> bool {
    is_digits(text.strip_prefix(['-', '+']).unwrap_or(text))
}

fn is_name(text: &str) -> bool {
    !text.starts_with(|c: char| c.is_ascii_digit()) && !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
