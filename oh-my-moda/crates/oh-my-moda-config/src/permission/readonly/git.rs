//! `git` 唯讀子命令（REQ-304 B，SA-333）。
//!
//! 每個子命令一份 [`Spec`]，不共用。印出檔案內容的子命令（`show`、`diff`、`log -p`、`blame`、`grep`、`cat-file`、
//! `stash show`）在 `Read` 規則（步驟 3）完成前一律詢問。

use super::files::Scope;
use super::options::{self, Spec};
use super::Checked;
use crate::bash_script::ShellWord;

/// `git status`：`-s`、`-b`、`--porcelain`、`--ignored`。
const STATUS: Spec = Spec { flags: "sb", long: &["short", "porcelain", "ignored"], joined: true, ..Spec::NONE };

/// `git rev-parse`（REQ-304「git 清單」）。
const REV_PARSE: Spec = Spec {
    long: &["show-toplevel", "abbrev-ref", "short", "verify", "git-dir", "count", "tags", "always", "is-ancestor"],
    long_values: &["format", "sort", "max-count"],
    joined: true,
    ..Spec::NONE
};

/// `git rev-list`。
const REV_LIST: Spec = Spec {
    long: &["show-toplevel", "abbrev-ref", "short", "verify", "git-dir", "count", "tags", "always", "is-ancestor"],
    long_values: &["format", "sort", "max-count"],
    joined: true,
    ..Spec::NONE
};

/// `git merge-base`。
const MERGE_BASE: Spec = Spec {
    long: &["show-toplevel", "abbrev-ref", "short", "verify", "git-dir", "count", "tags", "always", "is-ancestor"],
    long_values: &["format", "sort", "max-count"],
    joined: true,
    ..Spec::NONE
};

/// `git describe`。
const DESCRIBE: Spec = Spec {
    long: &["show-toplevel", "abbrev-ref", "short", "verify", "git-dir", "count", "tags", "always", "is-ancestor"],
    long_values: &["format", "sort", "max-count"],
    joined: true,
    ..Spec::NONE
};

/// `git for-each-ref`。
const FOR_EACH_REF: Spec = Spec {
    long: &["show-toplevel", "abbrev-ref", "short", "verify", "git-dir", "count", "tags", "always", "is-ancestor"],
    long_values: &["format", "sort", "max-count"],
    joined: true,
    ..Spec::NONE
};

/// `git ls-files`：`-o`、`-m`、`-d`、`-s`、`--others`、`--exclude-standard`、`--cached`。
const LS_FILES: Spec = Spec { flags: "omds", long: &["others", "exclude-standard", "cached"], ..Spec::NONE };

/// `git shortlog`：`-s`、`-n`、`-e`、`--no-merges`，以及 `--since=`、`--until=`、`--author=`（只收 `=`）。
const SHORTLOG: Spec = Spec { flags: "sne", long: &["no-merges"], long_values: &["since", "until", "author"], joined: true, ..Spec::NONE };

/// `git branch`：只列出，不能有名稱引數；`--list` 之後才接樣式。
const BRANCH: Spec = Spec { flags: "arv", long: &["list", "show-current"], ..Spec::NONE };

/// `git tag`：沒有引數，或 `-l`／`--list` 加樣式。
const TAG: Spec = Spec { flags: "l", long: &["list"], ..Spec::NONE };

/// `git remote`：沒有引數或 `-v`。
const REMOTE: Spec = Spec { flags: "v", ..Spec::NONE };

/// `git worktree list` 的 `--porcelain`。
const WORKTREE_LIST: Spec = Spec { long: &["porcelain"], ..Spec::NONE };

/// 行程環境中允許的 `GIT_` 變數；其餘會改變執行的程式或 repo（`GIT_DIR`、`GIT_EXTERNAL_DIFF`…）一律拒絕。
const GIT_ENV: &[&str] = &["GIT_ASKPASS", "GIT_EDITOR", "GIT_OPTIONAL_LOCKS", "GIT_PAGER", "GIT_SEQUENCE_EDITOR", "GIT_TERMINAL_PROMPT"];

fn env_allowed(name: &str) -> bool {
    name.starts_with("GIT_AUTHOR_") || name.starts_with("GIT_COMMITTER_") || GIT_ENV.contains(&name)
}

/// 命令是否會執行 `git`（`timeout 5 git …` 也算）；由呼叫端先經 `locate::unwrap` 解開包裝。
pub(super) fn is_git(words: &[ShellWord]) -> bool {
    words.first().is_some_and(|w| w.text() == "git")
}

/// `cd` 的目標是目前目錄（`cd .`、`cd <目前目錄的絕對路徑>`）。
pub(super) fn cd_here(args: &[ShellWord], cwd: &std::path::Path) -> bool {
    match args {
        [target] => target.text() == "." || std::path::Path::new(&target.text()) == cwd,
        _ => false,
    }
}

