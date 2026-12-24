//! 單一路徑的判定：受保護路徑（FR-289-05 c）與關鍵路徑（f）。

use std::cell::OnceCell;
use std::path::{Path, PathBuf};

use super::expand::{braces, components, globs, matches, matches_everything, tilde};
use super::names::{self, Worktrees};
use super::unknown::lists_below_variable;
use super::wild::is_unpredictable;
use super::{Hit, Session};
use crate::bash_script::{ShellWord, UNKNOWN};
use crate::permission::lexical_normalize;
use crate::permission::resolve::resolve_path;

/// 判定所需的環境；`cwd` 是 session 的目前目錄，不隨命令中的 `cd` 改變。
pub(super) struct Checker<'a> {
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
    pub session: &'a Session,
    /// 家目錄與 cwd 的兩種寫法；同一次判定只解析一次，命令有上百段時才不會太慢。
    fixed: OnceCell<Vec<PathBuf>>,
    cwds: OnceCell<Vec<PathBuf>>,
}

impl<'a> Checker<'a> {
    pub fn new(cwd: &'a Path, home: Option<&'a Path>, session: &'a Session) -> Self {
        Self { cwd, home, session, fixed: OnceCell::new(), cwds: OnceCell::new() }
    }
}

/// 訊息中顯示的字詞；展開的部分以 `$…` 表示。
pub(super) fn shown(word: &ShellWord) -> PathBuf {
    PathBuf::from(word.text().replace(UNKNOWN, "$…"))
}

/// 訊息中顯示的命令內容；太長時只留開頭。
pub(super) fn brief(text: &str) -> PathBuf {
    const SHOWN: usize = 200;
    let text = text.trim();
    let start: String = text.chars().take(SHOWN).collect();
    PathBuf::from(if start.len() < text.len() { format!("{start}…") } else { start }.replace(UNKNOWN, "$…"))
}

/// 要求的路徑，以及解析符號連結後的路徑。
fn both(path: &Path) -> Vec<PathBuf> {
    let mut out = vec![lexical_normalize(path)];
    out.extend(resolve_path(path, Path::new("/")).filter(|r| *r != out[0]));
    out
}

