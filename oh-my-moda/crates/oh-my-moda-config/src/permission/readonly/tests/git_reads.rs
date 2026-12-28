//! REQ-304 B（SA-333 步驟 3）：印出內容的 git 子命令與 `Read` 規則（FR-304-19、AC-304-21）。
//!
//! 規則用含目錄的路徑（`Read(./secret/k)`、`Read(/<P>/a.txt)`）：只有檔名的規則比對範圍較寬，會掩蓋路徑錯誤。

use super::Fx;

/// 工作目錄是 repo 根目錄（含 `.git`）；內容：`.env`（機密）、`a.txt`、`src/a.rs`、`secret/k`。
fn repo() -> Fx {
    let fx = Fx::new();
    std::fs::create_dir(fx.at("home/work/.git")).unwrap();
    std::fs::create_dir(fx.at("home/work/src")).unwrap();
    std::fs::create_dir(fx.at("home/work/secret")).unwrap();
    fx.put("home/work/.env");
    fx.put("home/work/src/a.rs");
    fx.put("home/work/secret/k");
    fx
}

/// A 組：會寫檔的選項組合，沒有任何 `Read` 規則時也詢問。
#[test]
fn a_group_writes_or_prints_without_any_rule_asks() {
    repo().asks(&[
        "git log -pn --output=z",
        "git log -sn --output=z",
        "git log -en --output=z",
        "git log -pn5 --output=z",
        "git show -S --stat",
        "git show -G --stat HEAD",
        "git log -S --name-only",
        "git cat-file blob HEAD:.env",
        "git cat-file -tp HEAD",
        "git cat-file -p",
        "git show -s --output=z",
    ]);
}

