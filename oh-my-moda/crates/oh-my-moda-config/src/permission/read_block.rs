//! SA-437／REQ-172：`blockReadsOutsideWorkingDirectories` 生效時，Bash 命令是否要先詢問。
//!
//! [`judge`] 只回答「這個命令為什麼不能直接執行」；各權限模式如何處理由呼叫端決定。
//! - `structure`：寫法本身無法檢查（子 shell、群組、命令替換…）。
//! - `words`：逐段命令讀哪些檔案；`commands`：讀檔命令表，以及哪些引數算路徑。
//!
//! 不分析腳本檔的內容。與 `bash_files` 不同：判定不了的寫法一律要詢問。

use std::fmt;
use std::path::{Path, PathBuf};

use super::protected::later;
use crate::bash_script::{readings, ShellKind};

mod commands;
mod programs;
mod structure;
mod words;

const KEY: &str = "permissions.blockReadsOutsideWorkingDirectories";

/// 要詢問的原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// 讀檔命令讀取範圍外的路徑。
    Outside(PathBuf),
    /// 其他程式在命令列寫出範圍外的路徑。
    Named { program: String, path: PathBuf },
    /// 無法檢查會讀哪些檔案。
    Unanalyzable(Construct),
}

/// 無法檢查的寫法。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Construct {
    Unparsed,
    Subshell,
    Group,
    Nested,
    Quoted,
    Variable,
    /// `source`、`.`、`eval`；內容為命令名稱。
    Runs(String),
    /// `find` 的 `-exec`、`-ok`。
    FindExec,
    /// 行內程式；內容為程式名稱。
    Inline(String),
    MultipleCd,
    UnknownDirectory,
    Wildcard,
    /// 同一命令建立連結又讀檔。
    LinkThenRead,
    /// 要讀的檔案執行時才決定（`xargs`、`--files0-from`、`env -S`）。
    Indirect,
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Why::Outside(_) => write!(
                f,
                "Reads outside the working directories are blocked ({KEY}). Add the directory with /add-dir, or remove that setting and restart ommd."
            ),
            Why::Named { program, path } => write!(
                f,
                "{program} names '{}', outside the working directories, which the read block does not allow without asking ({KEY})",
                path.display()
            ),
            Why::Unanalyzable(construct) => {
                write!(f, "{construct}; under the read block ({KEY}) a command the shell parser cannot analyze asks the person")
            }
        }
    }
}

impl fmt::Display for Construct {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let what = match self {
            Construct::Subshell => return f.write_str("A subshell cannot be checked against the read block"),
            Construct::Inline(program) => {
                return write!(f, "{program} runs inline code, which cannot be checked against the read block")
            }
            Construct::Runs(command) => return write!(f, "'{command}' can run other commands, which can't be checked before it runs"),
            Construct::FindExec => {
                return f.write_str("find with '-exec' can run commands or change or delete files, so a general rule for find doesn't cover it")
            }
            Construct::Unparsed => "Part of this command",
            Construct::Group => "A group in braces or double parentheses in this command",
            Construct::Nested => "A nested command in this command",
            Construct::Quoted => "Quoted text in this command",
            Construct::Variable => "A variable in this command",
            Construct::MultipleCd => "More than one directory change in this command",
            Construct::UnknownDirectory => "The directory this command runs in",
            Construct::Wildcard => "A wildcard in this command",
            Construct::LinkThenRead => "A link created by this command",
            Construct::Indirect => "A file list built while this command runs",
        };
        write!(f, "{what} can't be checked before it runs")
    }
}

/// `inside` 回答一個絕對路徑（可能含連結與 `..`）實際上是否在可讀範圍內。
pub fn judge(shell: ShellKind, command: &str, cwd: &Path, home: Option<&Path>, inside: &dyn Fn(&Path) -> bool) -> Option<Why> {
    for reading in readings(command, shell) {
        if reading.parsed.is_err() {
            return Some(Why::Unanalyzable(Construct::Unparsed));
        }
        if let Some(construct) = structure::check(&reading.items) {
            return Some(Why::Unanalyzable(construct));
        }
    }
    let mut judge = words::Judge::new(home, inside);
    let unread = later::visit(&mut judge, command, shell, cwd, home);
    judge.finish().or(unread.command.then_some(Why::Unanalyzable(Construct::Unparsed)))
}

#[cfg(all(test, unix))]
mod tests;
