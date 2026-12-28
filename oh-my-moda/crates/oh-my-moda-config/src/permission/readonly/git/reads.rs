//! 印出檔案內容的 `git` 子命令（REQ-304 B 的 `Read` 規則，FR-304-19）。
//!
//! 命令會印出內容時，讀取範圍不得與 deny、ask 的 `Read(路徑)` 規則重疊。寫明路徑時只看該路徑；
//! 不能確定時（無路徑、無 `--` 的版本或路徑、萬用字元、`:` 開頭）範圍為整個 repo。

use std::path::{Path, PathBuf};

use super::super::files::Scope;
use super::super::options::{self, Parsed, Spec};
use super::super::Checked;
use super::check_operands;

/// `git show`：`-p`、`-s`、`--stat` 等選項的 `Spec`。
const SHOW: Spec = Spec {
    flags: "pesn",
    attached: "SG",
    digits: true,
    long: &[
        "patch", "stat", "shortstat", "numstat", "name-only", "name-status", "oneline", "graph", "all", "decorate", "pretty", "follow",
        "reverse", "no-merges", "merges", "color", "no-color", "no-ext-diff",
    ],
    long_values: &["format", "since", "until", "author", "grep"],
    joined: true,
    ..Spec::NONE
};

/// `git log`：`-n` 取值；只有 `-p` 會印出內容。
const LOG: Spec = Spec {
    flags: "pes",
    values: "n",
    attached: "SG",
    digits: true,
    long: &[
        "patch", "stat", "shortstat", "numstat", "name-only", "name-status", "oneline", "graph", "all", "decorate", "pretty", "follow",
        "reverse", "no-merges", "merges", "color", "no-color", "no-ext-diff",
    ],
    long_values: &["format", "since", "until", "author", "grep"],
    joined: true,
    ..Spec::NONE
};

/// `git diff`；`--no-index` 的兩個路徑依 FR-304-11 檢查，而且必須是一般檔案。
const DIFF: Spec = Spec {
    flags: "pesn",
    attached: "SG",
    digits: true,
    long: &[
        "patch", "stat", "shortstat", "numstat", "name-only", "name-status", "staged", "cached", "no-index", "word-diff", "color",
        "no-color", "no-ext-diff",
    ],
    joined: true,
    ..Spec::NONE
};

/// `git blame`：唯一的引數是檔案。
const BLAME: Spec = Spec { flags: "wse", long: &["porcelain"], ..Spec::NONE };

/// `git grep`：第一個引數是樣式，除非以 `-e` 指定。
const GREP: Spec = Spec { flags: "nliwcFE", values: "e", pattern: &["e"], ..Spec::NONE };

/// `git cat-file -p`；`-t`、`-s`、`-e` 不印出內容。
const CAT_FILE: Spec = Spec { flags: "ptse", ..Spec::NONE };

/// `git stash show`：`-p`、`--stat`。
const STASH_SHOW: Spec = Spec { flags: "p", long: &["stat"], ..Spec::NONE };

/// 不印出內容的 `show`、`diff`、`log` 形式（REQ-304「git 清單」與 FR-304-19）。
const NO_PATCH: &[&str] = &["stat", "shortstat", "numstat", "name-only", "name-status", "s"];

/// 讀取範圍：整個 repo，或一個路徑（相對於目前目錄，或以絕對路徑表示）。
enum Reach {
    Repo,
    Path(String),
}

/// `git show`。
pub(super) fn show(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &SHOW)?;
    let printing = parsed.has(&["p", "patch"]) || !parsed.has(NO_PATCH);
    if !printing {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, parsed.has(&["follow"]))
}

/// `git log`：只有 `-p` 會印出內容；`--follow` 會印出改名前的檔案，範圍為整個 repo。
pub(super) fn log(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &LOG)?;
    if !parsed.has(&["p", "patch"]) {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, parsed.has(&["follow"]))
}

/// `git diff`。
pub(super) fn diff(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &DIFF)?;
    if parsed.has(&["no-index"]) {
        if parsed.operands.len() != 2 {
            return Err("git diff --no-index needs exactly two files".to_string());
        }
        for word in &parsed.operands {
            let actual = scope.path(&word.text())?;
            if !std::fs::symlink_metadata(&actual).is_ok_and(|m| m.is_file()) {
                return Err(format!("{} is not a regular file", word.text()));
            }
        }
        return read_files(&parsed, scope);
    }
    let printing = parsed.has(&["p", "patch"]) || !parsed.has(NO_PATCH);
    if !printing {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, false)
}

/// `git blame`：一律印出內容，唯一的引數是檔案。
pub(super) fn blame(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &BLAME)?;
    read_files(&parsed, scope)
}

/// `git grep`：一律印出內容。
pub(super) fn grep(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &GREP)?;
    read(&parsed, scope, false, false)
}

