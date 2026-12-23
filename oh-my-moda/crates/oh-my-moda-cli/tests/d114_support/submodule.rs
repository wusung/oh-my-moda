//! 含 submodule 的測試 repo。

use super::Sandbox;
use std::io::Write;
use std::process::{Command, Stdio};

/// 執行 git，以 `input` 為 stdin，回傳去除空白的 stdout。
#[track_caller]
fn git_out(sb: &Sandbox, args: &[&str], input: &str) -> String {
    let mut child = Command::new("git")
        .current_dir(sb.path("proj"))
        .env("HOME", sb.path("home"))
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// `proj` 內有 submodule `sub`：
/// - `plain`：加入 submodule 之前的分支；`main`：加入之後；
/// - 目前分支 `topic`：比 `main` 多一個 commit，含 `a.txt` 與 submodule 指標變更；
/// - 屬性對所有 `*.txt` 套用 `filter=x diff=x`；兩邊的 `a.txt` 都有未提交的修改。
pub fn superproject(sb: &Sandbox) {
    for dir in ["lib", "proj"] {
        sb.repo(dir);
        sb.write(&format!("{dir}/.gitattributes"), "*.txt filter=x diff=x\n");
        sb.git(dir, &["add", ".gitattributes"]);
        sb.git(dir, &["commit", "-q", "-m", "attributes"]);
    }
    sb.git("proj", &["branch", "plain"]);
    sb.git("proj", &["-c", "protocol.file.allow=always", "submodule", "--quiet", "add", "../lib", "sub"]);
    sb.git("proj", &["commit", "-q", "-m", "submodule"]);
    sb.git("proj", &["checkout", "-q", "-b", "topic"]);
    for dir in ["proj/sub", "proj"] {
        sb.write(&format!("{dir}/a.txt"), "two\n");
        sb.git(dir, &["commit", "-q", "-a", "-m", "change"]);
    }
    make_dirty(sb, &["proj", "proj/sub"]);
}

/// 改成同樣大小的其他內容：git 必須執行 clean 才能比較。
pub fn make_dirty(sb: &Sandbox, dirs: &[&str]) {
    for dir in dirs {
        sb.write(&format!("{dir}/a.txt"), "six\n");
    }
}

/// 建立分支 `rules`，其 `REVIEW.md` 是指向 commit 的 gitlink：`git show rules:REVIEW.md` 會顯示
/// 該 commit。那個 commit 有簽章，並含 submodule 指標變更。
pub fn gitlink_review_md(sb: &Sandbox) {
    let rev = |spec: &str| git_out(sb, &["rev-parse", spec], "");
    let who = "t <t@example.invalid> 1700000000 +0000";
    let signed = format!(
        "tree {}\nparent {}\nauthor {who}\ncommitter {who}\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n fake\n -----END PGP SIGNATURE-----\n\nsigned\n",
        rev("topic^{tree}"),
        rev("main"),
    );
    let signed = git_out(sb, &["hash-object", "-t", "commit", "-w", "--stdin"], &signed);
    let tree = git_out(sb, &["mktree"], &format!("160000 commit {signed}\tREVIEW.md\n"));
    let commit = git_out(sb, &["commit-tree", &tree, "-m", "rules"], "");
    sb.git("proj", &["branch", "rules", &commit]);
}
