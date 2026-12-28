//! 印出檔案內容的 `git` 子命令（REQ-304 B 的 `Read` 規則，FR-304-19）。
//!
//! 命令會印出內容時，讀取範圍不得與 deny、ask 的 `Read(路徑)` 規則重疊。寫明路徑時只看該路徑；
//! 不能確定時（無路徑、萬用字元、反斜線、`{`、`:` 開頭、repo 內的物件編號）範圍為整個 repo。

use std::path::{Path, PathBuf};

use super::super::files::Scope;
use super::super::options::{self, Parsed, Spec};
use super::super::Checked;
use super::{check_operands, ShellWord};

/// `git show`：`-p`、`-s`、`--stat` 等選項；`-n` 取值，`-S`、`-G` 必須緊接值。
const SHOW: Spec = Spec {
    flags: "ps",
    values: "n",
    attached: "SG",
    attached_required: "SG",
    single: true,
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
    flags: "ps",
    values: "n",
    attached: "SG",
    attached_required: "SG",
    single: true,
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
    flags: "ps",
    attached: "SG",
    attached_required: "SG",
    single: true,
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

/// `git cat-file`：`-p`、`-t`、`-s`、`-e` 必須剛好一個。
const CAT_FILE: Spec = Spec { flags: "ptse", ..Spec::NONE };

/// `git stash show`：`-p`、`--stat`。
const STASH_SHOW: Spec = Spec { flags: "p", long: &["stat"], ..Spec::NONE };

/// 不印出內容的 `show`、`diff` 形式（REQ-304「git 清單」與 FR-304-19）。
const NO_PATCH: &[&str] = &["stat", "shortstat", "numstat", "name-only", "name-status", "s"];

/// 讀取範圍：整個 repo，或一個路徑（相對於目前目錄，或以絕對路徑表示）。
enum Reach {
    Repo,
    Path(String),
}

/// `--` 之後有路徑時，`--` 之前的版本名稱哪些不影響範圍（REQ-304 FR-304-19，lead 審查 6ee6b5344）。
#[derive(Clone, Copy)]
enum Before {
    /// 每個版本都算整個 repo（`show`、`cat-file`、`stash show`）。
    Nothing,
    /// 只有像物件編號的字串（含 `{`、4 位以上十六進位）算整個 repo（`log`）。
    NotObject,
    /// 只有 `HEAD`、`HEAD~<數字>`、`HEAD^` 不算整個 repo；其他名稱（標籤可能指向檔案）算（`diff`、`grep`）。
    Head,
}

/// `HEAD`、`HEAD^`、`HEAD~<數字>`。
fn is_head_form(text: &str) -> bool {
    let rest = text.strip_prefix("HEAD").unwrap_or("\0");
    rest.is_empty() || rest == "^" || rest.strip_prefix('~').is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// `git show`：沒有版本引數時，只有 `--stat` 等選項才不印出內容。
pub(super) fn show(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &SHOW)?;
    let printing = parsed.has(&["p", "patch"]) || !parsed.has(NO_PATCH) || has_revisions(&parsed);
    if !printing {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, Before::Nothing)
}

/// `git log`：只有 `-p` 會印出內容；`--follow` 會印出改名前的檔案，範圍為整個 repo。
pub(super) fn log(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &LOG)?;
    if !parsed.has(&["p", "patch"]) {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, parsed.has(&["follow"]), Before::NotObject)
}

/// `git diff`：`--word-diff` 會印出內容。
pub(super) fn diff(args: &[ShellWord], scope: &Scope) -> Checked {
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
    let printing = parsed.has(&["p", "patch", "word-diff"]) || !parsed.has(NO_PATCH);
    if !printing {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, Before::Head)
}

/// `git blame`：一律印出內容，唯一的引數是檔案。
pub(super) fn blame(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &BLAME)?;
    read_files(&parsed, scope)
}

/// `git grep`：一律印出內容。
pub(super) fn grep(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &GREP)?;
    read(&parsed, scope, false, Before::Head)
}

/// `git cat-file`：`-p` 印出內容；`-t`、`-s`、`-e` 不印出，而且必須剛好一個模式與一個物件。
pub(super) fn cat_file(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &CAT_FILE)?;
    // `--` 之後的仍是物件，不是路徑（實測 `git cat-file -p -- <物件>` 會印出內容）
    if parsed.dashes.is_some() {
        return Err("git cat-file takes the object before --".to_string());
    }
    let modes = ["p", "t", "s", "e"].iter().filter(|m| parsed.has(&[**m])).count();
    if modes != 1 || parsed.operands.len() != 1 {
        return Err("git cat-file needs exactly one mode and one object".to_string());
    }
    if !parsed.has(&["p"]) {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, Before::Nothing)
}

/// `git for-each-ref --format` 含 `raw`：印出物件內容，範圍為整個 repo。
pub(super) fn for_each_ref_raw(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &super::REFS)?;
    read(&parsed, scope, true, Before::Nothing)
}

/// `git stash show`：沒有 `--stat` 就印出內容（`stash.showPatch` 預設印出）。
pub(super) fn stash_show(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &STASH_SHOW)?;
    if parsed.dashes.is_some() {
        return Err("git stash show takes no path after --".to_string());
    }
    if !parsed.has(&["p"]) && parsed.has(&["stat"]) {
        return check_operands(&parsed.operands, scope);
    }
    read(&parsed, scope, false, Before::Nothing)
}

