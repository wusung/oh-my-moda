//! SA-377 單元測試：git 遠端來源的純解析邏輯與 linked worktree 名稱判定。
//! `run_git` 的查詢行為在整合測試 `tests/it/sa377_statusline_git.rs` 驗證（第 2 個 commit）。

use super::*;

#[test]
fn https_帶帳密去掉使用者資訊且不進入輸出() {
    // AC-076-11：帶帳密的 origin，欄位正確且整份 JSON 不含 `tok`（此處測解析）。
    assert_eq!(
        parse_origin("https://user:tok@github.com/ex/repo.git"),
        Some(RepoInfo {
            host: "github.com".into(),
            owner: "ex".into(),
            name: "repo".into(),
        })
    );
}

#[test]
fn git_at_語法的子群組_owner含斜線() {
    assert_eq!(
        parse_origin("git@gitlab.com:g/sub/r.git"),
        Some(RepoInfo {
            host: "gitlab.com".into(),
            owner: "g/sub".into(),
            name: "r".into(),
        })
    );
}

#[test]
fn ssh_ipv6_host保留方括號() {
    assert_eq!(
        parse_origin("ssh://git@[::1]:22/g/r.git"),
        Some(RepoInfo {
            host: "[::1]".into(),
            owner: "g".into(),
            name: "r".into(),
        })
    );
}

#[test]
fn ssh_連接埠不進入_host() {
    assert_eq!(
        parse_origin("ssh://git@gitlab.com:2222/g/sub/r.git"),
        Some(RepoInfo {
            host: "gitlab.com".into(),
            owner: "g/sub".into(),
            name: "r".into(),
        })
    );
}

#[test]
fn 沒有_git_suffix_照常解析() {
    assert_eq!(
        parse_origin("https://github.com/ex/repo"),
        Some(RepoInfo {
            host: "github.com".into(),
            owner: "ex".into(),
            name: "repo".into(),
        })
    );
}

#[test]
fn 查詢字串與_fragment不進入欄位() {
    assert_eq!(
        parse_origin("https://github.com/ex/repo.git?a=1&b=2#frag"),
        Some(RepoInfo {
            host: "github.com".into(),
            owner: "ex".into(),
            name: "repo".into(),
        })
    );
}

#[test]
fn 結尾的_斜線與_git皆被去掉() {
    assert_eq!(
        parse_origin("http://github.com/ex/repo.git/"),
        Some(RepoInfo {
            host: "github.com".into(),
            owner: "ex".into(),
            name: "repo".into(),
        })
    );
}

#[test]
fn host_port_is_stripped() {
    assert_eq!(
        parse_origin("https://github.com:8443/ex/repo.git"),
        Some(RepoInfo {
            host: "github.com".into(),
            owner: "ex".into(),
            name: "repo".into(),
        })
    );
}

#[test]
fn 帳密含斜線的_https仍解析正確() {
    assert_eq!(
        parse_origin("https://user:p/w@github.com/ex/repo"),
        Some(RepoInfo {
            host: "github.com".into(),
            owner: "ex".into(),
            name: "repo".into(),
        })
    );
}

#[test]
fn 路徑含_at_省略() {
    assert_eq!(parse_origin("https://github.com/ex/re@po"), None);
}

#[test]
fn scp_host含_at_省略_不洩漏密碼() {
    assert_eq!(parse_origin("user:p@ss@host:g/r.git"), None);
}

#[test]
fn 本機路徑第一個冒號前有斜線省略() {
    assert_eq!(parse_origin("/home/a@b:c/d"), None);
    assert_eq!(parse_origin("./repo.git"), None);
    assert_eq!(parse_origin("repo.git"), None);
}

#[test]
fn file_url不解析() {
    assert_eq!(parse_origin("file:///home/ubuntu/repo.git"), None);
}

#[test]
fn 只有一段路徑缺少_owner或_name() {
    assert_eq!(parse_origin("https://github.com/repo"), None);
    assert_eq!(parse_origin("https://github.com/ex/"), None);
    assert_eq!(parse_origin("https://github.com/"), None);
    assert_eq!(parse_origin(""), None);
}

#[test]
fn 不支援的_scheme不解析() {
    assert_eq!(parse_origin("ftp://host/x/y.git"), None);
}

#[test]
fn git_dotgit_repeat只去掉一次() {
    assert_eq!(
        parse_origin("git@h:g/r.git.git"),
        Some(RepoInfo {
            host: "h".into(),
            owner: "g".into(),
            name: "r.git".into(),
        })
    );
}

/// `linked_name`：git-dir 等於 `<common-dir>/worktrees/<名稱>` 時才回傳名稱。
#[test]
fn linked_name_cases() {
    // 正常 linked worktree。
    assert_eq!(
        linked_name(Path::new("/repo/.git/worktrees/foo"), Path::new("/repo/.git")),
        Some("foo".to_string())
    );
    // 主工作樹：git-dir 與 common-dir 相同。
    assert_eq!(
        linked_name(Path::new("/repo/.git"), Path::new("/repo/.git")),
        None
    );
    // 目錄本身叫 worktrees 的主工作樹，不得誤判。
    assert_eq!(
        linked_name(Path::new("/x/worktrees/repo/.git"), Path::new("/x/worktrees/repo/.git")),
        None
    );
    // submodule 的 git-dir 與 common-dir 相同。
    assert_eq!(
        linked_name(Path::new("/repo/.git/modules/m"), Path::new("/repo/.git/modules/m")),
        None
    );
    // worktrees 下但沒有名稱。
    assert_eq!(
        linked_name(Path::new("/repo/.git/worktrees/"), Path::new("/repo/.git")),
        None
    );
}

/// 以暫存 repo 實際執行：linked worktree 的子目錄取得名稱且不含換行，
/// 主工作樹取得 None；已過期的 deadline 不啟動 git。
#[test]
fn git_worktree_name_real_repo() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    let wt = tmp.path().join("wt");
    let status = std::process::Command::new("git")
        .args(["init", "--quiet", repo.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success());
    let status = std::process::Command::new("git")
        .args([
            "-C",
            repo.to_str().unwrap(),
            "worktree",
            "add",
            "--quiet",
            wt.to_str().unwrap(),
            "-b",
            "wt-branch",
        ])
        .status()
        .unwrap();
    assert!(status.success());
    let wt_sub = wt.join("sub");
    std::fs::create_dir_all(&wt_sub).unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    // worktree 子目錄：名稱不含換行。
    let name = git_worktree_name(&wt_sub, deadline);
    assert_eq!(name, Some("wt".to_string()), "{name:?}");
    // 主工作樹：None。
    assert_eq!(git_worktree_name(&repo, deadline), None);
    // 已過期的 deadline 不啟動 git。
    let past = Instant::now() - Duration::from_secs(1);
    assert_eq!(git_worktree_name(&wt_sub, past), None);
}