impl Checker<'_> {
    fn protected(&self, path: &Path, worktrees: Worktrees) -> Option<Hit> {
        let forms = both(path);
        let hit = forms.iter().any(|p| names::is_protected(p, worktrees) || self.session.guards(p));
        hit.then(|| Hit::ProtectedWrite(forms[0].clone()))
    }

    /// Write、Edit 的目標；套用 session 的例外。
    pub fn edit(&self, raw: &str) -> Option<Hit> {
        let path = if raw.starts_with('~') { crate::permission::normalize_path(raw, self.cwd, self.home) } else { self.cwd.join(raw) };
        if resolve_path(&path, self.cwd).is_some_and(|real| self.session.exempts(&real)) {
            return None;
        }
        self.protected(&path, Worktrees::Exempt)
    }

    /// Bash 寫入的目標。`dir` 為命令執行時的目錄，`None` 表示無法得知。
    pub fn write(&self, word: &ShellWord, dir: Option<&Path>, home: Option<&Path>) -> Option<Hit> {
        braces(word).iter().filter(|w| !w.0.is_empty()).find_map(|w| self.write_one(&tilde(w, home), dir))
    }

    fn write_one(&self, word: &ShellWord, dir: Option<&Path>) -> Option<Hit> {
        let absolute = word.0[0].c == '/';
        let Some(dir) = dir.or(absolute.then_some(Path::new("/"))) else {
            return Some(Hit::ProtectedWrite(shown(word)));
        };
        let worktrees = Worktrees::Containing(self.cwd);
        if !word.is_unknown() {
            return match globs(word, dir) {
                None => Some(Hit::ProtectedWrite(shown(word))),
                Some(paths) => paths.iter().find_map(|p| self.protected(p, worktrees)),
            };
        }
        // 只能比對看得到的固定文字，以及第一段展開之前的目錄
        let known = word.0.iter().position(|c| c.c == UNKNOWN).unwrap_or(0);
        let prefix = word.text().chars().take(known).collect::<String>();
        let base = dir.join(prefix.rfind('/').map_or("", |i| &prefix[..=i]));
        let visible = names::is_protected(Path::new(&word.text()), worktrees);
        (visible || self.protected(&base, worktrees).is_some()).then(|| Hit::ProtectedWrite(shown(word)))
    }

    /// `rm`、`rmdir` 的一個目標；大括號展開後每一項各自判定。`recursive` 表示有 `-r`，
    /// `moved` 表示同一個命令先執行過 `cd`、`pushd`。
    pub fn removal(&self, word: &ShellWord, dir: Option<&Path>, home: Option<&Path>, recursive: bool, moved: bool) -> Vec<Hit> {
        if lists_below_variable(word) {
            return vec![Hit::CriticalRemoval(shown(word))];
        }
        let words = braces(word).into_iter().filter(|w| !w.0.is_empty()).map(|w| tilde(&w, home));
        words
            .filter_map(|w| {
                if is_unpredictable(&w, moved) {
                    return Some(Hit::CriticalRemoval(shown(&w)));
                }
                let unknown = || w.is_unknown().then(|| Hit::UnknownRemoval(shown(&w)));
                self.critical_word(&w, dir, recursive).or_else(|| self.write_one(&w, dir)).or_else(unknown)
            })
            .collect()
    }

    pub(super) fn critical_word(&self, word: &ShellWord, dir: Option<&Path>, recursive: bool) -> Option<Hit> {
        let hit = || Some(Hit::CriticalRemoval(shown(word)));
        let absolute = word.0[0].c == '/';
        let Some(dir) = dir.or(absolute.then_some(Path::new("/"))) else { return hit() };
        if word.is_unknown() {
            return if self.is_critical_unknown(word, dir, recursive) { hit() } else { None };
        }
        let parts = components(word);
        if let Some((last, parents)) = parts.split_last().filter(|(last, _)| last.is_wild()) {
            let mut parent = if absolute { ShellWord::slash() } else { ShellWord::default() };
            for part in parents {
                parent.0.extend_from_slice(&part.0);
                parent.0.extend(ShellWord::slash().0);
            }
            let Some(parents) = globs(&parent, dir) else { return hit() };
            let all = matches_everything(last);
            // `rm -rf ../pro*`：樣式有固定文字，但會比對到關鍵路徑本身
            let named = |parent: &Path| self.critical_children(parent).iter().any(|name| matches(&last.0, name));
            if parents.iter().flat_map(|p| both(p)).any(|p| if all { self.is_critical(&p) } else { named(&p) }) {
                return hit();
            }
            return None;
        }
        let paths = globs(word, dir);
        if paths.is_none_or(|paths| paths.iter().flat_map(|p| both(p)).any(|p| self.is_critical(&p))) { hit() } else { None }
    }

    /// `/`、`/` 下第一層、家目錄、cwd 及其上層。
    pub fn is_critical(&self, path: &Path) -> bool {
        names::is_top_level(path)
            || self.fixed().iter().any(|p| names::same(p, path))
            || self.cwds().iter().any(|cwd| names::within(cwd, path))
    }

    fn fixed(&self) -> &[PathBuf] {
        self.fixed.get_or_init(|| self.home.map(both).unwrap_or_default())
    }

    fn cwds(&self) -> &[PathBuf] {
        self.cwds.get_or_init(|| both(self.cwd))
    }

    /// `parent` 正下方、屬於關鍵路徑的名稱。
    fn critical_children(&self, parent: &Path) -> Vec<String> {
        let mut paths = self.fixed().to_vec();
        paths.extend(self.cwds().iter().flat_map(|c| c.ancestors().map(Path::to_path_buf).collect::<Vec<_>>()));
        if parent == Path::new("/") {
            paths.extend(std::fs::read_dir("/").into_iter().flatten().flatten().map(|e| e.path()));
        }
        let below = paths.iter().filter(|p| p.parent().is_some_and(|q| names::same(q, parent)));
        below.filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).collect()
    }
}
