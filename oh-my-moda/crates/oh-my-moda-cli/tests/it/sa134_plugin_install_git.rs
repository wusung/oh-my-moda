//! SA-134 / REQ-125：`ommd plugin install <git 位址>`。
//!
//! 全程沙盒：假 HOME、不連外網。`https://github.com/` 與 `git@github.com:` 以 git 的
//! `url.<base>.insteadOf`（GIT_CONFIG_COUNT 環境變數）改寫到 tempdir 內的本機 bare repo。

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command as Std;

struct Sandbox {
    _tmp: tempfile::TempDir,
    home: PathBuf,
    mirror: PathBuf,
}

fn git(args: &[&str], cwd: &Path) {
    let st = Std::new("git")
        .args(args)
        .current_dir(cwd)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .unwrap();
    assert!(st.success(), "git {args:?} failed");
}

impl Sandbox {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let mirror = tmp.path().join("mirror");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(mirror.join("owner")).unwrap();
        Sandbox { _tmp: tmp, home, mirror }
    }

    /// 在 mirror/owner/<repo>.git 建 bare repo；`skill_body` 為 None 時不放 SKILL.md。
    fn repo(&self, repo: &str, skill_body: Option<&str>) {
        let work = self.mirror.join(format!("work-{repo}"));
        fs::create_dir_all(&work).unwrap();
        match skill_body {
            Some(body) => fs::write(work.join("SKILL.md"), format!("---\nname: {repo}\ndescription: {body}\n---\n{body}")).unwrap(),
            None => fs::write(work.join("README.md"), "no manifest").unwrap(),
        }
        git(&["init", "-q", "-b", "main"], &work);
        git(&["add", "."], &work);
        git(&["commit", "-q", "-m", "init"], &work);
        let bare = self.mirror.join("owner").join(format!("{repo}.git"));
        git(&["clone", "-q", "--bare", work.to_str().unwrap(), bare.to_str().unwrap()], &self.mirror);
    }

    fn ommd(&self, args: &[&str]) -> assert_cmd::assert::Assert {
        let base = format!("file://{}/", self.mirror.display());
        let mut cmd = Command::cargo_bin("ommd").unwrap();
        cmd.args(args)
            .env("HOME", &self.home)
            .env_remove("OMMD_SETTINGS_FILE")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_COUNT", "2")
            .env("GIT_CONFIG_KEY_0", format!("url.{base}.insteadOf"))
            .env("GIT_CONFIG_VALUE_0", "https://github.com/")
            .env("GIT_CONFIG_KEY_1", format!("url.{base}.insteadOf"))
            .env("GIT_CONFIG_VALUE_1", "git@github.com:")
            .timeout(std::time::Duration::from_secs(120));
        cmd.assert()
    }

    fn installed_dir(&self, repo: &str) -> PathBuf {
        self.home.join(".ommd/plugins/git/github.com/owner").join(repo)
    }

    /// 外掛根目錄下不得殘留暫存目錄（不留半安裝）。
    fn assert_no_staging(&self) {
        let root = self.home.join(".ommd/plugins");
        if let Ok(rd) = fs::read_dir(&root) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                assert!(!n.starts_with(".staging-"), "殘留暫存目錄 {n}");
            }
        }
    }
}

/// AC-125-01：owner/repo 安裝成功、檔案在安裝目錄、plugin list 顯示來源。
#[test]
fn shorthand_install_registers_and_lists_source() {
    let sb = Sandbox::new();
    sb.repo("demo", Some("demo plugin"));
    sb.ommd(&["plugin", "install", "owner/demo"])
        .success()
        .stdout(predicate::str::contains("從 git 位址安裝外掛：owner/demo"))
        .stdout(predicate::str::contains("外掛 'demo' 已安裝並啟用"));
    assert!(sb.installed_dir("demo").join("SKILL.md").is_file());
    sb.assert_no_staging();
    sb.ommd(&["plugin", "list"])
        .success()
        .stdout(predicate::str::contains("demo [enabled] source=owner/demo"));
}

