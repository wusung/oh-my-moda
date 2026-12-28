//! `git` 唯讀子命令（REQ-304 B，SA-333）。第 2 步：只放行 `status`。
//!
//! 其餘子命令在 `Read` 規則（步驟 3）與後續步驟完成前一律詢問。

use super::files::Scope;
use super::options::{self, Spec};
use super::Checked;
use crate::bash_script::ShellWord;

/// `git status` 的選項（REQ-304「git 清單」）。
const STATUS: Spec = Spec { flags: "sb", long: &["short", "porcelain", "ignored"], joined: true, ..Spec::NONE };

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

/// 判定 `git …`（第 2 步：只有 `status`）。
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
        "status" => status(rest, scope),
        other => Err(format!("git {other} is not read-only yet")),
    }
}

fn status(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &STATUS)?;
    // 路徑引數與其他引數都依 FR-304-11 檢查；`:` 開頭的樣式（`:/`、`:!x`）不放行
    for word in &parsed.operands {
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
