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
    // 解析器會去掉保留字 `!`、`time`；原命令中的片段比所有命令的字詞多，表示有被去掉的，不計入。
    if count_reserved_words(command) > count_reserved_words_in_items(&items) {
        return Err("reserved-word");
    }
    let grouped = items.iter().any(|item| matches!(item, Item::Group(_) | Item::Brace));
    let mut scan = Scan { cwd, home, compound: grouped || count_commands(&items) > 1, reads: Vec::new() };
    scan.items(&items, true)?;
    if scan.reads.is_empty() {
        return Err("no-file"); // 只有 `echo` 之類不讀檔的命令
    }
    Ok(scan.reads)
}

/// 含群組內的命令數。
fn count_commands(items: &[Item]) -> usize {
    let count = |item: &Item| match item {
        Item::Command(_) => 1,
        Item::Group(inner) => count_commands(inner),
        _ => 0,
    };
    items.iter().map(count).sum()
}

struct Scan<'a> {
    cwd: &'a Path,
    home: Option<&'a Path>,
    /// 複合命令；`grep`、`rg` 只在單獨執行時計入。
    compound: bool,
    reads: Vec<FileRead>,
}

impl Scan<'_> {
    /// `top`：不在 `( )` 內。
    fn items(&mut self, items: &[Item], top: bool) -> Result<(), &'static str> {
        for (i, item) in items.iter().enumerate() {
            match item {
                Item::Command(cmd) => self.command(cmd)?,
                Item::Group(inner) => self.items(inner, false)?,
                Item::Op(Op::Seq | Op::And) | Item::Brace | Item::Close => {}
                // 只接受整個命令結尾的 `&`；後面可以有換行。
                Item::Op(Op::Background) if top && items[i + 1..].iter().all(|next| *next == Item::Op(Op::Seq)) => {}
                Item::Op(_) => return Err("unsupported-operator"),
                Item::Open | Item::Branch | Item::Coproc | Item::Function => return Err("unsupported-structure"),
            }
        }
        Ok(())
    }

    fn command(&mut self, cmd: &Simple) -> Result<(), &'static str> {
        if !cmd.subs.is_empty() || cmd.written.heading.is_some() {
            return Err("command-substitution");
        }
        if !cmd.reads.is_empty() || !cmd.writes.is_empty() || !cmd.written.redirects.is_empty() {
            return Err("redirect");
        }
        let (name, rest) = split_env_and_name(cmd)?;
        if rest.iter().any(ShellWord::is_unknown) {
            return Err("variable-or-substitution");
        }
        let (word, first_line) = match name.as_str() {
            "echo" | "printf" | "true" => return Ok(()),
            "cat" | "bat" => (plain_file(rest, &["-n"])?, None),
            "nl" => (plain_file(rest, &[])?, None),
            "head" | "tail" => (head_tail_file(rest)?, None),
            "sed" => {
                let (word, line) = sed_file(rest)?;
                (word, Some(line))
            }
            "grep" | "egrep" | "fgrep" | "rg" if self.compound => return Err("grep-in-compound"),
            "grep" | "egrep" | "fgrep" => (pattern_file(rest, grep_is_option)?, None),
            "rg" => (pattern_file(rest, rg_is_option)?, None),
            _ => return Err("unsupported-command"),
        };
        self.reads.push(FileRead { path: resolve_path(word, self.cwd, self.home)?, first_line });
        Ok(())
    }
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

/// 記下唯一的檔案引數。
fn set_file<'w>(file: &mut Option<&'w ShellWord>, word: &'w ShellWord) -> Result<(), &'static str> {
    match file.replace(word) {
        None => Ok(()),
        Some(_) => Err("multiple-files"),
    }
}

/// 沒有選項，或只有 `allowed` 的選項（`cat`、`bat`、`nl`）。
fn plain_file<'w>(rest: &'w [ShellWord], allowed: &[&str]) -> Result<&'w ShellWord, &'static str> {
    let mut file = None;
    for word in rest {
        let text = word.text();
        if allowed.contains(&text.as_str()) {
            continue;
        }
        if text.starts_with('-') {
            return Err("unsupported-option");
        }
        set_file(&mut file, word)?;
    }
    file.ok_or("no-file")
}

