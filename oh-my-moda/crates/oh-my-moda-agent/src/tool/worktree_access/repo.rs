//! 以 git 查詢目前的庫與它登記的 worktree（REQ-189 FR-189-18、20，D-235）。

use crate::repo_git;
use std::fs;
use std::path::{Path, PathBuf};

/// `git worktree list` 不認得 `-z`（git 2.36 之前）時的結束碼。
const USAGE_ERROR: i32 = 129;

/// 目錄所屬的庫。
pub struct Repo {
    dir: PathBuf,
    /// 所有 worktree 共用的 git 目錄，已解析符號連結。
    pub common_dir: PathBuf,
    /// 目錄位於 linked worktree 內時的 worktree 根目錄；主工作樹、submodule 為 `None`（D-032）。
    pub linked_root: Option<PathBuf>,
}

impl Repo {
    /// `dir` 不在 git 庫內時回傳 `None`。通常只執行一次 git。
    pub fn at(dir: &Path) -> Option<Self> {
        const QUERIES: [&str; 3] = ["--git-dir", "--git-common-dir", "--show-toplevel"];
        let all = rev_parse(dir, &QUERIES).unwrap_or_default();
        let lines: Vec<&[u8]> = all.split(|b| *b == b'\n').collect();
        let [git_dir, common_dir, toplevel] = if let [a, b, c] = lines[..] {
            [a, b, c].map(|line| Some(path_from(line)))
        } else {
            QUERIES.map(|query| rev_parse_path(dir, query)) // 路徑含換行，或不在工作樹內
        };
        let resolve = |path: PathBuf| fs::canonicalize(dir.join(path)).ok();
        let (git_dir, common_dir) = (git_dir.and_then(resolve)?, common_dir.and_then(resolve)?);
        let linked_root = if git_dir == common_dir { None } else { toplevel.and_then(resolve) };
        Some(Self { dir: dir.to_path_buf(), common_dir, linked_root })
    }

    pub fn worktrees(&self) -> Result<Worktrees, String> {
        Worktrees::list(&self.dir)
    }

    /// `path`（已解析符號連結）所在的共用 git 目錄或主工作樹（D-250）。
    /// `original_dir` 是進入 worktree 之前的目錄，可能就在主工作樹內。
    pub fn main_containing(&self, path: &Path, worktrees: &Worktrees, original_dir: &Path) -> Option<Main> {
        if path.starts_with(&self.common_dir) {
            return Some(Main::GitDir);
        }
        let mut trees = if worktrees.main == self.common_dir {
            // submodule 與 `--separate-git-dir` 登記的是 git 目錄。submodule 的 git 目錄記錄了工作樹；
            // `--separate-git-dir` 沒有，只能由原目錄得知。
            let recorded = rev_parse_path(&self.common_dir, "--show-toplevel");
            let original = Repo::at(original_dir).filter(|repo| repo.common_dir == self.common_dir && repo.linked_root.is_none());
            let original = original.and_then(|repo| rev_parse_path(&repo.dir, "--show-toplevel"));
            recorded.into_iter().chain(original).filter_map(|tree| fs::canonicalize(tree).ok()).collect()
        } else {
            vec![worktrees.main.clone()]
        };
        trees.retain(|tree| path.starts_with(tree));
        let tree = trees.pop()?;
        // bare 庫沒有主工作樹；`.git` 設為 bare 時，登記的是它的上層目錄。查不到時照樣保護。
        let bare = rev_parse(&self.common_dir, &["--is-bare-repository"]).is_some_and(|out| out == b"true");
        (!bare).then_some(Main::Tree(tree))
    }
}

/// 庫的主要部分，不屬於任何 linked worktree。
pub enum Main {
    GitDir,
    Tree(PathBuf),
}

/// 庫登記的 worktree，路徑都已解析符號連結（目錄已不存在時為登記的路徑）。
pub struct Worktrees {
    /// 主工作樹；bare 庫則為庫本身。
    pub main: PathBuf,
    pub linked: Vec<PathBuf>,
}

impl Worktrees {
    pub fn list(dir: &Path) -> Result<Self, String> {
        let run = |args: &[&str]| {
            let command = repo_git::command(dir, args).map_err(|e| e.to_string());
            command.and_then(|mut c| c.output().map_err(|e| format!("cannot run git: {e}")))
        };
        let mut separator = 0;
        let mut output = run(&["worktree", "list", "--porcelain", "-z"])?;
        if output.status.code() == Some(USAGE_ERROR) {
            separator = b'\n';
            output = run(&["worktree", "list", "--porcelain"])?;
        }
        if !output.status.success() {
            return Err(format!("git worktree list failed: {}", String::from_utf8_lossy(&output.stderr).trim()));
        }
        let mut paths = parse(&output.stdout, separator).into_iter().map(|p| fs::canonicalize(&p).unwrap_or(p));
        let main = paths.next().ok_or("git worktree list returned nothing")?;
        Ok(Self { main, linked: paths.collect() })
    }

    /// 包含 `path` 的最內層 worktree；只在它是 `current` 以外的 linked worktree 時回傳（D-034）。
    pub fn other_linked(&self, path: &Path, current: &Path) -> Option<&Path> {
        let all = self.linked.iter().chain([&self.main]);
        let owner = all.filter(|root| path.starts_with(root)).max_by_key(|root| root.components().count());
        owner.map(PathBuf::as_path).filter(|root| *root != self.main && *root != current)
    }
}

/// 每筆紀錄的第一個欄位是 `worktree <路徑>`，紀錄之間以空欄位隔開。
fn parse(output: &[u8], separator: u8) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut first = true;
    for field in output.split(|b| *b == separator) {
        if let Some(path) = field.strip_prefix(b"worktree ").filter(|_| first) {
            paths.push(path_from(path));
        }
        first = field.is_empty();
    }
    paths
}

/// `dir` 目前所在的分支；HEAD 不在分支上時為 `None`。
pub fn head_branch(dir: &Path) -> Option<String> {
    git_line(dir, &["symbolic-ref", "--short", "-q", "HEAD"])
}

/// `dir` 的 HEAD 指向的 commit。
pub(super) fn head_commit(dir: &Path) -> Option<String> {
    git_line(dir, &["rev-parse", "--verify", "-q", "HEAD^{commit}"])
}

fn git_line(dir: &Path, args: &[&str]) -> Option<String> {
    let output = repo_git::command(dir, args).ok()?.output().ok().filter(|output| output.status.success())?;
    let line = String::from_utf8(output.stdout).ok()?;
    Some(line.trim_end_matches('\n').to_string()).filter(|line| !line.is_empty())
}

/// `git rev-parse <query>` 輸出的路徑，可能相對於 `dir`。
pub(super) fn rev_parse_path(dir: &Path, query: &str) -> Option<PathBuf> {
    rev_parse(dir, &[query]).map(|out| path_from(&out))
}

/// 只去掉 git 加上的最後一個換行；路徑本身可以含空白或換行。
fn rev_parse(dir: &Path, queries: &[&str]) -> Option<Vec<u8>> {
    let output = repo_git::command(dir, &[&["rev-parse"], queries].concat()).ok()?.output().ok()?;
    let out = output.stdout.strip_suffix(b"\n")?;
    (output.status.success() && !out.is_empty()).then(|| out.to_vec())
}

#[cfg(unix)]
fn path_from(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
fn path_from(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(all(test, unix))]
mod tests;
