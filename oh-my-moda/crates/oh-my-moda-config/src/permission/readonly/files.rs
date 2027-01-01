//! 路徑、萬用字元與檔案規則（FR-304-10、11、19）。

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{locate, Checked, Place};
use crate::bash_script::ShellWord;
use crate::path_rules::CommandUse;
use crate::permission::resolve::resolve_path;
use crate::permission::{lexical_normalize, path_within};
use crate::permission_rules::RuleDecision;

/// 單次判定最多檢查的路徑與目錄項目數；超過時不判定。
const MAX_ENTRIES: usize = 10_000;

/// 路徑最多幾層；逐層解析的時間隨層數平方增加，超過時不判定（NFR-304-01）。
const MAX_DEPTH: usize = 40;

/// 某一段命令執行時的目錄。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Dir {
    /// 實際位置。
    pub path: PathBuf,
    /// shell 記住的路徑經過符號連結；此時 `cd ..` 的結果與實際位置不同。
    pub linked: bool,
}

pub(super) struct Scope<'a> {
    pub place: &'a Place<'a>,
    pub dir: Dir,
    checked: Cell<usize>,
    /// 這次判定中已確認位置的命令；不跨判定保留。
    located: RefCell<HashSet<String>>,
}

impl<'a> Scope<'a> {
    pub fn new(place: &'a Place<'a>) -> Self {
        let linked = place.vars.get("PWD").is_some_and(|pwd| Path::new(pwd) != place.cwd);
        Self { place, dir: Dir { path: place.cwd.to_path_buf(), linked }, checked: Cell::new(0), located: RefCell::default() }
    }

    /// 命令執行的檔案在工作目錄外。
    pub fn outside(&self, name: &str) -> Checked {
        if !self.located.borrow().contains(name) {
            locate::outside(name, self.place)?;
            self.located.borrow_mut().insert(name.to_string());
        }
        Ok(())
    }

    fn count(&self) -> Checked {
        self.checked.set(self.checked.get() + 1);
        if self.checked.get() > MAX_ENTRIES { Err("too many files to check".to_string()) } else { Ok(()) }
    }

    /// 路徑的實際位置在工作目錄內，而且是一般檔案、目錄或不存在。回傳實際位置。
    pub fn path(&self, text: &str) -> Checked<PathBuf> {
        self.count()?;
        if text.split('/').count() > MAX_DEPTH {
            return Err(format!("a path has more than {MAX_DEPTH} levels"));
        }
        if self.place.changed {
            return Err(format!("{text} may have been changed by an earlier command"));
        }
        let actual = resolve_path(Path::new(text), &self.dir.path).ok_or_else(|| format!("{text} cannot be resolved"))?;
        // blockReadsOutsideWorkingDirectories 未開啟時，僅 plan 模式不限制路徑必須在工作目錄內（SA-437）；
        // 其他模式照舊限制，readonly 判定只減少詢問，不是安全邊界。
        let enforce_boundary = self.place.block_reads || !self.place.plan_mode;
        if enforce_boundary && !self.place.dirs.iter().any(|d| path_within(&actual, d)) {
            return Err(format!("{text} is outside the working directory"));
        }
        match std::fs::symlink_metadata(&actual) {
            Ok(meta) if !(meta.is_file() || meta.is_dir()) => Err(format!("{text} is not a regular file")),
            _ => Ok(actual),
        }
    }

    /// 同上，而且命令會讀取它的內容：不得命中 deny、ask 的 `Read(路徑)`。
    pub fn content(&self, text: &str) -> Checked {
        let actual = self.path(text)?;
        let Some(rules) = self.place.rules else { return Ok(()) };
        let asked = lexical_normalize(&self.dir.path.join(text));
        let free = |path: &Path| rules.for_command(CommandUse::Read, text, path) == RuleDecision::Unmatched;
        if free(&asked) && (asked == actual || free(&actual)) { Ok(()) } else { Err(format!("a Read rule covers {text}")) }
    }

    /// 命令會讀取這個目錄下的所有檔案：不得有 `Read(路徑)` 規則可能涵蓋其中的檔案。
    pub fn tree(&self, text: &str) -> Checked {
        let actual = self.path(text)?;
        let asked = lexical_normalize(&self.dir.path.join(text));
        let covered = self.place.rules.is_some_and(|r| r.may_read_below(&asked) || r.may_read_below(&actual));
        if covered || self.place.unclear_rules { Err(format!("a Read rule may cover files below {text}")) } else { Ok(()) }
    }

