//! `code_review` 單元測試（REQ-265）。
//! 堆疊偵測測試會建立暫存 git 倉庫並切換分支，驗證 `find_stacked_branches`。

use super::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn init_git_repo(dir: &Path) {
    Command::new("git")
        .current_dir(dir)
        .args(["init", "-q"])
        .status()
        .expect("git init failed");
    Command::new("git")
        .current_dir(dir)
        .args(["config", "user.email", "test@test"])
        .status()
        .expect("git config email failed");
    Command::new("git")
        .current_dir(dir)
        .args(["config", "user.name", "test"])
        .status()
        .expect("git config name failed");
}

fn commit_file(repo: &Path, name: &str, content: &str, message: &str) {
    let path = repo.join(name);
    fs::write(&path, content).expect("write file");
    Command::new("git")
        .current_dir(repo)
        .args(["add", name])
        .status()
        .expect("git add failed");
    Command::new("git")
        .current_dir(repo)
        .args(["commit", "-q", "-m", message])
        .status()
        .expect("git commit failed");
}

fn create_branch(repo: &Path, branch: &str) {
    Command::new("git")
        .current_dir(repo)
        .args(["checkout", "-q", "-b", branch])
        .status()
        .expect(format!("create branch {branch} failed").as_str());
}

/// 建立一個線性堆疊：main -> a -> b -> c（c 為 HEAD）。
/// 建立一個線性堆疊：base -> a -> b -> c（c 為 HEAD）。
/// 回傳 (臨時目錄, 基礎分支名稱)。
fn stacked_repo() -> (TempDir, String) {
    let dir = TempDir::new().expect("temp dir");
    init_git_repo(dir.path());
    commit_file(dir.path(), "base.txt", "base\n", "base");
    // 將目前預設分支重命名為 main（新倉庫的預設分支可能是 master 或 main）
    Command::new("git")
        .current_dir(dir.path())
        .args(["branch", "-m", "main"])
        .status()
        .expect("rename default branch to main");
    commit_file(dir.path(), "main.txt", "main\n", "main commit");

    create_branch(dir.path(), "a");
    commit_file(dir.path(), "a.txt", "a\n", "a commit");
    create_branch(dir.path(), "b");
    commit_file(dir.path(), "b.txt", "b\n", "b commit");
    create_branch(dir.path(), "c");
    commit_file(dir.path(), "c.txt", "c\n", "c commit");

    // 回到 main 作為基礎分支
    Command::new("git")
        .current_dir(dir.path())
        .args(["checkout", "-q", "main"])
        .status()
        .expect("checkout main");

    (dir, "main".to_string())
}

#[test]
fn severity_ordering() {
    assert!(Severity::Info < Severity::Warning);
    assert!(Severity::Warning < Severity::Error);
    assert_eq!(Severity::Info as u8, 0);
    assert_eq!(Severity::Error as u8, 2);
}

#[test]
fn finding_construct_and_group() {
    let findings = vec![
        Finding {
            branch: "c".to_string(),
            file: "c.txt".to_string(),
            line: Some(3),
            message: "unused variable".to_string(),
            severity: Severity::Warning,
        },
        Finding {
            branch: "a".to_string(),
            file: "a.txt".to_string(),
            line: None,
            message: "missing doc".to_string(),
            severity: Severity::Info,
        },
        Finding {
            branch: "c".to_string(),
            file: "c.txt".to_string(),
            line: Some(5),
            message: "panic possible".to_string(),
            severity: Severity::Error,
        },
    ];

    let grouped = group_findings_by_branch(findings);
    assert_eq!(grouped.len(), 2);
    let c_findings = grouped.get("c").expect("branch c findings");
    assert_eq!(c_findings.len(), 2);
    let a_findings = grouped.get("a").expect("branch a findings");
    assert_eq!(a_findings.len(), 1);
    // BTreeMap 依字母序排列：a 在 c 前面
    let keys: Vec<&str> = grouped.keys().map(|s| s.as_str()).collect();
    assert_eq!(keys, vec!["a", "c"]);
}

