//! 單一路徑的判定：受保護路徑（FR-289-05 c）與關鍵路徑（f）。

use std::path::{Path, PathBuf};

use super::expand::{braces, components, globs, matches, matches_everything, tilde};
use super::names::{self, Worktrees};
use super::{Hit, Session};
use crate::bash_script::{ShellWord, UNKNOWN};
use crate::permission::lexical_normalize;
use crate::permission::resolve::resolve_path;

/// 判定所需的環境；`cwd` 是 session 的目前目錄，不隨命令中的 `cd` 改變。
pub(super) struct Checker<'a> {
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
    pub session: &'a Session,
}

/// 訊息中顯示的字詞；展開的部分以 `$…` 表示。
pub(super) fn shown(word: &ShellWord) -> PathBuf {
    PathBuf::from(word.text().replace(UNKNOWN, "$…"))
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

    /// `rm`、`rmdir` 的目標。
    pub fn removal(&self, word: &ShellWord, dir: Option<&Path>, home: Option<&Path>) -> Option<Hit> {
        braces(word).iter().filter(|w| !w.0.is_empty()).find_map(|w| {
            let w = tilde(w, home);
            self.critical_word(&w, dir).or_else(|| self.write_one(&w, dir))
        })
    }

    fn critical_word(&self, word: &ShellWord, dir: Option<&Path>) -> Option<Hit> {
        let hit = || Some(Hit::CriticalRemoval(shown(word)));
        let absolute = word.0[0].c == '/';
        let dir = dir.or(absolute.then_some(Path::new("/")));
        let Some(dir) = dir.filter(|_| !word.is_unknown()) else { return hit() };
        let parts = components(word);
        if let Some((last, parents)) = parts.split_last().filter(|(last, _)| last.is_wild()) {
            let mut parent = if absolute { ShellWord(vec![word.0[0]]) } else { ShellWord::default() };
            for part in parents {
                parent.0.extend(&part.0);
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
            || both(self.cwd).iter().any(|cwd| names::within(cwd, path))
    }

    fn fixed(&self) -> Vec<PathBuf> {
        self.home.map(both).unwrap_or_default()
    }

    /// `parent` 正下方、屬於關鍵路徑的名稱。
    fn critical_children(&self, parent: &Path) -> Vec<String> {
        let mut paths = self.fixed();
        paths.extend(both(self.cwd).iter().flat_map(|c| c.ancestors().map(Path::to_path_buf).collect::<Vec<_>>()));
        if parent == Path::new("/") {
            paths.extend(std::fs::read_dir("/").into_iter().flatten().flatten().map(|e| e.path()));
        }
        let below = paths.iter().filter(|p| p.parent().is_some_and(|q| names::same(q, parent)));
        below.filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).collect()
    }
}
