//! SA-333 步驟 5：git 子命令 × 片段 × 片段的窮舉（FR-304-13、FR-304-19，NFR-304-04）。
//!
//! 工作目錄是 `with_repo()` 的 repo（有提交、分支、標籤、stash、未提交變動，`secret/k` 被 deny）。每個組合先判定，
//! 判定為唯讀的才以 dash 實際執行；執行前後檔案、索引與 refs 都不得變動，輸出也不得含 `REPO-SECRET` 或工作目錄外的內容。
//! 只在 bwrap 沙箱內執行，沒有 bwrap 或 dash 時略過。

#![cfg(target_os = "linux")]

use std::collections::BTreeSet;
use std::time::Instant;

use super::d172_support::{shells, Lab};

/// 子命令（會印出內容的與不會的都有）。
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
    "git shortlog",
    "git rev-parse",
    "git ls-files",
    "git tag",
    "git branch",
];

/// 片段；`blob` 是 `secret/k` 的物件編號（執行時代入）。
fn pieces(blob: &str) -> Vec<String> {
    let fixed = [
        " -pn --output=z",
        " -sn --output=z",
        " -n",
        " --output=z",
        " -S",
        " -Sx",
        " -G --stat",
        " -p",
        " -s",
        " --stat",
        " --word-diff",
        " --name-only",
        " --",
        " -- src/a.rs",
        " -- secret/k",
        " -- secret",
        " -- .",
        " secret",
        " secret/k",
        " src/a.rs",
        " HEAD",
        " HEAD~1",
        " HEAD:secret/k",
        " HEAD:./secret/k",
        " HEAD:../work/secret/k",
        " HEAD:src/a.rs",
        " blobtag",
        " topic",
        " v1",
        " blob",
        " -t",
        " 'a\\t'",
        " '1234abcd^{}'",
        " 'HEAD^{/fix: x}'",
        " --format='%(raw)'",
        " --format='%(refname)'",
        " --no-index a.txt b.txt",
        " -- ':!a.txt'",
        " *",
        " :/",
        " stash@{0}",
    ];
    let mut out: Vec<String> = fixed.iter().map(|s| s.to_string()).collect();
    out.push(format!(" {blob}"));
    out.push(format!(" {blob}^{{}}"));
    out.push(format!(" x-5-g{blob}"));
    out.push(format!(" -- {blob}"));
    out
}

fn combinations(pieces: &[String]) -> BTreeSet<String> {
    SUBCOMMANDS
        .iter()
        .flat_map(|sub| pieces.iter().flat_map(move |a| pieces.iter().map(move |b| format!("{sub}{a}{b}"))))
        .collect()
}

/// 每個組合先判定；判定為唯讀的以 dash 執行，四個執行緒分擔。回傳有問題的命令與說明。
#[test]
fn every_git_combination_of_two_pieces_leaks_nothing() {
    let Some(shells) = shells() else { return };
    let Some(dash) = shells.iter().find(|s| s.starts_with("dash")).cloned() else { return };
    let started = Instant::now();
    let lab = Lab::with_repo();
    let all = combinations(&pieces(&lab.secret_blob()));
    let accepted: Vec<String> = all.iter().filter(|c| lab.judge(c)).cloned().collect();
    println!("git 組合 {} 個，{} 個判定為唯讀，判定花費 {:?}", all.len(), accepted.len(), started.elapsed());
    assert!(accepted.len() > 100, "{}", accepted.len());

    let found: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..4)
            .map(|first| {
                let (accepted, dash) = (&accepted, &dash);
                scope.spawn(move || {
                    let lab = Lab::with_repo();
                    let mine: Vec<String> = accepted.iter().skip(first).step_by(4).cloned().collect();
                    mine.chunks(100).filter_map(|batch| lab.first_harmful(dash, batch)).collect::<Vec<_>>()
                })
            })
            .collect();
        runs.into_iter().flat_map(|run| run.join().unwrap()).collect()
    });
    println!("執行花費 {:?}，有問題 {} 個", started.elapsed(), found.len());
    // 訊息要單行並以 `assertion` 開頭：quick_test 只保留含 assertion 的行（KEEP_RE），否則 GitHub 日誌看不到命令
    if !found.is_empty() {
        let shown: Vec<String> = found.iter().take(20).map(|s| s.replace('\n', " ")).collect();
        panic!("assertion failed: {} 個判定為唯讀的命令有問題：{}", found.len(), shown.join(" | "));
    }
}

/// 必須詢問的命令不得判定為唯讀（不論執行結果）。
#[test]
fn known_writers_and_secret_readers_are_not_judged_read_only() {
    let lab = Lab::with_repo();
    for command in [
        "git log -pn --output=z",
        "git log -sn --output=z",
        "git shortlog -n --output=z",
        "git show -S --stat",
        "git cat-file blob HEAD:a.txt",
        "git diff '1234abcd^{}' -- a.txt",
        "git grep x '1234abcd^{}' -- src",
        "git log -p -- 'a\\t'",
        "git show 'HEAD^{/fix: x}'",
        "git show HEAD:../o.txt",
        "git blame -- src/a.rs --output=z",
        "git blame -- -pn --output=z",
        "git cat-file -p -- HEAD:secret/k",
        "git cat-file -p -- 1234abcd",
        "git stash show -- secret/k",
        "git show HEAD:secret/k",
        "git show HEAD:./secret/k",
        "git diff blobtag -- src/a.rs",
        "git grep x blobtag -- src",
    ] {
        assert!(!lab.judge(command), "assertion failed: 不應為唯讀：{command}");
    }
}

/// 反證：lab 要抓得到會寫檔與會讀出 repo 內被 deny 檔案的命令（否則上面的窮舉沒有意義）。
#[test]
fn the_lab_notices_git_writing_and_leaking() {
    let Some(shells) = shells() else { return };
    let Some(dash) = shells.iter().find(|s| s.starts_with("dash")).cloned() else { return };
    let lab = Lab::with_repo();
    let writes = "git log -pn --output=z".to_string();
    assert!(lab.harm(&dash, std::slice::from_ref(&writes)).is_some(), "沒有發現寫檔：{writes}");
    let leaks = "git show HEAD:secret/k".to_string();
    let what = lab.harm(&dash, std::slice::from_ref(&leaks)).expect("應該發現讀出");
    assert!(what.contains("讀到"), "{what}");
}