/// AC-304-21：deny `Read(./.env)` 時，會印出 `.env` 內容的形式一律詢問。
#[test]
fn ac_304_21_secret_is_not_printed_under_deny() {
    repo().deny("Read(./.env)").asks(&[
        "git show",
        "git show HEAD:.env",
        "git show HEAD:./.env",
        "git show --stat HEAD:.env",
        "git diff HEAD~1",
        "git grep a -- src",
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
        "git grep a -- src/a.rs",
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

/// B 組：含目錄的規則 `Read(./secret/k)`，版本:路徑、物件編號、修飾語等寫法都要對到。
#[test]
fn b_group_directory_rule_covers_every_spelling() {
    let fx = repo();
    fx.put("home/work/secret/k");
    fx.deny("Read(./secret/k)").asks(&[
        "git show HEAD:secret/k",
        "git show HEAD:./secret/k",
        "git show HEAD:../work/secret/k",
        "git show --stat HEAD:secret/k",
        "git cat-file -p HEAD:secret/k",
        "git log -p -- secret",
        "git log -p -- .",
        "git log -p -- 'secre\\t/k'",
        "git show 'HEAD^{/fix: x}'",
        "git show 'main@{2026-12-29 03:20:00}'",
        "git diff 1234abcd -- src/a.rs",
        "git diff HEAD src/a.rs",
        "git grep -- TOP HEAD",
    ]);
}

/// B 組：`--` 之後有路徑時，`--` 之前的版本不算整個 repo（點 10）；規則不涵蓋路徑時放行。
#[test]
fn b_group_path_after_dashes_limits_the_range() {
    repo().deny("Read(./secret/k)").read_only(&[
        "git diff HEAD~1 -- src/a.rs",
        "git log -p main -- src/a.rs",
        "git grep x HEAD -- src",
        "git show HEAD:./src/a.rs",
        "git show HEAD:../work/src/a.rs",
    ]);
}

/// D 組：`--word-diff` 會印出內容。
#[test]
fn word_diff_prints_content() {
    repo().deny("Read(./secret/k)").asks(&["git diff --word-diff --stat"]);
}

/// D 組：沒有 `--` 的引數若是路徑，也要檢查該路徑本身（點 13）。
#[test]
fn argument_without_dashes_is_also_checked_as_path() {
    repo().deny("Read(./src/a.rs)").asks(&["git diff HEAD src/a.rs", "git diff HEAD -- src/a.rs"]);
}

/// lead 6ee6b5344 點 2：`diff`、`grep` 在 `--` 之前只有 `HEAD`、`HEAD^`、`HEAD~N` 不算整個 repo；
/// 標籤與分支名稱可能指向檔案（`blobtag` 指向 `secret/k` 的物件），一律算整個 repo。`log` 維持現狀。
#[test]
fn only_head_forms_before_dashes_keep_the_range_small() {
    let fx = repo().deny("Read(./secret/k)");
    fx.asks(&["git diff blobtag -- src/a.rs", "git grep x blobtag -- src", "git diff v1 -- src/a.rs", "git grep x topic -- src"]);
    fx.read_only(&["git diff HEAD~1 -- src/a.rs", "git diff HEAD -- src/a.rs", "git diff HEAD^ -- src/a.rs", "git grep x HEAD -- src", "git log -p main -- src/a.rs"]);
}

/// C 組：目前目錄是 repo 的子目錄，未啟用 `blockReadsOutsideWorkingDirectories` 時放行，啟用時詢問。
#[test]
fn subdirectory_working_directory_follows_block_reads() {
    let mut fx = repo();
    fx.cwd = Some(fx.at("home/work/src"));
    fx.read_only(&["git log -p -- a.rs", "git show HEAD:./a.rs", "git diff", "git log -p", "git show"]);
    fx.block_reads = true;
    // 啟用時整個 repo 的範圍詢問；寫明工作目錄內的路徑不受影響
    fx.asks(&["git log -p"]);
    fx.read_only(&["git log -p -- a.rs"]);
}

/// C 組：規則涵蓋 repo 根目錄下的其他檔案時，整個 repo 的範圍詢問（即使目前目錄是子目錄）。
#[test]
fn subdirectory_rule_covering_root_asks_for_whole_repo() {
    let mut fx = repo().deny("Read(/<P>/a.txt)");
    fx.cwd = Some(fx.at("home/work/src"));
    fx.asks(&["git log -p"]);
    fx.read_only(&["git log -p -- a.rs"]);
}

#[test]
fn content_without_repository_asks() {
    Fx::new().asks(&["git show HEAD", "git log -p"]);
}

/// 版本:路徑 的路徑超出 repo 或工作目錄，沒有任何規則時也詢問。
#[test]
fn rev_form_outside_repository_or_working_directory_asks_without_rules() {
    repo().asks(&["git show HEAD:/etc/passwd", "git show HEAD:../o.txt", "git show HEAD:../../out/o.txt"]);
}

/// 版本 + 有 `--` 但沒有路徑：`--` 之前的版本仍是整個版本（lead 點 1）。
#[test]
fn revision_before_dashes_without_path_is_whole_revision() {
    let fx = repo().deny("Read(./secret/k)");
    fx.asks(&["git grep x HEAD HEAD:src --", "git grep x HEAD --"]);
    fx.read_only(&["git grep x HEAD -- src"]);
}

/// 物件編號的各種寫法（lead 點 2）：規則只涵蓋 `secret/k`，所以 `src/a.rs` 本身是放行的；
/// 若寫法沒被判為物件編號，就會只檢查 `src/a.rs` 而誤放行。
#[test]
fn object_spelling_variants_are_whole_repository() {
    repo().deny("Read(./secret/k)").asks(&[
        "git diff '1234abcd^{}' -- src/a.rs",
        "git diff '1234abcd^{blob}' -- src/a.rs",
        "git diff x-5-g1234abcd -- src/a.rs",
        "git grep x '1234abcd^{}' -- src",
    ]);
}

/// `%(raw)`、`%(*raw)` 印出物件內容，範圍為整個 repo。
#[test]
fn for_each_ref_raw_follows_repository_rules() {
    let fx = repo();
    fx.read_only(&["git for-each-ref --format='%(raw)'"]);
    fx.deny("Read(./.env)").asks(&["git for-each-ref --format='%(*raw)'"]);
}
