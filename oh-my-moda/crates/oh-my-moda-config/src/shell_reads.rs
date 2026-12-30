//! Bash 命令讀取的檔案（REQ-182 FR-182-04，AC-182-05）。
//!
//! 採正面列舉：只有列出的命令、選項、語法才算「計入讀取」，其餘一律 `Err`。
//! 不影響唯讀判定或權限結果，只決定是否附上規則。

use crate::bash_script::{self, Item, Op, ShellWord, Simple};
use crate::path_rules;
use std::path::{Path, PathBuf};

/// 命令讀取的一個檔案。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRead {
    /// 絕對路徑，不解析符號連結。
    pub path: PathBuf,
    /// `sed` 起始行號；其他命令為 `None`。
    pub first_line: Option<u64>,
}

/// `Err` 是原因類別，供 debug 記錄，不含命令內容。
pub fn files_read(command: &str, cwd: &Path, home: Option<&Path>) -> Result<Vec<FileRead>, &'static str> {
    if command.chars().count() > 10_000 {
        return Err("command-too-long");
    }
    if command.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        return Err("control-character");
    }
    let (items, parsed) = bash_script::parse(command);
    if parsed.is_err() {
        return Err("parse-failed");
    }
    // `!` 與 `time` 作為保留字會被解析器去掉：原命令中以空白與 `;&(){}` 切開
    // 出來的 `!`/`time` 片段數，必須等於所有命令的 `written.words.raw` 中對應片段數；
    // 原命令較多表示有些被當保留字去掉，一律不計入（`! cat f`、`time cat f`）。
    if count_reserved_words(command) > count_reserved_words_in_items(&items) {
        return Err("reserved-word");
    }
    let is_compound = items.iter().any(|i| {
        matches!(
            i,
            Item::Op(_) | Item::Group(_) | Item::Brace | Item::Close | Item::Open | Item::Branch
        )
    }) || items.iter().filter(|i| matches!(i, Item::Command(_))).count() > 1;
    let mut reads = Vec::new();
    for item in &items {
        match item {
            Item::Command(cmd) => check_command(cmd, cwd, home, is_compound, &mut reads)?,
            Item::Op(op) => match op {
                Op::Seq | Op::And => {}
                Op::Or | Op::Pipe => return Err("unsupported-operator"),
                Op::Background => {
                    // 只允許結尾單獨一個 `&`（`cat f &`）；`cat f & cat g` 不計入。
                    if !items.last().is_some_and(|last| std::mem::discriminant(last)
                        == std::mem::discriminant(&Item::Op(Op::Background)))
                    {
                        return Err("unsupported-operator");
                    }
                }
            },
            Item::Group(inner) => {
                for inner_item in inner {
                    match inner_item {
                        Item::Command(cmd) => check_command(cmd, cwd, home, true, &mut reads)?,
                        Item::Op(op) => match op {
                            Op::Seq | Op::And => {}
                            _ => return Err("unsupported-operator"),
                        },
                        _ => return Err("unsupported-structure"),
                    }
                }
            }
            Item::Brace | Item::Close => {}
            Item::Open | Item::Branch | Item::Coproc | Item::Function => return Err("unsupported-structure"),
        }
    }
    Ok(reads)
}

/// 以空白與 `;&(){}` 切開字串，計算恰好是 `!` 或 `time` 的片段數。
fn count_reserved_words(s: &str) -> usize {
    let mut count = 0;
    let mut token = String::new();
    for c in s.chars().chain(std::iter::once(' ')) {
        if matches!(c, ' ' | '\t' | '\n' | ';' | '&' | '(' | ')' | '{' | '}') {
            if token == "!" || token == "time" {
                count += 1;
            }
            token.clear();
        } else {
            token.push(c);
        }
    }
    count
}

/// 所有命令的 `written.words[].raw` 以同樣方式切開，計算 `!`/`time` 片段數。
fn count_reserved_words_in_items(items: &[Item]) -> usize {
    let mut count = 0;
    for item in items {
        match item {
            Item::Command(cmd) => {
                for token in &cmd.written.words {
                    count += count_reserved_words(&token.raw);
                }
            }
            Item::Group(inner) => count += count_reserved_words_in_items(inner),
            _ => {}
        }
    }
    count
}

