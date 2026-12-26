//! 執行目錄的追蹤（D-289）：`cd`、`pushd`、`popd` 與包裝命令的目錄選項（`env -C`、`sudo -D`）之後，
//! 不帶路徑的寫入子命令（`git reset --hard`、`cargo clean`）以切換後的目錄為寫入位置。

use super::Word;

/// 執行目錄相對於外層 shell 的狀態。
#[derive(Debug, Clone)]
pub(super) enum Cwd {
    /// 未切換目錄：相對路徑在外層 cwd（worktree 內）。
    Original,
    /// 切換到外層 cwd 下的靜態相對路徑（`cd sub`）；其下的相對路徑解析為 `sub/<路徑>`。
    Relative(String),
    /// 已切換到該字詞；`None` 表示無法靜態確定（`cd` 無參數、`cd -`、`pushd`、`popd`）。
    Changed(Option<Word>),
}

/// 切換到 `dir` 後的狀態。外層未切換或已是相對切換時，靜態相對路徑（不含 `..`）保留為相對路徑；其餘情況為 `Changed`。
pub(super) fn enter(cur: &Cwd, dir: Option<Word>) -> Cwd {
    let base = match cur {
        Cwd::Original => Some(""),
        Cwd::Relative(base) => Some(base.as_str()),
        Cwd::Changed(_) => None,
    };
    match (base, dir) {
        (Some(base), Some(d)) if !d.dynamic && plain_relative(&d.text) => Cwd::Relative(join(base, &d.text)),
        (_, dir) => Cwd::Changed(dir),
    }
}

/// 非空、非絕對、非 `~`／`-` 開頭、不含 `..` 的相對路徑。
pub(super) fn plain_relative(t: &str) -> bool {
    !t.is_empty() && !t.starts_with(['/', '~', '-']) && !t.split('/').any(|c| c == "..")
}

/// 串接相對路徑；`base` 為空時即為 `rel`。
pub(super) fn join(base: &str, rel: &str) -> String {
    if base.is_empty() {
        rel.to_string()
    } else {
        format!("{base}/{rel}")
    }
}

/// 包裝命令的目錄選項值：`Attached` 為同一參數內的值（`-C/dir`、`--chdir=dir`），`Next` 為下一個參數。
pub(super) enum ChdirArg<'a> {
    Attached(&'a str),
    Next,
}

/// 子命令是否寫入目前目錄（不帶路徑時）。git 只有列在 [`GIT_READ_ONLY`] 的子命令例外；
/// cargo 除 [`CARGO_READ_ONLY`] 外都會寫入工作樹或 `target/`。子命令為動態字詞時視為寫入。
pub(super) fn writes_cwd(cmd: &str, sub: &Word) -> bool {
    if sub.dynamic {
        return true;
    }
    let t = sub.text.as_str();
    if cmd == "git" {
        !GIT_READ_ONLY.contains(&t)
    } else {
        !CARGO_READ_ONLY.contains(&t)
    }
}

const GIT_READ_ONLY: &[&str] = &[
    "blame", "cat-file", "check-ignore", "describe", "diff", "diff-tree", "for-each-ref", "grep", "help", "log",
    "ls-files", "ls-tree", "merge-base", "name-rev", "rev-list", "rev-parse", "show", "show-ref", "shortlog", "status",
    "var", "version",
];
const CARGO_READ_ONLY: &[&str] = &["help", "locate-project", "metadata", "pkgid", "search", "tree", "version"];

/// 包裝命令的目錄選項：`env -C DIR`、`sudo -D DIR`、`--chdir[=DIR]`，含黏連寫法（`-C/dir`、`-iC/dir`）。
pub(super) fn chdir_option<'a>(wrapper: Option<&str>, t: &'a str) -> Option<ChdirArg<'a>> {
    if let Some(dir) = t.strip_prefix("--chdir=") {
        return Some(ChdirArg::Attached(dir));
    }
    if t == "--chdir" {
        return Some(ChdirArg::Next);
    }
    let short = match wrapper {
        Some("env") => 'C',
        Some("sudo") => 'D',
        _ => return None,
    };
    let body = t.strip_prefix('-').filter(|b| !b.starts_with('-'))?;
    let at = body.find(short)?;
    let rest = &body[at + short.len_utf8()..];
    Some(if rest.is_empty() { ChdirArg::Next } else { ChdirArg::Attached(rest) })
}
