//! acceptEdits 自動放行 sed 的條件（D-140）：選項與腳本都看得懂，且不執行命令、不讀寫
//! 命令列以外的檔案。以 GNU sed 的語法為準；檔案引數的範圍由 `fs_command` 檢查。

use super::fs_command::Piece;

mod script;

/// GNU sed 的長選項；`Kind` 決定能否放行。
const LONG_OPTIONS: &[(&str, Kind)] = &[
    ("binary", Kind::Refused),
    ("debug", Kind::Refused),
    ("expression", Kind::Script),
    ("file", Kind::Refused),
    ("follow-symlinks", Kind::Flag),
    ("help", Kind::Refused),
    ("in-place", Kind::InPlace),
    ("line-length", Kind::Refused),
    ("null-data", Kind::Flag),
    ("posix", Kind::Refused),
    ("quiet", Kind::Flag),
    ("regexp-extended", Kind::Flag),
    ("sandbox", Kind::Flag),
    ("separate", Kind::Flag),
    ("silent", Kind::Flag),
    ("unbuffered", Kind::Flag),
    ("version", Kind::Refused),
    ("zero-terminated", Kind::Flag),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Flag,
    Script,
    InPlace,
    Refused,
}

/// 完整名稱或唯一的縮寫（同 getopt_long）；有歧義或不認得回 `None`。
fn long_option(name: &str) -> Option<Kind> {
    if let Some((_, kind)) = LONG_OPTIONS.iter().find(|(n, _)| *n == name) {
        return Some(*kind);
    }
    let mut matches = LONG_OPTIONS.iter().filter(|(n, _)| n.starts_with(name));
    match (matches.next(), matches.next()) {
        (Some((_, kind)), None) => Some(*kind),
        _ => None,
    }
}

/// 備份字尾含 `/` 或 `*` 時，sed 會把備份寫到其他路徑。
fn suffix_ok(suffix: &str) -> bool {
    !suffix.contains(['/', '*'])
}

/// 腳本字詞的內容；開頭是未加引號的 `~` 時 shell 會改寫內容，回 `None`。
fn script_text(piece: Piece) -> Option<String> {
    (!piece.tilde()).then(|| piece.text.to_string())
}

/// 取出全部腳本；`None` 表示有看不懂或不放行的選項。
fn scripts(args: &[Piece]) -> Option<Vec<String>> {
    let mut scripts = Vec::new();
    let mut first_operand = None;
    let mut it = args.iter().copied();
    while let Some(arg) = it.next() {
        if arg.text == "--" {
            first_operand = first_operand.or(it.next());
            break;
        }
        if !arg.text.starts_with('-') || arg.text == "-" {
            first_operand = first_operand.or(Some(arg));
            continue;
        }
        if let Some(long) = arg.text.strip_prefix("--") {
            let (name, value) = match long.find('=') {
                Some(i) => (&long[..i], Some(arg.from(2 + i + 1))),
                None => (long, None),
            };
            match (long_option(name)?, value) {
                (Kind::Flag, None) | (Kind::InPlace, None) => {}
                (Kind::InPlace, Some(v)) if suffix_ok(v.text) => {}
                (Kind::Script, v) => scripts.push(script_text(v.or_else(|| it.next())?)?),
                _ => return None,
            }
            continue;
        }
        for (i, c) in arg.text.char_indices().skip(1) {
            let rest = arg.from(i + c.len_utf8());
            match c {
                'n' | 'r' | 'E' | 's' | 'u' | 'z' => {}
                'e' => {
                    let value = if rest.text.is_empty() { it.next()? } else { rest };
                    scripts.push(script_text(value)?);
                    break;
                }
                'i' if suffix_ok(rest.text) => break,
                _ => return None,
            }
        }
    }
    if scripts.is_empty() {
        scripts.push(script_text(first_operand?)?);
    }
    Some(scripts)
}

/// `args`（不含指令名稱）是否確定只讀寫命令列上的檔案、不執行其他命令。
pub(super) fn is_safe(args: &[Piece]) -> bool {
    // 多個 -e 以換行相接，前一段結尾的反斜線會延續到下一段，須合併後再掃描
    scripts(args).is_some_and(|s| script::is_safe(&s.join("\n")))
}

#[cfg(test)]
mod tests;