/// 取得命令名稱（跳過開頭的環境變數指定）與名稱之後的字詞切片。
fn split_env_and_name(cmd: &Simple) -> Result<(String, &[ShellWord]), &'static str> {
    let mut start = 0;
    for word in &cmd.words {
        if !is_env_assignment(word) {
            break;
        }
        if word.is_unknown() {
            return Err("variable-or-substitution");
        }
        start += 1;
    }
    let Some(name_word) = cmd.words.get(start) else {
        return Err("no-command-name");
    };
    let name = name_word.text();
    if name.contains('/') {
        return Err("no-command-name"); // `/bin/cat` 等含路徑的命令不計入
    }
    Ok((name, &cmd.words[start + 1..]))
}

fn is_env_assignment(word: &ShellWord) -> bool {
    let text = word.text();
    let Some(eq) = text.char_indices().find(|(_, c)| *c == '=').map(|(i, _)| i) else {
        return false;
    };
    let name = &text[..eq];
    if name.is_empty()
        || name.chars().next().is_some_and(|c| c.is_ascii_digit())
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return false;
    }
    word.0[..eq].iter().all(|c| c.bare)
}

fn check_command(
    cmd: &Simple,
    cwd: &Path,
    home: Option<&Path>,
    is_compound: bool,
    reads: &mut Vec<FileRead>,
) -> Result<(), &'static str> {
    // 命令替換、複合標題等任何展開一律不計入（A.3）。
    if !cmd.subs.is_empty() || cmd.written.heading.is_some() {
        return Err("command-substitution");
    }
    // 任何重新導向（`<`、`>`、`2>&1` 等）一律不計入。
    if !cmd.reads.is_empty() || !cmd.writes.is_empty() || !cmd.written.redirects.is_empty() {
        return Err("redirect");
    }
    let (name, rest) = split_env_and_name(cmd)?;
    // 引數中的任何展開（`$x`、`$(…)` 等）一律不計入。
    if rest.iter().any(|w| w.is_unknown()) {
        return Err("variable-or-substitution");
    }
    match name.as_str() {
        "echo" | "printf" | "true" => {
            // 複合命令中合法的段落，不讀檔；單獨執行也不讀檔。
            Ok(())
        }
        "cat" | "bat" => check_plain_options(cwd, home, rest, reads, &["-n"]),
        "head" | "tail" => check_head_tail(cwd, home, rest, reads),
        "sed" => check_sed(cwd, home, rest, reads),
        "nl" => check_plain_options(cwd, home, rest, reads, &[]),
        "grep" | "egrep" | "fgrep" => {
            if is_compound {
                return Err("grep-in-compound");
            }
            check_pattern_file(cwd, home, rest, reads, &grep_is_option)
        }
        "rg" => {
            if is_compound {
                return Err("grep-in-compound");
            }
            check_pattern_file(cwd, home, rest, reads, &rg_is_option)
        }
        _ => Err("unsupported-command"),
    }
}

/// 無選項或指定選項的單一檔案命令（`cat`、`bat`、`nl`）。
fn check_plain_options(
    cwd: &Path,
    home: Option<&Path>,
    rest: &[ShellWord],
    reads: &mut Vec<FileRead>,
    allowed: &[&str],
) -> Result<(), &'static str> {
    let mut file = None;
    for word in rest {
        let text = word.text();
        if allowed.iter().any(|o| *o == text) {
            continue;
        }
        if text.starts_with('-') || text.starts_with('+') {
            return Err("unsupported-option");
        }
        if file.is_some() {
            return Err("multiple-files");
        }
        file = Some(resolve_path(word, cwd, home)?);
    }
    let path = file.ok_or("no-file")?;
    reads.push(FileRead { path, first_line: None });
    Ok(())
}

