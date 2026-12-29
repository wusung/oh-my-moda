//! SA-323／REQ-298 階段 D（FR-298-10）：`Read(路徑)`、`Edit(路徑)` 的 deny、ask 適用 Bash 檔案指令。
//!
//! [`files`] 列出命令會讀寫的檔案（`commands` 為指令清單），[`restriction`] 逐一交給
//! `path_rules::Restrictions` 判定。每個檔案適用哪一種規則見 `CommandUse`（D-223）。只增加拒絕與詢問：
//! - 無法得知的路徑（變數、萬用字元、`cd` 到未知目錄之後的相對路徑）略過，其餘照常判定（CC C41）。
//! - `cd` 可能失敗時，每個可能的目錄都判定。

use std::path::{Path, PathBuf};

use super::protected::command::{copy_operands, sed_files, Copy};
use super::protected::expand::{braces, tilde};
use super::protected::later;
use super::protected::options::parse;
use super::protected::walk::{Dir, State, Visitor};
use super::{lexical_normalize, resolve::resolve_path};
use crate::bash_script::{Ch, ShellKind, ShellWord, Simple};
use crate::path_rules::{CommandUse, Restrictions, Roots};
use crate::permission_rules::RuleDecision;
use crate::settings::PermissionsSettings;

mod commands;

/// 這次呼叫會寫入檔案（SA-355 B2b 規則產生共用）：`cp`、`mv`、`ln`、`sed` 另有規則，一律視為寫入；
/// 寫入運算元（`Write`）；兩個以上的非選項引數時 `Filter` 的第二個是輸出（`uniq a b`）；
/// 寫入值的選項出現時（`sort -o out`、`sort --output=out`）。唯讀用法（`sort f`、`uniq f`）回 `false`。
pub fn writes_operands(name: &str, args: &[&str]) -> bool {
    if matches!(name, "cp" | "ln" | "mv" | "sed") {
        return true;
    }
    let Some(row) = commands::find(name) else { return false };
    let operands = args.iter().filter(|a| !a.starts_with('-')).count();
    match row.operands {
        commands::Operands::Write => true,
        commands::Operands::Filter if operands >= 2 => true,
        _ => row.writes.iter().any(|opt| args.iter().any(|arg| writes_option(arg, opt))),
    }
}

/// `arg` 是否為寫入值的選項 `opt`：單字母是短選項（可與其他字母併在一起），其餘是長選項（`--opt`、`--opt=…`）。
fn writes_option(arg: &str, opt: &str) -> bool {
    if opt.len() == 1 {
        arg.starts_with('-') && !arg.starts_with("--") && arg[1..].contains(opt)
    } else {
        arg == format!("--{opt}") || arg.starts_with(&format!("--{opt}="))
    }
}

use commands::{Operands, Row};

/// 命令存取的一個檔案：`raw` 是命令中的寫法，`path` 是絕對路徑。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandFile {
    pub usage: CommandUse,
    pub raw: String,
    pub path: PathBuf,
}

/// 命中的規則（只會是 `Deny` 或 `Ask`）與檔案。
#[derive(Debug, Clone, PartialEq)]
pub struct Restriction {
    pub decision: RuleDecision,
    pub path: PathBuf,
}

/// 依檔案規則判定整個命令：deny 優先於 ask，同級取命令中第一個命中的檔案。
/// 沒有檔案規則時不解析命令，也不呼叫 `roots`。
pub fn restriction(
    permissions: &PermissionsSettings,
    shell: ShellKind,
    command: &str,
    cwd: &Path,
    home: Option<&Path>,
    roots: impl FnOnce() -> Roots,
) -> Option<Restriction> {
    let rules = Restrictions::new(permissions, roots)?;
    let mut ask = None;
    for file in files(shell, command, cwd, home) {
        let decision = rules.for_command(file.usage, &file.raw, &file.path);
        match decision {
            RuleDecision::Deny(_) => return Some(Restriction { decision, path: file.path }),
            RuleDecision::Ask(_) if ask.is_none() => ask = Some(Restriction { decision, path: file.path }),
            _ => {}
        }
    }
    ask
}

/// 命令會讀寫、且路徑可以確定的檔案，依命令中的順序。
pub fn files(shell: ShellKind, command: &str, cwd: &Path, home: Option<&Path>) -> Vec<CommandFile> {
    // 語法看不懂時仍判定已解析的部分
    let mut found = Collector { home, files: Vec::new() };
    later::visit(&mut found, command, shell, cwd, home);
    found.files
}

struct Collector<'a> {
    home: Option<&'a Path>,
    files: Vec<CommandFile>,
}

/// 一段命令的執行環境。
#[derive(Clone, Copy)]
struct Place<'a> {
    state: &'a State,
    chdir: Option<&'a ShellWord>,
}

impl Visitor for Collector<'_> {
    fn redirects(&mut self, cmd: &Simple, state: &State) {
        let at = Place { state, chdir: None };
        cmd.reads.iter().for_each(|w| self.add(CommandUse::Read, w, at));
        cmd.writes.iter().for_each(|w| self.add(CommandUse::Write, w, at));
    }

    fn command(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>) {
        let at = Place { state, chdir };
        match name {
            "cp" | "ln" | "mv" => self.copy(name, args, at),
            "sed" => {
                let (p, in_place) = sed_files(args);
                let usage = if in_place { CommandUse::Both } else { CommandUse::Read };
                p.values_of(&["f", "file"]).for_each(|w| self.add(CommandUse::Read, w, at));
                p.operands.iter().for_each(|w| self.add(usage, w, at));
            }
            _ => {
                if let Some(row) = commands::find(name) {
                    self.listed(row, args, at);
                }
            }
        }
    }

    fn opaque(&mut self, _: &Simple) {}
}