/// `head`、`tail`：`-n 5`、`-n5`、`-5`、`--lines=5`、`--lines 5`。
fn head_tail_file(rest: &[ShellWord]) -> Result<&ShellWord, &'static str> {
    let mut file = None;
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let text = word.text();
        let number = if text == "-n" || text == "--lines" {
            words.next().ok_or("unsupported-option")?.text()
        } else if let Some(number) = ["--lines=", "-n", "-"].iter().find_map(|lead| text.strip_prefix(lead)) {
            number.to_string()
        } else if text.starts_with('+') {
            return Err("unsupported-option");
        } else {
            set_file(&mut file, word)?;
            continue;
        };
        if !is_number(&number) || number.chars().all(|c| c == '0') {
            return Err("unsupported-option");
        }
    }
    file.ok_or("no-file")
}

/// `sed`：須有 `-n` 或 `--quiet`，可加 `-E`，可寫成 `-ne 腳本`；分開寫的 `-e` 不接受。回傳檔案與起始行號。
fn sed_file(rest: &[ShellWord]) -> Result<(&ShellWord, u64), &'static str> {
    let (mut quiet, mut line, mut file) = (false, None, None);
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let text = word.text();
        if text == "--quiet" {
            quiet = true;
        } else if let Some(flags) = text.strip_prefix('-') {
            let script_follows = flags.ends_with('e');
            let letters = flags.strip_suffix('e').unwrap_or(flags);
            if flags.is_empty() || !letters.chars().all(|c| matches!(c, 'n' | 'E')) {
                return Err("unsupported-option");
            }
            quiet |= letters.contains('n');
            if script_follows {
                if !letters.contains('n') || line.is_some() {
                    return Err("unsupported-option");
                }
                line = Some(sed_first_line(&words.next().ok_or("unsupported-sed-script")?.text())?);
            }
        } else if line.is_none() {
            line = Some(sed_first_line(&text)?);
        } else {
            set_file(&mut file, word)?;
        }
    }
    if !quiet {
        return Err("sed-without-n");
    }
    Ok((file.ok_or("no-file")?, line.ok_or("unsupported-sed-script")?))
}

/// 腳本只能是 `5p` 或 `1,5p`；回傳起始行號。
fn sed_first_line(script: &str) -> Result<u64, &'static str> {
    const ERROR: &str = "unsupported-sed-script";
    let range = script.strip_suffix('p').ok_or(ERROR)?;
    let (first, last) = range.split_once(',').unwrap_or((range, range));
    if !is_number(first) || !is_number(last) {
        return Err(ERROR);
    }
    first.parse().map_err(|_| ERROR)
}

/// 只有 ASCII 數字；`+3` 不算。
fn is_number(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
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

/// `grep`、`rg`：樣式加檔案；樣式不含 `\|`。
fn pattern_file(rest: &[ShellWord], is_option: fn(&str) -> bool) -> Result<&ShellWord, &'static str> {
    let (mut pattern, mut file) = (None, None);
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let text = word.text();
        if is_option(&text) {
            if matches!(text.as_str(), "-A" | "-B" | "-C") && !words.next().is_some_and(|n| is_number(&n.text())) {
                return Err("unsupported-option");
            }
        } else if text.starts_with('-') {
            return Err("unsupported-option");
        } else if pattern.is_none() {
            if word.is_wild() {
                return Err("wildcard"); // 可能展開成多個檔名
            }
            if text.contains("\\|") {
                return Err("unsupported-pattern");
            }
            pattern = Some(text);
        } else {
            set_file(&mut file, word)?;
        }
    }
    file.ok_or("no-file")
}

/// 檔案引數的絕對路徑；只有沒加引號的 `~/` 會展開。
fn resolve_path(word: &ShellWord, cwd: &Path, home: Option<&Path>) -> Result<PathBuf, &'static str> {
    if word.is_wild() {
        return Err("wildcard");
    }
    let home = match word.0.as_slice() {
        [tilde, rest @ ..] if tilde.c == '~' && tilde.bare => {
            if rest.first().is_some_and(|next| next.c != '/' || !next.bare) {
                return Err("tilde-user");
            }
            Some(home.ok_or("no-home")?)
        }
        _ => None,
    };
    Ok(path_rules::normalize::absolute(&word.text(), cwd, home))
}

#[cfg(test)]
mod tests;