/// `head` / `tail`：`-n 5`、`-n5`、`-5`、`--lines=5`、`--lines 5`，數字為正整數，單一檔案。
fn check_head_tail(
    cwd: &Path,
    home: Option<&Path>,
    rest: &[ShellWord],
    reads: &mut Vec<FileRead>,
) -> Result<(), &'static str> {
    let mut file = None;
    let mut i = 0;
    while i < rest.len() {
        let word = &rest[i];
        let text = word.text();
        if text == "--lines" {
            i += 1;
            let Some(num_word) = rest.get(i) else {
                return Err("missing-number");
            };
            parse_positive_int(num_word.text().as_str())?;
        } else if let Some(rest_s) = text.strip_prefix("--lines=") {
            parse_positive_int(rest_s)?;
        } else if text == "-n" {
            i += 1;
            let Some(num_word) = rest.get(i) else {
                return Err("missing-number");
            };
            parse_positive_int(num_word.text().as_str())?;
        } else if let Some(num_s) = text.strip_prefix("-n") {
            parse_positive_int(num_s)?;
        } else if let Some(num_s) = text.strip_prefix('-') {
            if num_s.is_empty() {
                return Err("unsupported-option");
            }
            parse_positive_int(num_s)?;
        } else if text.starts_with('-') || text.starts_with('+') {
            return Err("unsupported-option");
        } else {
            if file.is_some() {
                return Err("multiple-files");
            }
            file = Some(resolve_path(word, cwd, home)?);
        }
        i += 1;
    }
    let path = file.ok_or("no-file")?;
    reads.push(FileRead { path, first_line: None });
    Ok(())
}

/// `sed`：需 `-n`（或 `--quiet`），可加 `-E`；短選項中 `e` 只能是最後一個字元且要有 `n`；
/// 腳本為 `5p` 或 `1,5p`；分開寫的 `-e` 不接受。
fn check_sed(
    cwd: &Path,
    home: Option<&Path>,
    rest: &[ShellWord],
    reads: &mut Vec<FileRead>,
) -> Result<(), &'static str> {
    let mut has_n = false;
    let mut script = None;
    let mut file = None;
    let mut i = 0;
    while i < rest.len() {
        let word = &rest[i];
        let text = word.text();
        if text == "--quiet" {
            has_n = true;
        } else if let Some(rest_s) = text.strip_prefix('-') {
            if rest_s.is_empty() {
                return Err("unsupported-option");
            }
            let mut seen_n = false;
            let mut seen_e = false;
            for (idx, ch) in rest_s.chars().enumerate() {
                match ch {
                    'n' => seen_n = true,
                    'E' => {}
                    'e' => {
                        if idx != rest_s.len() - 1 {
                            return Err("unsupported-option");
                        }
                        seen_e = true;
                    }
                    _ => return Err("unsupported-option"),
                }
            }
            if seen_e && !seen_n {
                return Err("sed-without-n");
            }
            if seen_n {
                has_n = true;
            }
        } else if script.is_none() {
            if !is_sed_script(&text) {
                return Err("unsupported-sed-script");
            }
            script = Some(text.to_string());
        } else if file.is_none() {
            file = Some(resolve_path(word, cwd, home)?);
        } else {
            return Err("too-many-arguments");
        }
        i += 1;
    }
    if !has_n {
        return Err("sed-without-n");
    }
    let script = script.ok_or("no-sed-script")?;
    let path = file.ok_or("no-file")?;
    let first_line = parse_sed_first_line(&script)?;
    reads.push(FileRead { path, first_line: Some(first_line) });
    Ok(())
}

fn is_sed_script(s: &str) -> bool {
    let Some(s) = s.strip_suffix('p') else { return false };
    let mut parts = s.split(',');
    let Some(first) = parts.next() else { return false };
    if first.is_empty() || !first.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    match parts.next() {
        None => true,
        Some(second) => {
            !second.is_empty()
                && second.chars().all(|c| c.is_ascii_digit())
                && parts.next().is_none()
        }
    }
}

fn parse_sed_first_line(script: &str) -> Result<u64, &'static str> {
    let script = script.strip_suffix('p').ok_or("no-sed-script")?;
    let first = script.split(',').next().unwrap_or(script);
    first.parse::<u64>().map_err(|_| "no-sed-script")
}