/// 判定 `git …`。未列出的子命令與不在表中的選項一律詢問。
pub(super) fn check(args: &[ShellWord], scope: &Scope) -> Checked {
    // 前面的命令可能已改了 `.git/config`，`core.fsmonitor` 等設定會執行程式
    if scope.place.changed {
        return Err("git may read a config changed by an earlier command".to_string());
    }
    if let Some(name) = scope.place.vars.keys().find(|k| k.starts_with("GIT_") && !env_allowed(k)) {
        return Err(format!("{name} changes what git does"));
    }
    let Some((sub, rest)) = args.split_first() else {
        return Err("git without a subcommand".to_string());
    };
    if sub.is_wild() {
        return Err("unquoted wildcard in a git subcommand".to_string());
    }
    match sub.text().as_str() {
        "branch" => branch(rest, scope),
        "config" => config(rest),
        "describe" => operands(rest, scope, &DESCRIBE),
        "for-each-ref" => operands(rest, scope, &FOR_EACH_REF),
        "ls-files" => operands(rest, scope, &LS_FILES),
        "merge-base" => operands(rest, scope, &MERGE_BASE),
        "remote" => no_operands(rest, &REMOTE),
        "reflog" => reflog(rest),
        "rev-list" => operands(rest, scope, &REV_LIST),
        "rev-parse" => operands(rest, scope, &REV_PARSE),
        "shortlog" => operands(rest, scope, &SHORTLOG),
        "stash" => stash(rest),
        "status" => operands(rest, scope, &STATUS),
        "tag" => tag(rest, scope),
        "worktree" => worktree(rest),
        other => Err(format!("git {other} is not read-only yet")),
    }
}

/// 解析選項後，每個運算元依 FR-304-11 檢查路徑；萬用字元與 `:` 開頭的樣式（`:/`、`:!x`）不放行。
fn operands(args: &[ShellWord], scope: &Scope, spec: &Spec) -> Checked {
    let parsed = options::parse(args, spec)?;
    check_operands(&parsed.operands, scope)
}

fn check_operands(words: &[ShellWord], scope: &Scope) -> Checked {
    for word in words {
        if word.is_wild() {
            return Err(format!("unquoted wildcard in {}", word.text()));
        }
        if word.text().starts_with(':') {
            return Err(format!("pathspec magic in {}", word.text()));
        }
        scope.path(&word.text())?;
    }
    Ok(())
}

/// 只接受選項，不接受任何運算元。
fn no_operands(args: &[ShellWord], spec: &Spec) -> Checked {
    let parsed = options::parse(args, spec)?;
    match parsed.operands.first() {
        Some(word) => Err(format!("git takes no argument {}", word.text())),
        None => Ok(()),
    }
}

/// `--list` 必須接樣式（REQ 表「`--list` 加樣式」）；沒有 `--list` 時不能有名稱。
fn branch(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &BRANCH)?;
    if parsed.has(&["list"]) {
        return list_pattern(&parsed, scope);
    }
    no_operands_parsed(&parsed, "branch name")
}

/// `-l`／`--list` 必須接樣式；沒有 `-l` 時不能有名稱。
fn tag(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &TAG)?;
    if parsed.has(&["list", "l"]) {
        return list_pattern(&parsed, scope);
    }
    no_operands_parsed(&parsed, "tag name")
}

fn list_pattern(parsed: &options::Parsed, scope: &Scope) -> Checked {
    if parsed.operands.is_empty() {
        return Err("--list without a pattern is not read-only".to_string());
    }
    check_operands(&parsed.operands, scope)
}

fn no_operands_parsed(parsed: &options::Parsed, what: &str) -> Checked {
    match parsed.operands.first() {
        Some(word) => Err(format!("creates or changes a {what}: {}", word.text())),
        None => Ok(()),
    }
}

/// `git config --get <鍵>`：剛好一個鍵，不是萬用字元，也不以 `-` 開頭。
fn config(args: &[ShellWord]) -> Checked {
    match args {
        [flag, key] if flag.text() == "--get" && !key.is_wild() && !key.text().starts_with('-') => Ok(()),
        _ => Err("only `git config --get <key>` is read-only".to_string()),
    }
}

/// `git reflog`：沒有引數，或 `show`。
fn reflog(args: &[ShellWord]) -> Checked {
    match args {
        [] => Ok(()),
        [sub] if sub.text() == "show" => Ok(()),
        _ => Err("only `git reflog` and `git reflog show` are read-only".to_string()),
    }
}

/// `git stash list`；`stash show` 會印出內容，留到步驟 3。
fn stash(args: &[ShellWord]) -> Checked {
    match args {
        [sub] if sub.text() == "list" => Ok(()),
        _ => Err("only `git stash list` is read-only so far".to_string()),
    }
}

/// `git worktree list [--porcelain]`。
fn worktree(args: &[ShellWord]) -> Checked {
    let Some((sub, rest)) = args.split_first() else {
        return Err("git worktree without a subcommand".to_string());
    };
    if sub.text() != "list" {
        return Err(format!("git worktree {} changes the worktree list", sub.text()));
    }
    let parsed = options::parse(rest, &WORKTREE_LIST)?;
    no_operands_parsed(&parsed, "worktree")
}
