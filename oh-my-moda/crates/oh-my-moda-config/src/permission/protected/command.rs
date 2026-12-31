//! Bash 命令的判定：逐段（`walk`）找出檔案指令與重新導向，任一個可能的目錄命中就算。

use std::path::{Path, PathBuf};

use super::check::{brief, shown, Checker};
use super::expand::{components, globs, tilde};
use super::options::{parse, Parsed, Spec};
use super::walk::{State, Visitor};
use super::wrapper::is_assignment;
use super::{later, Hit};
use crate::bash_script::{Ch, ShellWord, Simple};

/// 每種結果各記第一個；關鍵路徑優先回報，因此找到其他結果時不立即停止。
struct Walker<'a> {
    checker: &'a Checker<'a>,
    write: Option<Hit>,
    critical: Option<Hit>,
    unknown: Option<Hit>,
}

/// 判定整個 Bash 命令。
pub(super) fn check(command: &str, checker: &Checker) -> Option<Hit> {
    let mut walker = Walker { checker, write: None, critical: None, unknown: None };
    let unread = later::visit(&mut walker, command, checker.session.shell, checker.cwd, checker.home);
    if walker.critical.is_none() && (unread.removal.is_some() || (unread.command && mentions_removal(command))) {
        walker.critical = Some(Hit::CriticalRemoval(PathBuf::from(command.trim())));
    }
    walker.critical.or(walker.write).or(walker.unknown)
}

/// 命令文字中是否有單獨的 `rm`、`rmdir`（含完整路徑）；只用於無法解析的命令。
fn mentions_removal(command: &str) -> bool {
    let plain: String = command.chars().filter(|c| !matches!(c, '\'' | '"' | '\\')).collect();
    let words = plain.split(|c: char| c.is_whitespace() || ";&|()<>{}`$=,".contains(c));
    words.map(base_name).any(|w| matches!(w.as_str(), "rm" | "rmdir"))
}

/// 指令名稱：去掉目錄，並轉成小寫（macOS 的檔案系統通常不分大小寫）。
pub(in crate::permission) fn base_name(name: &str) -> String {
    name.rsplit('/').next().unwrap_or_default().to_ascii_lowercase()
}

impl Visitor for Walker<'_> {
    fn redirects(&mut self, cmd: &Simple, state: &State) {
        cmd.writes.iter().for_each(|w| self.write(w, state, None));
    }

    fn command(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>) {
        let spec = |short, long| Spec { short, attached: "", long };
        match name {
            "rm" | "rmdir" => {
                let p = parse(args, &spec("", &[]), false);
                // 長選項可縮寫；單獨的 `r` 也可能是 `-r`
                let recursive = name == "rm" && p.flags.iter().any(|f| f == "R" || (!f.is_empty() && "recursive".starts_with(f.as_str())));
                p.operands.iter().for_each(|w| self.remove(w, state, chdir, recursive));
            }
            "mkdir" => parse(args, &spec("m", &["mode"]), false).operands.iter().for_each(|w| self.write(w, state, chdir)),
            "touch" => {
                let p = parse(args, &spec("rdt", &["reference", "date"]), false);
                p.operands.iter().for_each(|w| self.write(w, state, chdir));
            }
            "sed" => {
                let (p, in_place) = sed_files(args);
                if in_place {
                    p.operands.iter().for_each(|w| self.write(w, state, chdir));
                }
            }
            "cp" | "mv" | "ln" => self.copy(name, args, state, chdir),
            _ => {}
        }
    }

    fn opaque(&mut self, cmd: &Simple) {
        if cmd.words.iter().any(|w| mentions_removal(&w.text())) {
            self.critical.get_or_insert(Hit::CriticalRemoval(brief(&cmd.words[cmd.words.len() - 1].text())));
        }
    }

    fn unread(&mut self, script: &str, contents: Option<&str>) {
        if contents.is_none_or(mentions_removal) {
            self.critical.get_or_insert_with(|| Hit::CriticalRemoval(brief(script)));
        }
    }

    fn finished(&self) -> bool {
        self.critical.is_some() // 優先於其他結果
    }
}

/// 命令可能的實際執行目錄。
fn places(state: &State, chdir: Option<&ShellWord>) -> Vec<Option<PathBuf>> {
    state.places(chdir).into_iter().map(|d| d.map(|d| d.real)).collect()
}