/// `grep` / `egrep` / `fgrep` 的選項判定。
fn grep_is_option(text: &str) -> bool {
    if text == "--line-number" || text == "--ignore-case" || text == "--color=never" {
        return true;
    }
    let Some(rest) = text.strip_prefix('-') else {
        return false;
    };
    if rest.is_empty() || rest == "-" {
        return false;
    }
    match rest.chars().next() {
        Some('A' | 'B' | 'C') => {
            let digits = &rest[1..];
            digits.is_empty() || digits.chars().all(|c| c.is_ascii_digit())
        }
        _ => rest
            .chars()
            .all(|c| matches!(c, 'n' | 'i' | 'w' | 'E' | 'F' | 'H' | 'h')),
    }
}

/// `rg` 的選項判定。
fn rg_is_option(text: &str) -> bool {
    if text == "-n" || text == "-i" {
        return true;
    }
    if let Some(rest) = text.strip_prefix('-') {
        if !rest.is_empty() && rest != "-" && rest.chars().next() == Some('A') {
            let digits = &rest[1..];
            return digits.is_empty() || digits.chars().all(|c| c.is_ascii_digit());
        }
    }
    false
}

/// `grep` / `rg`：樣式加檔案；短選項可合併；樣式不含 `\|`；以 `-` 開頭又非列舉選項一律 `Err`。
fn check_pattern_file(
    cwd: &Path,
    home: Option<&Path>,
    rest: &[ShellWord],
    reads: &mut Vec<FileRead>,
    is_option: &dyn Fn(&str) -> bool,
) -> Result<(), &'static str> {
    let mut pattern = None;
    let mut file = None;
    let mut i = 0;
    while i < rest.len() {
        let word = &rest[i];
        let text = word.text();
        if is_option(&text) {
            if matches!(text.as_str(), "-A" | "-B" | "-C") {
                i += 1;
                let Some(num_word) = rest.get(i) else {
                    return Err("missing-number");
                };
                let digits = num_word.text();
                if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
                    return Err("invalid-number");
                }
            }
        } else if text.starts_with('-') {
            return Err("unsupported-option");
        } else if pattern.is_none() {
            pattern = Some(text.to_string());
        } else if file.is_none() {
            file = Some(resolve_path(word, cwd, home)?);
        } else {
            return Err("too-many-arguments");
        }
        i += 1;
    }
    let pattern = pattern.ok_or("no-pattern")?;
    if pattern.contains("\\|") {
        return Err("pattern-contains-pipe");
    }
    let path = file.ok_or("no-file")?;
    reads.push(FileRead { path, first_line: None });
    Ok(())
}

/// 正整數（不含 0、負數、帶符號；`"+3"` 不接受）。
fn parse_positive_int(s: &str) -> Result<u64, &'static str> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return Err("not-positive-integer");
    }
    let n: u64 = s.parse().map_err(|_| "not-positive-integer")?;
    if n == 0 {
        return Err("not-positive-integer");
    }
    Ok(n)
}

/// 解析單一檔案引數：不含展開或未加引號的萬用字元；`~/` 僅首字元為 bare `~` 時展開。
fn resolve_path(word: &ShellWord, cwd: &Path, home: Option<&Path>) -> Result<PathBuf, &'static str> {
    if word.is_unknown() {
        return Err("variable-or-substitution");
    }
    if word.is_wild() {
        return Err("wildcard");
    }
    let text = word.text();
    if text.starts_with('~') {
        let bare = word.0.first().is_some_and(|c| c.c == '~' && c.bare);
        if bare {
            if text.len() == 1 || text.as_bytes()[1] == b'/' {
                let home = home.ok_or("no-home")?;
                return Ok(path_rules::normalize::absolute(text.as_str(), cwd, Some(home)));
            }
            return Err("tilde-user"); // `~user/f`
        }
        // 引號內的 `~` 不展開（例如 `cat "~/f"`）：當成一般相對路徑。
        return Ok(path_rules::normalize::absolute(text.as_str(), cwd, None));
    }
    Ok(path_rules::normalize::absolute(text.as_str(), cwd, home))
}

#[cfg(test)]
mod tests;
