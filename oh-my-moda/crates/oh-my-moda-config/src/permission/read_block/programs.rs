//! `awk`、`sed` 寫在命令列上的程式：可能讀檔或執行命令時要詢問。腳本檔（`-f`）的內容不分析。

use crate::bash_script::ShellWord;
use crate::permission::protected::options::{parse, Spec};

/// 程式內容是否看得出、且確定不讀其他檔案也不執行命令。
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Program {
    Safe,
    Risky,
    /// 含無法得知的內容。
    Unknown,
}

pub(super) fn check(name: &str, args: &[ShellWord]) -> Program {
    let sed = name == "sed";
    let spec = if sed {
        Spec { short: "efl", attached: "i", long: &["expression", "file", "line-length"] }
    } else {
        awk_spec()
    };
    let p = parse(args, &spec, false);
    // 腳本檔由標準輸入讀入
    if p.values_of(&["f", "file"]).any(|w| w.text() == "-") {
        return Program::Risky;
    }
    let mut programs: Vec<_> = p.values_of(&["e", "expression", "source"]).collect();
    if programs.is_empty() && p.value(&["f", "file", "E", "exec"]).is_none() {
        programs.extend(p.operands.first());
    }
    if programs.iter().any(|w| w.is_unknown()) {
        return Program::Unknown;
    }
    let safe = |w: &&ShellWord| if sed { sed_is_safe(&w.text()) } else { awk_is_safe(&w.text()) };
    if programs.iter().all(safe) { Program::Safe } else { Program::Risky }
}

/// 含 `gawk` 的 `-E`、`--exec`。
pub(super) fn awk_spec() -> Spec {
    Spec { short: "EFefilv", attached: "", long: &["assign", "exec", "field-separator", "file", "include", "source"] }
}

/// `@` 涵蓋 `@include`、`@load` 與間接呼叫；改寫 `ARGV` 可讀任意檔案。
fn awk_is_safe(program: &str) -> bool {
    let program = program.replace("||", " ");
    !["getline", "system", "|", "@", "ARGV", "ARGC"].iter().any(|risk| program.contains(risk))
}

/// 允許清單：位址加 `p`、`d`、`q`、`=`，或不帶 `e`、`w` 旗標的 `s`。
fn sed_is_safe(script: &str) -> bool {
    let mut rest = script;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ';');
        if rest.is_empty() {
            return true;
        }
        let Some(after) = sed_command(rest) else { return false };
        rest = after.trim_start_matches([' ', '\t']);
        if !(rest.is_empty() || rest.starts_with([';', '\n'])) {
            return false;
        }
    }
}

/// 一個命令之後剩下的部分。
fn sed_command(text: &str) -> Option<&str> {
    let mut rest = address(text)?;
    if let Some(second) = rest.strip_prefix(',') {
        rest = address(second.trim_start_matches(['+', '~']))?;
    }
    rest = rest.trim_start_matches([' ', '\t', '!']);
    let mut chars = rest.chars();
    match chars.next()? {
        'p' | 'd' | '=' => Some(chars.as_str()),
        'q' => Some(chars.as_str().trim_start_matches(|c: char| c.is_ascii_digit())),
        's' => {
            let delimiter = chars.next().filter(|c| !matches!(c, '\n' | '\\'))?;
            let flags = section(section(chars.as_str(), delimiter)?, delimiter)?;
            Some(flags.trim_start_matches(|c: char| c.is_ascii_digit() || "gpiImM".contains(c)))
        }
        _ => None,
    }
}

/// 略過位址；沒有位址時原樣回傳。
fn address(text: &str) -> Option<&str> {
    match text.strip_prefix('/') {
        Some(regex) => Some(section(regex, '/')?.trim_start_matches(['I', 'M'])),
        None => Some(text.trim_start_matches(|c: char| c.is_ascii_digit() || c == '$' || c == '~')),
    }
}

/// 到下一個沒有跳脫的 `delimiter` 之後。
fn section(text: &str, delimiter: char) -> Option<&str> {
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == delimiter {
            return Some(chars.as_str());
        }
    }
    None
}