/// `git cat-file -p`：`-t`、`-s`、`-e` 不印出內容。
pub(super) fn cat_file(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &CAT_FILE)?;
    if !parsed.has(&["p"]) {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, false)
}

/// `git for-each-ref --format` 含 `raw`：印出物件內容，範圍為整個 repo。
pub(super) fn for_each_ref_raw(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &super::REFS)?;
    read(&parsed, scope, false, true)
}

/// `git stash show`：沒有 `--stat` 就印出內容（`stash.showPatch` 預設印出）。
pub(super) fn stash_show(args: &[super::ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &STASH_SHOW)?;
    if !parsed.has(&["p"]) && parsed.has(&["stat"]) {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, false)
}

/// `files` 為真時，每個運算元都是路徑（`blame`、`diff --no-index`）；否則 `--` 之前是版本，之後是路徑。
/// `repo` 為真時一律以整個 repo 判斷。
fn read(parsed: &Parsed, scope: &Scope, files: bool, repo: bool) -> Checked {
    check_operands(&parsed.operands, scope)?;
    if files {
        return read_files(parsed, scope);
    }
    let (revs, paths) = match parsed.dashes {
        Some(n) => parsed.operands.split_at(n),
        None => (&parsed.operands[..], &[][..]),
    };
    let mut reaches = Vec::new();
    if repo {
        reaches.push(Reach::Repo);
    }
    reaches.extend(revs.iter().map(|w| reach_of(&w.text(), true, scope)));
    reaches.extend(paths.iter().map(|w| reach_of(&w.text(), false, scope)));
    if reaches.is_empty() {
        reaches.push(Reach::Repo);
    }
    reaches.into_iter().try_for_each(|reach| check_reach(reach, scope))
}

/// 每個運算元都是路徑。
fn read_files(parsed: &Parsed, scope: &Scope) -> Checked {
    check_operands(&parsed.operands, scope)?;
    if parsed.operands.is_empty() {
        return repo_check(scope);
    }
    parsed.operands.iter().try_for_each(|w| check_reach(reach_of(&w.text(), false, scope), scope))
}

/// 文字對應的讀取範圍。`rev_form` 表示可能是 `<版本>:<路徑>`；沒有 `:` 的版本一律視為整個 repo。
fn reach_of(text: &str, rev_form: bool, scope: &Scope) -> Reach {
    if text.starts_with(':') || text.chars().any(|c| matches!(c, '*' | '?' | '[')) {
        return Reach::Repo;
    }
    if !rev_form {
        return Reach::Path(text.to_string());
    }
    let Some((rev, path)) = text.split_once(':') else { return Reach::Repo };
    if rev.is_empty() || rev.starts_with('-') || path.is_empty() {
        return Reach::Repo;
    }
    // `<版本>:./<路徑>` 從目前目錄起算；`<版本>:<路徑>` 從 repo 根目錄起算
    if path.starts_with("./") {
        return Reach::Path(path.to_string());
    }
    match repo_root(scope) {
        Some(root) => Reach::Path(root.join(path).display().to_string()),
        None => Reach::Repo,
    }
}

fn check_reach(reach: Reach, scope: &Scope) -> Checked {
    match reach {
        Reach::Repo => repo_check(scope),
        Reach::Path(path) => {
            let actual = scope.path(&path)?;
            // 一般檔案只看它本身；目錄，或現在不存在的路徑（歷史版本中可能是目錄），看其下所有檔案
            if std::fs::symlink_metadata(&actual).is_ok_and(|m| m.is_file()) {
                scope.content(&path)
            } else {
                scope.tree(&path)
            }
        }
    }
}

/// 從目前目錄往上找第一個有 `.git`（目錄或檔案）的目錄。
fn repo_root(scope: &Scope) -> Option<PathBuf> {
    scope.dir.path.ancestors().find(|p| p.join(".git").exists()).map(Path::to_path_buf)
}

/// 整個 repo 的範圍：找不到 repo、repo 根目錄不在工作目錄內、或有可能涵蓋其中檔案的規則時詢問。
fn repo_check(scope: &Scope) -> Checked {
    let Some(root) = repo_root(scope) else {
        return Err("no repository above the working directory".to_string());
    };
    // REQ-172：repo 根目錄不在工作目錄內時，整個 repo 的範圍一律不唯讀（比照 `blockReadsOutsideWorkingDirectories`）
    if !scope.place.dirs.iter().any(|d| root.starts_with(d)) {
        return Err("repository root is outside the working directory".to_string());
    }
    if scope.place.unclear_rules {
        return Err("a Read rule cannot be read".to_string());
    }
    if scope.place.rules.is_some_and(|r| r.may_read_below(&root)) {
        return Err("a Read rule may cover files in the repository".to_string());
    }
    Ok(())
}
