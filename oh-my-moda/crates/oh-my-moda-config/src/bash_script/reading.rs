//! 執行命令的 shell，以及同一個命令的各種解讀（D-225，REQ-320 FR-320-08）。

use super::leading::{indexes, Indexes};
use super::word::operator_is_swallowed;
use super::{is_brace_substitution, parse_as, Broken, Item};

/// 執行命令的 shell。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ShellKind {
    /// 確定由 bash 執行（不是 POSIX 模式）。
    Bash,
    /// 系統的 `sh`：可能是 dash，也可能是 bash，兩種解讀都要算。不確定時用這個，較嚴。
    #[default]
    Sh,
}

/// 解析時採用的語法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    Bash,
    /// `$'…'` 是 `$` 後面接單引號字串；`[[` 是一般命令；沒有 `$[ … ]`。
    Dash,
}

impl ShellKind {
    /// 執行 `name -c 腳本` 的 shell；`options` 是腳本之前的選項。`bash --posix`、`bash -o posix` 的語法不同。
    pub(crate) fn of_script(name: &str, options: &[&str]) -> Self {
        if name == "bash" && !options.iter().any(|option| option.contains("posix")) {
            ShellKind::Bash
        } else {
            ShellKind::Sh
        }
    }

    fn dialects(self) -> &'static [Dialect] {
        match self {
            ShellKind::Bash => &[Dialect::Bash],
            ShellKind::Sh => &[Dialect::Bash, Dialect::Dash],
        }
    }
}

/// 解析一次所用的語法：哪一種 shell，以及陣列索引的讀法。
#[derive(Debug, Clone, Copy)]
pub(super) struct Syntax {
    pub dialect: Dialect,
    pub indexes: Indexes,
}

impl From<Dialect> for Syntax {
    fn from(dialect: Dialect) -> Self {
        Self { dialect, indexes: Indexes::Grammar }
    }
}

/// 命令的一種解讀。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub items: Vec<Item>,
    pub parsed: Result<(), Broken>,
}

/// `shell` 對 `command` 可能的解讀；第一個是 bash 的，結果相同的只列一次。
///
/// 所有解讀都要判定：任一種符合就限制，全部符合才放行。
pub fn readings(command: &str, shell: ShellKind) -> Vec<Reading> {
    let indexes = indexes(command);
    // bash 5.2 以前與 dash 都沒有 `${ 命令; }`，讀成一般的 `${…}`
    let old = command.match_indices("${").any(|(at, _)| is_brace_substitution(&command[at..]));
    let dialects = if old { ShellKind::Sh.dialects() } else { shell.dialects() };
    let differs = old
        || indexes.len() > 1 || ["$'", "$[", "[[", "(("].iter().any(|s| command.contains(s))
        || command.match_indices("${").any(|(at, _)| operator_is_swallowed(command[at + 2..].chars()));
    let mut out: Vec<Reading> = Vec::new();
    for dialect in dialects {
        let syntaxes = match dialect {
            Dialect::Bash => indexes,
            Dialect::Dash if differs => &[Indexes::Grammar],
            Dialect::Dash => &[],
        };
        for indexes in syntaxes {
            let (items, parsed) = parse_as(command, Syntax { dialect: *dialect, indexes: *indexes });
            let reading = Reading { items, parsed };
            if !out.contains(&reading) {
                out.push(reading);
            }
        }
    }
    out
}