/// `--` 之前是版本（或物件），之後是路徑。沒有 `--` 時所有運算元都是版本。
fn split(parsed: &Parsed) -> (&[ShellWord], &[ShellWord]) {
    match parsed.dashes {
        Some(n) => parsed.operands.split_at(n.min(parsed.operands.len())),
        None => (&parsed.operands[..], &[]),
    }
}

/// `--` 之前有版本引數（`show` 的 `--stat HEAD:.env` 會印出內容）。
fn has_revisions(parsed: &Parsed) -> bool {
    !split(parsed).0.is_empty()
}

/// `repo` 為真時一律以整個 repo 判斷。`before` 決定 `--` 之後有路徑時，`--` 之前的版本名稱哪些不影響範圍（見 [`Before`]）。
fn read(parsed: &Parsed, scope: &Scope, repo: bool, before: Before) -> Checked {
    check_operands(&parsed.operands, scope)?;
    let (revs, paths) = split(parsed);
    // `--` 之後沒有路徑時，`--` 之前的版本仍是整個版本（`git grep x HEAD HEAD:src --` 會搜尋整個 HEAD）
    let explicit = parsed.dashes.is_some() && !paths.is_empty();
    let mut reaches = Vec::new();
    if repo {
        reaches.push(Reach::Repo);
    }
    for word in revs {
        reaches.extend(rev_reaches(&word.text(), explicit, before, scope));
    }
    for word in paths {
        reaches.push(reach_of(&word.text(), false, scope));
    }
    if reaches.is_empty() {
        reaches.push(Reach::Repo);
    }
    reaches.into_iter().try_for_each(|reach| check_reach(reach, scope))
}

/// 每個運算元都是路徑（`blame`、`diff --no-index`）。
fn read_files(parsed: &Parsed, scope: &Scope) -> Checked {
    check_operands(&parsed.operands, scope)?;
    if parsed.operands.is_empty() {
        return repo_check(scope);
    }
    parsed.operands.iter().try_for_each(|word| check_reach(reach_of(&word.text(), false, scope), scope))
}

/// `--` 之前的運算元。含 `:` 時是 `<版本>:<路徑>`；沒有 `:` 的版本，或沒有 `--` 而不確定是版本或路徑的，
/// 範圍為整個 repo，而且另外檢查它作為路徑的範圍（`git diff a b` 在 repo 外會變成 `--no-index`）。
fn rev_reaches(text: &str, explicit: bool, before: Before, scope: &Scope) -> Vec<Reach> {
    if text.contains(':') {
        return vec![reach_of(text, true, scope)];
    }
    match (explicit, before) {
        (true, Before::NotObject) if !looks_like_object(text) => Vec::new(),
        (true, Before::Head) if is_head_form(text) => Vec::new(),
        (true, Before::NotObject | Before::Head) => vec![Reach::Repo],
        _ => vec![Reach::Repo, reach_of(text, false, scope)],
    }
}

/// 可能是物件編號：含 `{`（`1234abcd^{}`、`^{blob}`），或以非英數字元切段後，任一段（可去掉開頭的 `g`）是 4 個以上十六進位字元
/// （`x-5-g1234abcd`）。版本名稱剛好像十六進位時會多問，可接受。
fn looks_like_object(text: &str) -> bool {
    text.contains('{')
        || text.split(|c: char| !c.is_ascii_alphanumeric()).any(|segment| {
            let hex = segment.strip_prefix('g').unwrap_or(segment);
            hex.len() >= 4 && hex.chars().all(|c| c.is_ascii_hexdigit())
        })
}

/// 文字對應的讀取範圍。`rev_form` 表示可能是 `<版本>:<路徑>`。
fn reach_of(text: &str, rev_form: bool, scope: &Scope) -> Reach {
    // 萬用字元、反斜線（git 路徑樣式的跳脫字元）與 `{`（`HEAD^{/x: y}` 之類的修飾語）無法確定範圍
    if text.starts_with(':') || text.chars().any(|c| matches!(c, '*' | '?' | '[' | '\\' | '{')) {
        return Reach::Repo;
    }
    if !rev_form {
        return Reach::Path(text.to_string());
    }
    let Some((rev, path)) = text.split_once(':') else { return Reach::Repo };
    if rev.is_empty() || rev.starts_with('-') || path.is_empty() {
        return Reach::Repo;
    }
    // `<版本>:./<路徑>` 與 `<版本>:../<路徑>` 都從目前目錄起算；`<版本>:<路徑>` 從 repo 根目錄起算
    if path.starts_with("./") || path.starts_with("../") {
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

/// 整個 repo 的範圍：找不到 repo、repo 根目錄在工作目錄之外且 `blockReadsOutsideWorkingDirectories` 啟用、
/// 或有可能涵蓋 repo 內檔案的 `Read` 規則時詢問。
fn repo_check(scope: &Scope) -> Checked {
    let Some(root) = repo_root(scope) else {
        return Err("no repository above the working directory".to_string());
    };
    if scope.place.block_reads && !scope.place.dirs.iter().any(|d| root.starts_with(d)) {
        return Err("repository root is outside the working directory (blockReadsOutsideWorkingDirectories)".to_string());
    }
    if scope.place.unclear_rules {
        return Err("a Read rule cannot be read".to_string());
    }
    if scope.place.rules.is_some_and(|r| r.may_read_below(&root)) {
        return Err("a Read rule may cover files in the repository".to_string());
    }
    Ok(())
}
