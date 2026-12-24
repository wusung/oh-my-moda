//! 引數已證明沒有副作用的 shell 內建命令：不寫檔，也不改變變數、目錄或其他 shell 狀態。
//!
//! 唯讀判定與帶範圍的 allow 規則共用這一份；白名單，看不懂的一律不算。只看寫法，不檢查路徑。
//! 引數本身的展開（算術、陣列索引…）由呼叫端先排除。

use super::Checked;
use crate::bash_script::{ShellWord, UNKNOWN};
use crate::terminal_chars::is_hidden;

pub(crate) fn check(name: &str, args: &[ShellWord]) -> Checked {
    if args.iter().any(|a| a.0.iter().any(|ch| is_hidden(ch.c) && ch.c != UNKNOWN)) {
        return Err("control or invisible character".to_string());
    }
    match name {
        ":" | "echo" | "false" | "true" | "type" => Ok(()),
        "[" => test(closed(args, "]")?),
        "[[" => conditional(closed(args, "]]")?),
        "printf" => printf(args),
        // `bash --posix` 的 `pwd -P` 會改寫 PWD
        "pwd" if args.is_empty() => Ok(()),
        "test" => test(args),
        _ => Err(format!("{name} is not a builtin without side effects")),
    }
}

/// 去掉結尾的 `]` 或 `]]`。
pub(super) fn closed<'a>(args: &'a [ShellWord], end: &str) -> Checked<&'a [ShellWord]> {
    match args.split_last() {
        Some((last, rest)) if last.text() == end => Ok(rest),
        _ => Err(format!("missing {end}")),
    }
}

/// `printf`：`-v` 與 `%n` 會設定變數。格式必須是固定文字，而且只含列出的寫法。
fn printf(args: &[ShellWord]) -> Checked {
    let args = match args.first() {
        Some(first) if first.text() == "--" => &args[1..],
        Some(first) if first.text().starts_with('-') => return Err("printf with an option".to_string()),
        _ => args,
    };
    let Some(format) = args.first() else { return Ok(()) };
    if format.is_wild() || format.0.iter().any(|ch| ch.c == UNKNOWN || ch.source.is_some()) {
        return Err("printf format is not a fixed text".to_string());
    }
    let text = format.text();
    let mut rest = text.as_str();
    while let Some(at) = rest.find(['%', '\\']) {
        let after = &rest[at + 1..];
        let known = if rest[at..].starts_with('%') { conversion(after) } else { escape(after) };
        rest = known.ok_or_else(|| format!("printf format {text}"))?;
    }
    Ok(())
}

/// `%` 之後的部分：旗標、寬度、精度與轉換字元；回傳其後的文字。
fn conversion(text: &str) -> Option<&str> {
    if let Some(rest) = text.strip_prefix('%') {
        return Some(rest);
    }
    let digits = |s: &'_ str| s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let text = text.trim_start_matches(['-', '+', ' ', '#', '0', '\'']);
    let text = &text[digits(text)..];
    let text = text.strip_prefix('.').map_or(text, |precision| &precision[digits(precision)..]);
    text.strip_prefix(|c| "sdiuxXoceEfFgGaAb".contains(c))
}

/// `\` 之後的部分。dash 先轉換跳脫再讀格式，所以不接受可能變成 `%` 的八進位，也不接受 `\x`、`\u`。
fn escape(text: &str) -> Option<&str> {
    let octal = text.chars().take(4).take_while(|c| c.is_digit(8)).count();
    if octal == 0 {
        return text.strip_prefix(['a', 'b', 'e', 'f', 'n', 'r', 't', 'v', '\\', '"', '\'']);
    }
    // 各 shell 讀取的位數不同，每一種都不得是 `%`
    let percent = (1..=octal).any(|n| u32::from_str_radix(&text[..n], 8).is_ok_and(|v| v & 0xff == u32::from('%')));
    (!percent).then(|| &text[octal..])
}

/// `test`、`[`：bash 的 `-v`、`-R` 會計算陣列索引，只接受列出的運算子。
fn test(args: &[ShellWord]) -> Checked {
    const OPERATORS: [&str; 32] = [
        "-G", "-L", "-O", "-S", "-a", "-b", "-c", "-d", "-e", "-ef", "-eq", "-f", "-g", "-ge", "-gt", "-h", "-k", "-le", "-lt", "-n", "-ne", "-nt",
        "-o", "-ot", "-p", "-r", "-s", "-t", "-u", "-w", "-x", "-z",
    ];
    for arg in args {
        let text = arg.text();
        // 萬用字元可能展開成運算子
        let odd = text.starts_with('-') && text.contains(|c: char| c.is_alphabetic() || c == UNKNOWN) && !OPERATORS.contains(&text.as_str());
        if odd || arg.is_wild() {
            return Err(format!("test {text}"));
        }
    }
    Ok(())
}

/// `[[ … ]]`：只接受單一條件，而且不是會計算算術的比較（`-eq`、`-v`、`-t`…）。
fn conditional(args: &[ShellWord]) -> Checked {
    const UNARY: [&str; 19] =
        ["-G", "-L", "-O", "-S", "-b", "-c", "-d", "-e", "-f", "-g", "-h", "-k", "-n", "-p", "-r", "-s", "-w", "-x", "-z"];
    const BINARY: [&str; 6] = ["!=", "-ef", "-nt", "-ot", "=", "=="];
    let texts: Vec<String> = args.iter().map(ShellWord::text).collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let known = match texts.strip_prefix(&["!"]).unwrap_or(&texts) {
        [_] => true,
        [operator, _] => UNARY.contains(operator),
        [_, operator, _] => BINARY.contains(operator),
        _ => false,
    };
    if known { Ok(()) } else { Err(format!("[[ {}", texts.join(" "))) }
}
