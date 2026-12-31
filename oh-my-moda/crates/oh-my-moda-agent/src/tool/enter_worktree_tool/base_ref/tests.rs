use super::*;
use crate::code_review::target::default_base;
use tempfile::TempDir;

fn git(env: &ReviewEnv, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .current_dir(&env.repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .expect("git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn repo(branch: &str) -> (TempDir, ReviewEnv) {
    let dir = TempDir::new().expect("temp dir");
    let env = ReviewEnv::new(dir.path());
    git(&env, &["init", "-q"]);
    git(&env, &["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")]);
    (dir, env)
}

fn commit(env: &ReviewEnv, message: &str) -> String {
    git(env, &["commit", "-q", "--allow-empty", "-m", message]);
    git(env, &["rev-parse", "HEAD"])
}

/// 依序加入優先度更高的候選，每加一個都應改以它為準。
#[test]
fn fresh_follows_default_branch_order() {
    let (_dir, env) = repo("work");
    let mut expected = commit(&env, "work");
    assert_eq!(resolve(&env, "fresh").unwrap(), expected, "fallback to HEAD");
    for name in ["heads/master", "heads/main", "remotes/origin/master", "remotes/origin/main", "remotes/origin/trunk"] {
        expected = commit(&env, name);
        git(&env, &["update-ref", &format!("refs/{name}"), &expected]);
        let local = name.starts_with("heads/");
        if name.ends_with("trunk") {
            git(&env, &["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/trunk"]);
        }
        let head = commit(&env, "ahead");
        // D-432：沒有遠端時不採用本機的預設分支。
        let fresh = if local { &head } else { &expected };
        assert_eq!(&resolve(&env, "fresh").unwrap(), fresh, "{name}");
        assert_eq!(&resolve(&env, "  ").unwrap(), fresh, "{name}");
        assert_eq!(resolve(&env, "head").unwrap(), head, "{name}");
    }
}

/// 功能分支領先本機 `main`、沒有遠端時從 HEAD 開始；多了 `origin/main` 就改用它。
#[test]
fn d432_without_a_remote_the_base_is_head() {
    let (_dir, env) = repo("main");
    let main = commit(&env, "main");
    git(&env, &["checkout", "-q", "-b", "feature"]);
    let head = commit(&env, "feature");
    assert_eq!(resolve(&env, "fresh").unwrap(), head);
    // `/code-review` 的比較基準不變。
    assert_eq!(default_base(&env).unwrap(), "main");
    git(&env, &["update-ref", "refs/remotes/origin/main", &main]);
    assert_eq!(resolve(&env, "fresh").unwrap(), main);
}

#[test]
fn d432_a_detached_head_without_a_remote_is_the_base() {
    let (_dir, env) = repo("main");
    commit(&env, "main");
    git(&env, &["checkout", "-q", "--detach"]);
    let head = commit(&env, "detached");
    assert_eq!(resolve(&env, "").unwrap(), head);
}

#[test]
fn other_values_are_passed_through() {
    let (_dir, env) = repo("main");
    commit(&env, "a");
    assert_eq!(resolve(&env, "v1.0").unwrap(), "v1.0");
}

/// 設定檔的值不得成為 git 的選項。
#[test]
fn options_are_refused() {
    let (_dir, env) = repo("main");
    commit(&env, "a");
    for value in ["--lock", " --force", "-f", "-"] {
        let err = resolve(&env, value).unwrap_err().to_string();
        assert!(err.contains("must be a git revision"), "{value}: {err}");
    }
}

#[test]
fn unborn_head_and_non_repo_are_explained() {
    let (_dir, env) = repo("main");
    for value in ["fresh", "head", "v1.0"] {
        let err = resolve(&env, value).unwrap_err().to_string();
        assert!(err.contains("no commits yet"), "{value}: {err}");
    }
    let plain = TempDir::new().unwrap();
    let err = resolve(&ReviewEnv::new(plain.path()), "fresh").unwrap_err().to_string();
    assert!(err.contains("not a git repository"), "{err}");
}