impl Collector<'_> {
    /// 清單中的指令。
    fn listed(&mut self, row: &Row, args: &[ShellWord], at: Place) {
        let mut p = parse(args, &row.spec, false);
        p.values_of(row.reads).for_each(|w| self.add(CommandUse::Read, w, at));
        p.values_of(row.writes).for_each(|w| self.add(CommandUse::Write, w, at));
        let here = || ShellWord(vec![Ch::new('.', false)]);
        match row.operands {
            Operands::Script { given_by } if p.value(given_by).is_none() && !p.operands.is_empty() => {
                p.operands.remove(0);
            }
            Operands::List if p.operands.is_empty() => p.operands.push(here()),
            _ => {}
        }
        // `grep -r` 沒有指定檔案時搜尋目前目錄
        let recursive = ["r", "R", "recursive", "dereference-recursive"].iter().any(|f| p.has(f));
        if matches!(row.operands, Operands::Script { .. }) && recursive && p.operands.is_empty() {
            p.operands.push(here());
        }
        for (i, word) in p.operands.iter().enumerate() {
            let usage = match row.operands {
                Operands::Write => CommandUse::Write,
                Operands::Filter if i == 1 => CommandUse::Write,
                _ => CommandUse::Read,
            };
            self.add(usage, word, at);
        }
    }

    /// `cp`、`mv` 的來源適用兩種規則，`ln` 的來源只適用 `Read`（FR-298-10）。目的地是目錄時，
    /// 實際寫入「目的地／來源名稱」。
    fn copy(&mut self, name: &str, args: &[ShellWord], at: Place) {
        let Some(Copy { sources, dest, into, symbolic }) = copy_operands(name, args) else { return };
        // 經符號連結存取時會再判定實際檔案；硬連結之後無法辨識，建立時就要判定
        if symbolic {
            return;
        }
        let usage = if name == "ln" { CommandUse::Read } else { CommandUse::Both };
        sources.iter().for_each(|w| self.add(usage, w, at));
        self.add(CommandUse::Write, &dest, at);
        let names: Vec<_> = sources.iter().flat_map(|s| self.texts(s, at.state)).collect();
        for dir in self.paths(&dest, at).into_iter().map(|(_, path)| path).filter(|path| into || path.is_dir()) {
            for name in names.iter().filter_map(|n| Path::new(n).file_name()) {
                let path = dir.join(name);
                self.push(CommandFile { usage: CommandUse::Write, raw: path.display().to_string(), path });
            }
        }
    }

    fn add(&mut self, usage: CommandUse, word: &ShellWord, at: Place) {
        for (raw, path) in self.paths(word, at) {
            let stdin = raw == "-" && usage == CommandUse::Read;
            if !stdin && !is_stream(&path) {
                self.push(CommandFile { usage, raw, path });
            }
        }
    }

    fn push(&mut self, file: CommandFile) {
        if !self.files.contains(&file) {
            self.files.push(file);
        }
    }

    /// 字詞展開後的文字；含未知內容、萬用字元，或長到不可能是路徑的略過。
    fn texts(&self, word: &ShellWord, state: &State) -> Vec<String> {
        let pwd: Vec<_> = state.dirs.iter().map(|d| d.as_ref().map(|d| d.logical.as_path())).collect();
        let words = braces(word).into_iter().flat_map(|w| state.vars.values(&w, self.home, &pwd, &state.budgets.targets).0);
        let words = words.map(|w| tilde(&w, state.home.as_deref()));
        words.filter(|w| !w.0.is_empty() && !w.is_unknown() && !w.is_wild()).map(|w| w.text()).collect()
    }

    /// （文字, 可能的絕對路徑）。目錄無法得知時只有絕對路徑可以確定。
    fn paths(&self, word: &ShellWord, at: Place) -> Vec<(String, PathBuf)> {
        let root = Dir { logical: "/".into(), real: "/".into() };
        let mut out = Vec::new();
        for text in self.texts(word, at.state) {
            let dirs = if text.starts_with('/') { vec![Some(root.clone())] } else { at.state.places(at.chdir) };
            for dir in dirs.into_iter().flatten() {
                let path = lexical_normalize(&dir.logical.join(&text));
                // 經過連結的目錄中，`..` 依實際位置計算，與字面結果可能是不同的檔案
                let actual = (dir.logical != dir.real || text.split('/').any(|s| s == ".."))
                    .then(|| resolve_path(Path::new(&text), &dir.real))
                    .flatten()
                    .filter(|actual| resolve_path(&path, Path::new("/")).as_ref() != Some(actual));
                out.push((text.clone(), path));
                out.extend(actual.map(|actual| (text.clone(), actual)));
            }
        }
        out
    }
}

/// 終端機、標準輸入輸出與 `/dev/null`：不是檔案，規則不適用，否則 `Edit(//**)` 會擋下 `2>/dev/null`。
fn is_stream(path: &Path) -> bool {
    path.starts_with("/dev/fd") || ["/dev/null", "/dev/stderr", "/dev/stdin", "/dev/stdout", "/dev/tty"].iter().any(|p| path == Path::new(p))
}

#[cfg(all(test, unix))]
mod tests;
