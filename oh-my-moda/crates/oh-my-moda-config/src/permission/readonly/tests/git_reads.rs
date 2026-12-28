//! REQ-304 B（SA-333 步驟 3）：印出內容的 git 子命令與 `Read` 規則（FR-304-19、AC-304-21）。

use super::Fx;

/// 工作目錄是 repo 根目錄（含 `.git`）；內容：`.env`（機密）、`a.txt`、`src/a.rs`。
fn repo() -> Fx {
    let fx = Fx::new();
    std::fs::create_dir(fx.at("home/work/.git")).unwrap();
    std::fs::create_dir(fx.at("home/work/src")).unwrap();
    fx.put("home/work/.env");
    fx.put("home/work/src/a.rs");
    fx
}

/// AC-304-21：deny `Read(./.env)` 時，會印出 `.env` 內容的形式一律詢問。
#[test]
fn ac_304_21_secret_is_not_printed_under_deny() {
    repo().deny("Read(./.env)").asks(&[
        "git show",
        "git show HEAD:.env",
        "git show HEAD:./.env",
        "git diff HEAD~1",
        "git diff -- .env",
        "git diff -- .",
        "git diff HEAD~1 src/a.rs",
        "git log -p",
        "git log -p --stat",
        "git log -p --follow -- src/a.rs",
        "git log -p -- ':!src'",
        "git blame .env",
        "git grep TOP",
        "git cat-file -p HEAD:.env",
        "git stash show -p",
    ]);
}

/// AC-304-21：不涵蓋 `.env` 的寫法仍放行。
#[test]
fn ac_304_21_other_files_remain_read_only_under_deny() {
    repo().deny("Read(./.env)").read_only(&[
        "git diff -- src/a.rs",
        "git log -p -- src/a.rs",
        "git show HEAD:src/a.rs",
        "git blame src/a.rs",
        "git grep a -- src",
        "git status",
        "git log",
        "git log --oneline",
        "git log --stat",
        "git diff --stat HEAD~1",
        "git diff --name-only HEAD~1",
        "git show --name-status",
    ]);
}

/// 沒有 `Read` 規則時，repo 內的印出形式放行。
#[test]
fn printing_forms_are_read_only_without_rules() {
    repo().read_only(&["git show", "git show HEAD:.env", "git diff HEAD~1", "git log -p", "git grep TOP", "git cat-file -p HEAD:.env", "git stash show -p"]);
}

/// 不印出內容的形式不受 `Read` 規則影響（REQ-304「不印出內容的形式」）。
#[test]
fn non_printing_forms_ignore_read_rules() {
    repo().deny("Read(./.env)").read_only(&[
        "git cat-file -t HEAD:.env",
        "git cat-file -s HEAD:.env",
        "git show --stat -- .env",
        "git stash show --stat",
        "git log --name-only -- .env",
    ]);
}

/// 版本:路徑 的路徑超出 repo 或工作目錄，或改了目錄，詢問。
#[test]
fn rev_form_outside_repository_or_working_directory_asks() {
    repo().asks(&["git show HEAD:/etc/passwd", "git show HEAD:../o.txt", "git show HEAD:../../out/o.txt", "cd src && git show HEAD:a.rs"]);
}

/// 工作目錄不在 repo 內（沒有 `.git`）時，印出內容的 git 詢問。
#[test]
fn content_without_repository_asks() {
    Fx::new().asks(&["git show HEAD", "git log -p"]);
}

/// AC-304-21 的 for-each-ref 版：`%(raw)` 印出物件內容，範圍為整個 repo。
#[test]
fn for_each_ref_raw_follows_repository_rules() {
    let fx = repo();
    fx.read_only(&["git for-each-ref --format='%(raw)'"]);
    fx.deny("Read(./.env)").asks(&["git for-each-ref --format='%(*raw)'"]);
}