    /// 命令會開啟目錄中的檔案並跟隨符號連結（`diff`）：逐一檢查每個項目。
    pub fn followed_tree(&self, text: &str, recursive: bool) -> Checked {
        self.tree(text)?;
        let mut pending = vec![self.path(text)?];
        while let Some(dir) = pending.pop() {
            for entry in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
                let path = entry.map_err(|e| e.to_string())?.path();
                let text = path.to_str().ok_or("file name is not UTF-8")?;
                self.content(text)?;
                if recursive && path.is_dir() {
                    if path.is_symlink() {
                        return Err(format!("{text} is a link to a directory"));
                    }
                    pending.push(path);
                }
            }
        }
        Ok(())
    }

    /// 萬用字元可能展開成的所有路徑；寧可多算（`[…]` 之後的部分一律視為 `*`）。
    pub fn expand(&self, word: &ShellWord) -> Checked<Vec<String>> {
        let chars: Vec<(char, bool)> = word.0.iter().map(|c| (c.c, c.bare)).collect();
        let parts: Vec<&[(char, bool)]> = chars.split(|(c, _)| *c == '/').collect();
        let mut found = vec![String::new()];
        for (i, part) in parts.iter().enumerate() {
            let slash = if i + 1 < parts.len() { "/" } else { "" };
            if !part.iter().any(|(c, bare)| *bare && matches!(c, '*' | '?' | '[')) {
                let text: String = part.iter().map(|(c, _)| *c).collect();
                for prefix in &mut found {
                    self.count()?;
                    prefix.push_str(&text);
                    prefix.push_str(slash);
                }
                continue;
            }
            let mut next = Vec::new();
            for prefix in &found {
                for name in self.entries(prefix, part.first().is_some_and(|(c, _)| *c == '.'))? {
                    if matches(part, &name) {
                        next.push(format!("{prefix}{name}{slash}"));
                    }
                }
            }
            found = next;
        }
        Ok(found)
    }

    /// 目錄中的名稱；`hidden` 時只列 `.` 開頭的，並含 `.` 與 `..`。
    fn entries(&self, prefix: &str, hidden: bool) -> Checked<Vec<String>> {
        let dir = self.path(if prefix.is_empty() { "." } else { prefix })?;
        let mut names = if hidden { vec![".".to_string(), "..".to_string()] } else { Vec::new() };
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return Ok(Vec::new()),
            Err(e) => return Err(format!("{}: {e}", dir.display())),
        };
        for entry in entries {
            self.count()?;
            let name = entry.map_err(|e| e.to_string())?.file_name();
            let name = name.to_str().ok_or("file name is not UTF-8")?;
            if name.starts_with('.') == hidden {
                names.push(name.to_string());
            }
        }
        Ok(names)
    }
}

/// 單一名稱是否可能符合。
fn matches(pattern: &[(char, bool)], name: &str) -> bool {
    #[derive(PartialEq)]
    enum Part {
        Char(char),
        One,
        Any,
    }
    let mut parts = Vec::new();
    for (c, bare) in pattern {
        let part = match (c, bare) {
            ('*', true) => Part::Any,
            // 非 UTF-8 語系中一個字元可能是多個 `?`
            ('?', true) if !name.is_ascii() => Part::Any,
            ('?', true) => Part::One,
            ('[', true) => {
                parts.push(Part::Any);
                break;
            }
            (c, _) => Part::Char(*c),
        };
        if part != Part::Any || parts.last() != Some(&Part::Any) {
            parts.push(part);
        }
    }
    let name: Vec<char> = name.chars().collect();
    // 回到最近一個 `*`，讓它多吃一個字元
    let (mut p, mut n, mut star) = (0, 0, None);
    while n < name.len() {
        match parts.get(p) {
            Some(Part::Any) => {
                star = Some((p, n));
                p += 1;
            }
            Some(part) if *part == Part::One || *part == Part::Char(name[n]) => (p, n) = (p + 1, n + 1),
            _ => {
                let Some((at, from)) = star else { return false };
                star = Some((at, from + 1));
                (p, n) = (at + 1, from + 1);
            }
        }
    }
    parts[p..].iter().all(|part| *part == Part::Any)
}
