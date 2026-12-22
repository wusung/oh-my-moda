use super::*;
use tempfile::TempDir;

fn git(env: &ReviewEnv, args: &[&str]) -> String {
    let mut full = vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false"];
    full.extend_from_slice(args);
    env.git(&full).expect("git").trim().to_string()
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
        if name.ends_with("trunk") {
            git(&env, &["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/trunk"]);
        }
        let head = commit(&env, "ahead");
        assert_eq!(resolve(&env, "fresh").unwrap(), expected, "{name}");
        assert_eq!(resolve(&env, "  ").unwrap(), expected, "{name}");
        assert_eq!(resolve(&env, "head").unwrap(), head, "{name}");
    }
}

#[test]
fn other_values_are_passed_through() {
    let (_dir, env) = repo("main");
    commit(&env, "a");
    assert_eq!(resolve(&env, "v1.0").unwrap(), "v1.0");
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
