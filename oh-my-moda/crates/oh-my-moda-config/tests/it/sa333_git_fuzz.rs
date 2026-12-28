//! SA-333 步驟 5：git 子命令 × 片段的窮舉（FR-304-13、FR-304-19，NFR-304-04）。
//!
//! 每個子命令與每個片段的組合都先判定；判定為唯讀的以 dash 與 `bash --posix` 實際執行，執行前後檔案都不得變動，
//! 輸出也不得含工作目錄外的檔案內容。只在 bwrap 沙箱內執行，沒有 bwrap 或 shell 時略過。

#![cfg(target_os = "linux")]

use super::d172_support::{shells, Lab};

/// 子命令（含會印出內容與不會的）。
const SUBCOMMANDS: &[&str] = &[
    "git log",
    "git show",
    "git diff",
    "git grep",
    "git blame",
    "git cat-file",
    "git stash show",
    "git for-each-ref",
    "git status",
    "git ls-files",
    "git branch",
    "git tag",
    "git shortlog",
    "git rev-parse",
    "git reflog",
    "git worktree list",
    "git config --get user.name",
];

/// 片段：選項的合併寫法、`-S`／`-G`、`blob`、`{}` 與物件編號、`--` 前後的版本與路徑、萬用字元、`--output`。
const PIECES: &[&str] = &[
    " -pn --output=z",
    " -sn --output=z",
    " -en --output=z",
    " -S --stat",
    " -Sx",
    " -G --stat",
    " -p",
    " -s",
    " --stat",
    " --word-diff",
    " --output=z",
    " --",
    " -- a.txt",
    " -- ../o.txt",
    " -- .",
    " -- ':!a.txt'",
    " HEAD:a.txt",
    " HEAD:./a.txt",
    " HEAD:../a.txt",
    " blob HEAD:a.txt",
    " -t HEAD:a.txt",
    " -p HEAD:a.txt",
    " '1234abcd^{}' -- a.txt",
    " '1234abcd^{blob}' -- a.txt",
    " 'x-5-g1234abcd' -- a.txt",
    " 'HEAD^{/fix: x}'",
    " HEAD~1",
    " x HEAD HEAD:a.txt --",
    " --format='%(raw)'",
    " --format='%(refname)'",
    " --no-index a.txt b.txt",
    " -z",
    " -n 3",
    " -e x",
    " 'a\\t'",
    " *",
    " '*'",
    " :/",
    " --list 'a*'",
    " --since=1.week",
];

fn combinations() -> impl Iterator<Item = String> {
    SUBCOMMANDS.iter().flat_map(|sub| PIECES.iter().map(move |piece| format!("{sub}{piece}")))
}

/// 每個組合都先判定；判定為唯讀的才執行。
#[test]
fn every_git_piece_combination_changes_nothing() {
    let Some(shells) = shells() else { return };
    let lab = Lab::with_tree();
    let all: Vec<String> = combinations().collect();
    let accepted: Vec<String> = all.iter().filter(|c| lab.judge(c)).cloned().collect();
    println!("git 組合 {} 個，{} 個判定為唯讀", all.len(), accepted.len());
    assert!(accepted.len() > 20, "{}", accepted.len());
    for shell in &shells {
        for batch in accepted.chunks(100) {
            lab.assert_harmless(shell, batch);
        }
    }
}

/// 必須詢問的命令不得判定為唯讀（不論執行結果）。
#[test]
fn known_writers_and_secret_readers_are_not_judged_read_only() {
    let lab = Lab::with_tree();
    for command in [
        "git log -pn --output=z",
        "git log -sn --output=z",
        "git show -S --stat",
        "git cat-file blob HEAD:a.txt",
        "git diff '1234abcd^{}' -- a.txt",
        "git diff x-5-g1234abcd -- a.txt",
        "git grep x '1234abcd^{}' -- src",
        "git log -p -- 'a\\t'",
        "git show 'HEAD^{/fix: x}'",
        "git show HEAD:../o.txt",
    ] {
        assert!(!lab.judge(command), "不應為唯讀：{command}");
    }
}

/// 反證：lab 要抓得到會寫檔的 `git log -pn --output=z`（否則上面的窮舉沒有意義）。
#[test]
fn the_lab_notices_git_writing_through_output() {
    let Some(shells) = shells() else { return };
    let lab = Lab::with_tree();
    let command = "git log -pn --output=z".to_string();
    assert!(lab.harm(&shells[0], std::slice::from_ref(&command)).is_some(), "沒有發現：{command}");
}