#[test]
fn plan_comments_per_branch() {
    let mut grouped: BTreeMap<String, Vec<Finding>> = BTreeMap::new();
    grouped.insert(
        "c".to_string(),
        vec![Finding {
            branch: "c".to_string(),
            file: "c.txt".to_string(),
            line: None,
            message: "issue".to_string(),
            severity: Severity::Warning,
        }],
    );
    grouped.insert(
        "a".to_string(),
        vec![
            Finding {
                branch: "a".to_string(),
                file: "a.txt".to_string(),
                line: None,
                message: "issue1".to_string(),
                severity: Severity::Info,
            },
            Finding {
                branch: "a".to_string(),
                file: "a.txt".to_string(),
                line: None,
                message: "issue2".to_string(),
                severity: Severity::Error,
            },
        ],
    );

    let results = plan_comments(&grouped);
    assert_eq!(results.len(), 2);
    // 依分支分組：每個分支一條評論規劃
    let c: Vec<&CommentResult> = results.iter().filter(|r| r.branch == "c").collect();
    let a: Vec<&CommentResult> = results.iter().filter(|r| r.branch == "a").collect();
    assert_eq!(c.len(), 1);
    assert_eq!(a.len(), 1);
    assert_eq!(c[0].pr, None); // 平台層尚未填入 PR
    assert_eq!(c[0].findings.len(), 1);
    assert_eq!(a[0].findings.len(), 2);
    // 未填入 PR：發現不會被直接發布到 GitHub（交接單 §7 不直接執行 gh）
    for r in &results {
        assert_eq!(r.pr, None);
    }
}

#[test]
fn review_stack_returns_all_stacked_branches() {
    let (dir, base) = stacked_repo();
    // base 是基礎，a/b/c 堆疊在 base 上。HEAD 目前在 base，tip 應為 c。
    let tip = "c";
    let result = review_stack(dir.path(), &base, tip);
    assert!(result.is_ok(), "review_stack should succeed: {:?}", result.err());
    let review = result.unwrap();
    assert_eq!(review.base_branch, "main");
    // 目標分支 c 與中間分支 a、b 都應出現在堆疊中
    assert!(review.branches.contains(&"a".to_string()), "branches: {:?}", review.branches);
    assert!(review.branches.contains(&"b".to_string()), "branches: {:?}", review.branches);
    assert!(review.branches.contains(&"c".to_string()), "branches: {:?}", review.branches);
    // 依 topo 順序：a -> b -> c
    let c_pos = review.branches.iter().position(|b| b == "c").unwrap();
    let b_pos = review.branches.iter().position(|b| b == "b").unwrap();
    let a_pos = review.branches.iter().position(|b| b == "a").unwrap();
    assert!(a_pos < b_pos && b_pos < c_pos);
    assert_eq!(review.total_findings(), 0); // 尚未填入發現
}

#[test]
fn review_stack_nonexistent_tip_errors() {
    let (dir, base) = stacked_repo();
    let result = review_stack(dir.path(), &base, "no-such-branch");
    assert!(result.is_err());
    match result.err().unwrap() {
        StackError::Git(_) | StackError::BranchNotFound(_) => {}
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn total_findings_counts_all_branches() {
    let mut grouped: BTreeMap<String, Vec<Finding>> = BTreeMap::new();
    grouped.insert("a".to_string(), vec![Finding {
        branch: "a".to_string(),
        file: "x".to_string(),
        line: None,
        message: "m1".to_string(),
        severity: Severity::Info,
    }]);
    grouped.insert("b".to_string(), vec![
        Finding {
            branch: "b".to_string(),
            file: "y".to_string(),
            line: None,
            message: "m2".to_string(),
            severity: Severity::Warning,
        },
        Finding {
            branch: "b".to_string(),
            file: "z".to_string(),
            line: None,
            message: "m3".to_string(),
            severity: Severity::Error,
        },
    ]);
    let review = StackedReview {
        base_branch: "main".to_string(),
        branches: vec!["a".to_string(), "b".to_string()],
        findings_by_branch: grouped,
    };
    assert_eq!(review.total_findings(), 3);
}

/// `/code-review` 的審查目錄取執行單元目錄（進入 worktree 後為該 worktree，不是行程目錄）。
#[tokio::test]
async fn review_env_follows_the_unit_directory() {
    let dir = TempDir::new().unwrap();
    let want = fs::canonicalize(dir.path()).unwrap();
    crate::exec_cwd::scope(async {
        crate::exec_cwd::set(&want);
        let env = crate::code_review::git::ReviewEnv::from_cwd();
        assert_eq!(fs::canonicalize(&env.repo).unwrap(), want);
    })
    .await;
}
