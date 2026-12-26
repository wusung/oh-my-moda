//! 展開的來源：哪個變數，或哪一種命令替換。

use super::{Item, Op, ShellWord, Simple};

/// 一段展開的來源。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Source {
    /// 變數或位置參數；`${!x}`、`${#x}` 的名稱為空。
    Variable { name: String, form: Form },
    /// 命令替換、行程替換、`$((…))`；`prints_dir` 表示輸出是 `pwd` 等命令列印的目錄。
    Command { prints_dir: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Form {
    /// `$x`、`${x}`。
    Plain,
    /// `${x:?}`：空的或未設定時 shell 停止執行。
    Guarded,
    /// 其他運算，值可能與變數不同。
    Modified,
}

impl Source {
    pub(super) fn plain(name: impl Into<String>) -> Self {
        Source::Variable { name: name.into(), form: Form::Plain }
    }

    /// `${…}` 括號內的文字。
    pub(super) fn braced(inner: &str) -> Self {
        let first = inner.chars().next().unwrap_or_default();
        let end = if first.is_ascii_digit() {
            inner.find(|c: char| !c.is_ascii_digit()).unwrap_or(inner.len())
        } else if first.is_ascii_alphabetic() || first == '_' {
            inner.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(inner.len())
        } else if inner.len() > 1 && matches!(first, '!' | '#') {
            0
        } else {
            first.len_utf8().min(inner.len())
        };
        let (name, rest) = inner.split_at(end);
        let form = match rest {
            "" => Form::Plain,
            _ if rest.starts_with(":?") && !name.is_empty() => Form::Guarded,
            _ => Form::Modified,
        };
        Source::Variable { name: name.to_string(), form }
    }

    pub(super) fn command(items: &[Item]) -> Self {
        Source::Command { prints_dir: prints_directory(items) }
    }
}

/// 輸出是否為 `pwd` 或 `git rev-parse --show-toplevel` 列印的目錄；接到管線的不算。
fn prints_directory(items: &[Item]) -> bool {
    items.iter().enumerate().any(|(i, item)| {
        !matches!(items.get(i + 1), Some(Item::Op(Op::Pipe)))
            && match item {
                Item::Command(cmd) => command_prints_directory(cmd),
                Item::Group(inner) => prints_directory(inner),
                _ => false,
            }
    })
}

fn command_prints_directory(cmd: &Simple) -> bool {
    let words: Vec<String> = cmd.words.iter().map(ShellWord::text).collect();
    let mut rest = words.iter().skip_while(|w| w.contains('=') || matches!(w.as_str(), "command" | "builtin"));
    match rest.next().and_then(|w| w.rsplit('/').next()) {
        Some("pwd") => true,
        Some("git") => words.iter().any(|w| w == "rev-parse") && words.iter().any(|w| w == "--show-toplevel"),
        _ => false,
    }
}
