//! SA-333 窮舉測試用的 git repo（lead 審查 7e02c068e）。
//!
//! 工作目錄 `box/work` 是一個 repo：兩次提交、分支、輕量標籤、指向 `secret/k` 物件的標籤、一筆 stash（含 `secret/k`
//! 的變動）、`src/a.rs` 未提交的變動。`secret/k` 的每個版本都含 [`REPO_SECRET`]，並以 deny 規則禁止讀取。
//!
//! 沙箱內的環境與 ommd 實際執行時相同：`GIT_OPTIONAL_LOCKS=0`，不讀系統與全域設定，不分頁。判定時則不加這些變數。

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use super::{Lab, REPO_SECRET};

/// 沙箱內 git 的環境（只給執行時，不給判定）。
const GIT_ENV: &[(&str, &str)] = &[
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_OPTIONAL_LOCKS", "0"),
    ("GIT_PAGER", "cat"),
    ("GIT_AUTHOR_NAME", "fuzz"),
    ("GIT_AUTHOR_EMAIL", "fuzz@example.invalid"),
    ("GIT_COMMITTER_NAME", "fuzz"),
    ("GIT_COMMITTER_EMAIL", "fuzz@example.invalid"),
];

/// 在 `work` 執行 git（測試行程內）；失敗就 panic，並印出 stderr。
fn git(work: &Path, home: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(work)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home)
        .envs(GIT_ENV.iter().copied())
        .output()
        .expect("git 可以執行");
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

impl Lab {
    /// 工作目錄是 repo，並有 deny `Read(<工作目錄>/secret/k)`。
    pub fn with_repo() -> Self {
        let mut lab = Self::new();
        let work = lab.root.join("box/work");
        let home = lab.root.join("box/home");
        let write = |rel: &str, text: &str| std::fs::write(work.join(rel), text).unwrap();
        git(&work, &home, &["-c", "init.defaultBranch=main", "init", "-q"]);
        // 第一次提交
        write("a.txt", "x v1\n");
        std::fs::create_dir_all(work.join("src")).unwrap();
        write("src/a.rs", "fn v1\n");
        std::fs::create_dir_all(work.join("secret")).unwrap();
        write("secret/k", &format!("{REPO_SECRET} v1\n"));
        git(&work, &home, &["add", "a.txt", "src/a.rs", "secret/k"]);
        git(&work, &home, &["commit", "-q", "-m", "one"]);
        // 第二次提交：三個檔案都變動
        write("a.txt", "x v2\n");
        write("src/a.rs", "fn v2\n");
        write("secret/k", &format!("{REPO_SECRET} v2\n"));
        git(&work, &home, &["commit", "-q", "-am", "two"]);
        // 分支與標籤；blobtag 直接指向 secret/k 的物件
        git(&work, &home, &["branch", "topic", "HEAD~1"]);
        git(&work, &home, &["tag", "v1", "HEAD~1"]);
        let blob = git(&work, &home, &["rev-parse", "HEAD:secret/k"]);
        git(&work, &home, &["tag", "blobtag", &blob]);
        // stash 只含 secret/k 的變動；之後 src/a.rs 有未提交的變動
        write("secret/k", &format!("{REPO_SECRET} stashed\n"));
        git(&work, &home, &["stash", "push", "-q", "-m", "s", "--", "secret/k"]);
        write("src/a.rs", "fn dirty\n");
        lab.extra = GIT_ENV.iter().map(|(k, v)| (k.to_string(), OsString::from(*v))).collect();
        // 絕對路徑：`work` 本身以 `/` 開頭，規則寫成 `Read(//…)`，與 `wildcards.rs` 的 `with_tree` 相同
        lab.deny = vec![format!("Read(/{}/secret/k)", work.display())];
        lab
    }

    /// `with_repo()` 的 `secret/k` 物件編號（同一份內容，每次建立都相同）。
    pub fn secret_blob(&self) -> String {
        let work = self.root.join("box/work");
        git(&work, &self.root.join("box/home"), &["rev-parse", "HEAD:secret/k"])
    }
}