impl Walker<'_> {
    fn write(&mut self, word: &ShellWord, state: &State, chdir: Option<&ShellWord>) {
        for dir in places(state, chdir) {
            if self.write.is_none() {
                self.write = self.checker.write(word, dir.as_deref(), state.home.as_deref());
            }
        }
    }

    fn remove(&mut self, word: &ShellWord, state: &State, chdir: Option<&ShellWord>, recursive: bool) {
        if self.finished() {
            return;
        }
        let pwd: Vec<_> = state.dirs.iter().map(|d| d.as_ref().map(|d| d.logical.as_path())).collect();
        let (words, complete) = state.vars.values(word, self.checker.home, &pwd, &state.budgets.targets);
        if !complete {
            self.critical = Some(Hit::CriticalRemoval(brief(&word.text())));
            return;
        }
        if state.vars.has_known_value(word) {
            // 換成固定文字後不是危險目標，仍與其他含變數的目標一樣照一般規則判定
            self.unknown.get_or_insert(Hit::UnknownRemoval(shown(word)));
        }
        // 絕對路徑與目前目錄無關，只判定一次；否則目錄多時 `$PWD` 的次數會成平方
        let (absolute, relative): (Vec<_>, Vec<_>) = words.into_iter().partition(|w| w.0.first().is_some_and(|c| c.c == '/'));
        let dirs = places(state, chdir).into_iter().map(|dir| (dir, &relative));
        for (dir, words) in dirs.chain([(None, &absolute)]) {
            for hit in words.iter().flat_map(|w| self.checker.removal(w, dir.as_deref(), state.home.as_deref(), recursive, state.moved)) {
                let slot = match hit {
                    Hit::CriticalRemoval(_) => &mut self.critical,
                    Hit::ProtectedWrite(_) => &mut self.write,
                    Hit::UnknownRemoval(_) => &mut self.unknown,
                };
                slot.get_or_insert(hit);
            }
        }
    }

    /// cp、ln 的目的地；mv 另含來源。目的地是目錄時，實際寫入「目的地／來源名稱」。
    fn copy(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>) {
        let Some(Copy { sources, dest, into, .. }) = copy_operands(name, args) else { return };
        if name == "mv" {
            sources.iter().for_each(|w| self.write(w, state, chdir));
        }
        self.write(&dest, state, chdir);
        for dir in places(state, chdir) {
            let base = dir.clone().unwrap_or_else(|| PathBuf::from("/"));
            let target = tilde(&dest, state.home.as_deref());
            if !into && !globs(&target, &base).is_some_and(|d| d.iter().any(|d| d.is_dir())) {
                continue;
            }
            for name in sources.iter().flat_map(|s| names_of(&tilde(s, state.home.as_deref()), &base)) {
                let mut full = dest.clone();
                full.0.extend(ShellWord::slash().0);
                full.0.extend(name.chars().map(|c| Ch::new(c, false)));
                if self.write.is_none() {
                    self.write = self.checker.write(&full, dir.as_deref(), state.home.as_deref());
                }
            }
        }
    }
}

/// `cp`、`mv`、`ln` 的引數。
pub(in crate::permission) struct Copy {
    pub sources: Vec<ShellWord>,
    pub dest: ShellWord,
    /// 目的地一定是目錄（`-t`、多個來源、以 `/` 結尾）。
    pub into: bool,
    /// `ln -s`：只建立符號連結。
    pub symbolic: bool,
}

pub(in crate::permission) fn copy_operands(name: &str, args: &[ShellWord]) -> Option<Copy> {
    let mut p = parse(args, &Spec { short: "tS", attached: "", long: &["target-directory", "suffix"] }, false);
    let given = p.value(&["t", "target-directory"]).cloned();
    let into = given.is_some();
    let dest = match given {
        Some(dest) => dest,
        None if name == "ln" && p.operands.len() == 1 => ShellWord(vec![Ch::new('.', false)]),
        None => p.operands.pop()?,
    };
    let into = into || p.operands.len() > 1 || dest.0.last().is_some_and(|c| c.c == '/');
    let symbolic = name == "ln" && p.flags.iter().any(|f| !f.is_empty() && "symbolic".starts_with(f.as_str()));
    Some(Copy { sources: p.operands, dest, into, symbolic })
}

/// `sed` 的選項與檔案引數（已去掉腳本），以及是否直接改寫檔案。
pub(in crate::permission) fn sed_files(args: &[ShellWord]) -> (Parsed, bool) {
    let mut p = parse(args, &Spec { short: "efl", attached: "i", long: &["expression", "file", "line-length"] }, false);
    let in_place = p.flags.iter().any(|f| f.starts_with('i') && "in-place".starts_with(f.as_str()));
    // 沒有 -e、-f 時第一個引數是腳本
    if p.value(&["e", "f", "expression", "file"]).is_none() && !p.operands.is_empty() {
        p.operands.remove(0);
    }
    (p, in_place)
}

/// 來源複製到目錄下之後的名稱；看不出來的略過。
fn names_of(source: &ShellWord, base: &Path) -> Vec<String> {
    let last = components(source).pop().filter(|l| !l.is_unknown());
    let Some(last) = last else { return Vec::new() };
    if !last.is_wild() {
        return Some(last.text()).filter(|n| n != "." && n != "..").into_iter().collect();
    }
    if source.is_unknown() {
        return Vec::new();
    }
    let paths = globs(source, base).unwrap_or_default();
    paths.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).collect()
}

/// 供 `wrapper` 略過開頭的變數設定。
pub(in crate::permission) fn skip_assignments(words: &[ShellWord]) -> &[ShellWord] {
    let n = words.iter().take_while(|w| is_assignment(w)).count();
    &words[n..]
}