/// AC-125-02：HTTPS 與 SSH 形式結果相同；--json 含來源與安裝結果（REQ-121 欄位）。
#[test]
fn https_and_ssh_install_with_json() {
    let sb = Sandbox::new();
    sb.repo("demo", Some("demo plugin"));
    sb.ommd(&["plugin", "install", "--json", "https://github.com/owner/demo.git"])
        .success()
        .stdout(predicate::str::contains(r#""plugin":"demo""#))
        .stdout(predicate::str::contains(r#""source":"https://github.com/owner/demo.git""#))
        .stdout(predicate::str::contains(r#""version":""#))
        .stdout(predicate::str::contains(r#""commandPrinted":false"#))
        .stdout(predicate::str::contains(r#""commandFailed":false"#))
        .stdout(predicate::str::contains(r#""hooks":{}"#))
        .stdout(predicate::str::contains(r#""mcpServers":[]"#))
        .stdout(predicate::str::contains(r#""agents":0"#))
        .stdout(predicate::str::contains(r#""commands":0"#));
    sb.ommd(&["plugin", "install", "git@github.com:owner/demo.git"]).success();
    assert!(sb.installed_dir("demo").join("SKILL.md").is_file());
    sb.ommd(&["plugin", "list"])
        .success()
        .stdout(predicate::str::contains("source=git@github.com:owner/demo.git"));
}

/// AC-125-03：位址不存在 → 非零、原因可辨識、不出現在清單、既有外掛不受影響。
#[test]
fn clone_failure_leaves_no_partial_install() {
    let sb = Sandbox::new();
    sb.repo("demo", Some("demo plugin"));
    sb.ommd(&["plugin", "install", "owner/demo"]).success();
    sb.ommd(&["plugin", "install", "owner/definitely-not-exist-sa134"])
        .failure()
        .stderr(predicate::str::contains("PLG_INSTALL_GIT_CLONE"));
    sb.assert_no_staging();
    assert!(!sb.installed_dir("definitely-not-exist-sa134").exists());
    sb.ommd(&["plugin", "list"])
        .success()
        .stdout(predicate::str::contains("definitely-not-exist-sa134").not())
        .stdout(predicate::str::contains("source=owner/demo"));
}

/// FR-125-03：缺 SKILL.md manifest → 拒絕安裝、不留半安裝、不寫註冊。
#[test]
fn missing_manifest_rejected_without_partial_install() {
    let sb = Sandbox::new();
    sb.repo("nomanifest", None);
    sb.ommd(&["plugin", "install", "owner/nomanifest"])
        .failure()
        .stderr(predicate::str::contains("PLG_INSTALL_GIT_MANIFEST"));
    sb.assert_no_staging();
    assert!(!sb.installed_dir("nomanifest").exists());
    sb.ommd(&["plugin", "list"]).success().stdout(predicate::str::contains("No plugins installed"));
}

/// AC-125-05：格式錯誤 → 退出碼 2、附格式範例，未嘗試 clone（不建立外掛目錄內容）。
#[test]
fn malformed_address_rejected_before_network() {
    let sb = Sandbox::new();
    for spec in ["a/b/c", "owner /repo", "git@github.com"] {
        sb.ommd(&["plugin", "install", spec])
            .code(2)
            .stderr(predicate::str::contains("無法解析 git 位址"))
            .stderr(predicate::str::contains("git@github.com:owner/repo.git、https://github.com/owner/repo.git、owner/repo"));
    }
    assert!(!sb.home.join(".ommd/plugins/git").exists());
}

/// FR-125-05：plugin update 對 git 來源重新取得並換版。
#[test]
fn update_refetches_git_source() {
    let sb = Sandbox::new();
    sb.repo("demo", Some("v1"));
    sb.ommd(&["plugin", "install", "owner/demo"]).success();
    // 推一個新版本到 bare repo
    let work = sb.mirror.join("work-demo");
    fs::write(work.join("SKILL.md"), "---\nname: demo\ndescription: v2\n---\nv2").unwrap();
    git(&["commit", "-q", "-am", "v2"], &work);
    git(&["push", "-q", sb.mirror.join("owner/demo.git").to_str().unwrap(), "main"], &work);
    sb.ommd(&["plugin", "update", "demo"])
        .success()
        .stdout(predicate::str::contains("外掛 'demo' 已更新"));
    let body = fs::read_to_string(sb.installed_dir("demo").join("SKILL.md")).unwrap();
    assert!(body.contains("v2"), "{body}");
    sb.assert_no_staging();
}
