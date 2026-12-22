use super::*;
use std::process::Command as StdCommand;
use std::sync::Mutex;
use tempfile;

/// 序列化所有涉及全局 cwd 變更的測試，避免多執行緒測試互相干擾。
static CWD_LOCK: Mutex<()> = Mutex::new(());

/// 進入指定目錄，離開作用域時恢復原 cwd（避免跨測試 cwd 污染）。
struct DirGuard {
    prev: PathBuf,
}

impl DirGuard {
    fn enter(path: &Path) -> Self {
        let prev = env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        let _ = env::set_current_dir(path);
        Self { prev }
    }
}

impl Drop for DirGuard {
    fn drop(&mut self) {
        let _ = env::set_current_dir(&self.prev);
    }
}

fn init_git_repo(repo: &tempfile::TempDir) {
    let run = |args: &[&str]| {
        StdCommand::new("git")
            .arg("-C")
            .arg(repo.path())
            .args(args)
            .status()
            .unwrap()
    };
    assert!(run(&["init", "-b", "main"]).success());
    let _ = run(&["config", "user.email", "t@t"]);
    let _ = run(&["config", "user.name", "t"]);
}

#[test]
fn test_lexical_normalize() {
    let p = Path::new("/a/b/../c");
    assert_eq!(lexical_normalize(p), Path::new("/a/c"));
}

#[test]
fn test_path_within() {
    assert!(path_within(Path::new("/a/b/c"), Path::new("/a/b")));
    assert!(!path_within(Path::new("/a/b2/c"), Path::new("/a/b")));
}

#[test]
fn test_is_write_tool() {
    assert!(is_write_tool("write", &serde_json::json!({})));
    assert!(is_write_tool("edit", &serde_json::json!({})));
    assert!(!is_write_tool("read", &serde_json::json!({})));
    assert!(is_write_tool(
        "fs",
        &serde_json::json!({"operation": "write"})
    ));
    assert!(!is_write_tool(
        "fs",
        &serde_json::json!({"operation": "read"})
    ));
}

#[test]
fn test_tool_main_path() {
    let p = tool_main_path("read", &serde_json::json!({"path": "/foo/bar"}));
    assert_eq!(p.as_deref(), Some(Path::new("/foo/bar")));
    // Bash：提取第一個絕對/tilde 路徑；無則整個命令當路徑檢查
    let p = tool_main_path("bash", &serde_json::json!({"command": "cat /etc/passwd"}));
    assert_eq!(p.as_deref(), Some(Path::new("/etc/passwd")));
    let p = tool_main_path("bash", &serde_json::json!({"command": "ls"}));
    assert_eq!(p.as_deref(), Some(Path::new("ls")));
    let p = tool_main_path("bash", &serde_json::json!({"command": "~/notes.md"}));
    assert_eq!(p.as_deref(), Some(Path::new("~/notes.md")));
}

#[test]
fn test_is_write_tool_bash() {
    assert!(is_write_tool("bash", &serde_json::json!({"command": "rm /tmp/x"})));
    assert!(is_write_tool("bash", &serde_json::json!({"command": "echo hi > out.txt"})));
    assert!(is_write_tool("bash", &serde_json::json!({"command": "cargo build"})));
    assert!(!is_write_tool("bash", &serde_json::json!({"command": "ls -la"})));
    assert!(!is_write_tool("bash", &serde_json::json!({"command": "cat /etc/passwd"})));
    assert!(!is_write_tool("read", &serde_json::json!({"path": "/foo"})));
}

/// 夾具：tmp 下建 `repo`（含一個 commit）與兩個 linked worktree `wtA`、`wtB`，
/// 另建 repo 外的 `outside/o.txt`。回傳 (tmp, repo, wtA, wtB, outside 檔)，路徑皆已 canonicalize。
fn linked_worktree_fixture() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let base = fs::canonicalize(tmp.path()).unwrap();
    let repo = base.join("repo");
    fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        let st = StdCommand::new("git").arg("-C").arg(&repo).args(args).output().unwrap();
        assert!(st.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&st.stderr));
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-q", "--allow-empty", "-m", "init"]);
    let (wt_a, wt_b) = (base.join("wtA"), base.join("wtB"));
    git(&["worktree", "add", "-q", wt_a.to_str().unwrap(), "-b", "a"]);
    git(&["worktree", "add", "-q", wt_b.to_str().unwrap(), "-b", "b"]);
    fs::create_dir_all(base.join("outside")).unwrap();
    let outside = base.join("outside").join("o.txt");
    fs::write(&outside, "o").unwrap();
    (tmp, repo, wt_a, wt_b, outside)
}

/// D-032：一般 git repo（主 working tree）無 state 檔時，cwd fallback 回傳 None，不施加隔離。
#[test]
fn test_cwd_fallback_plain_repo_is_none() {
    let _lock = CWD_LOCK.lock().unwrap();
    let (_tmp, repo, _a, _b, outside) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&repo);
    assert_eq!(current_worktree_root(), None);
    // 一般 repo 內寫入 repo 外也不因 worktree 隔離被拒（回到一般權限流程）
    assert!(is_path_allowed(&outside, &Settings::default(), true));
}

/// D-032／FR-189-04/09：cwd 在 linked worktree 時，fallback 回傳該 worktree 根。
#[test]
fn test_cwd_fallback_linked_worktree_root() {
    let _lock = CWD_LOCK.lock().unwrap();
    let (_tmp, _repo, wt_a, _b, _o) = linked_worktree_fixture();
    let sub = wt_a.join("sub");
    fs::create_dir_all(&sub).unwrap();
    let _guard = DirGuard::enter(&sub);
    assert_eq!(current_worktree_root(), Some(wt_a));
}

/// D-028／D-032：cwd 在 wtA，寫入 wtB 被拒（Write 與 Bash 重導向），寫入 wtA 允許。
#[test]
fn test_linked_worktree_cross_write_denied() {
    let _lock = CWD_LOCK.lock().unwrap();
    let (_tmp, _repo, wt_a, wt_b, _o) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&wt_a);
    let s = Settings::default();
    let cross = wt_b.join("cross.txt");
    assert!(!is_path_allowed(&cross, &s, true));
    let w = serde_json::json!({"path": cross.to_str().unwrap(), "content": "x"});
    assert!(deny_message("write", &w, &s).unwrap().contains("worktree isolation blocks access"));
    let b = serde_json::json!({"command": format!("echo X > {}", wt_b.join("bash.txt").display())});
    assert!(deny_message("bash", &b, &s).is_some());
    let own = serde_json::json!({"path": wt_a.join("self.txt").to_str().unwrap(), "content": "x"});
    assert_eq!(deny_message("write", &own, &s), None);
}

/// D-034：cwd=wtA 寫主 working tree（含 handoff/ 新檔）與 /tmp 允許，回到一般權限流程。
#[test]
fn test_write_main_tree_and_tmp_allowed() {
    let _lock = CWD_LOCK.lock().unwrap();
    let (_tmp, repo, wt_a, _b, outside) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&wt_a);
    let s = Settings::default();
    assert!(is_path_allowed(&repo.join("handoff").join("new.md"), &s, true));
    assert!(is_path_allowed(&repo.join("README"), &s, true));
    assert!(is_path_allowed(&outside, &s, true));
    assert!(is_path_allowed(Path::new("/tmp/d034-not-created.txt"), &s, true));
    let b = serde_json::json!({"command": format!("echo X > {}", repo.join("h.md").display())});
    assert_eq!(deny_message("bash", &b, &s), None);
}

/// D-034：`wtA/../wtB/x` 與 wtA 內指向 wtB 的 symlink 仍被拒。
#[test]
fn test_cross_write_bypass_denied() {
    let _lock = CWD_LOCK.lock().unwrap();
    let (_tmp, _repo, wt_a, wt_b, _o) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&wt_a);
    let s = Settings::default();
    assert!(!is_path_allowed(&wt_a.join("../wtB/x"), &s, true));
    assert!(!is_path_allowed(Path::new("../wtB/sub/new.txt"), &s, true));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&wt_b, wt_a.join("link")).unwrap();
        assert!(!is_path_allowed(&wt_a.join("link").join("y.txt"), &s, true));
    }
}

/// D-032：讀取 worktree／repo 外檔案不因 worktree 隔離被拒（linked worktree 與一般 repo 皆然）。
#[test]
fn test_read_outside_not_denied() {
    let _lock = CWD_LOCK.lock().unwrap();
    let (_tmp, repo, wt_a, wt_b, outside) = linked_worktree_fixture();
    let s = Settings::default();
    let read = |p: &Path| serde_json::json!({"path": p.to_str().unwrap()});
    for cwd in [&wt_a, &repo] {
        let _guard = DirGuard::enter(cwd);
        assert_eq!(deny_message("read", &read(&outside), &s), None);
        assert_eq!(deny_message("read", &read(&wt_b.join("x")), &s), None);
        let cat = serde_json::json!({"command": format!("cat {}", outside.display())});
        assert_eq!(deny_message("bash", &cat, &s), None);
    }
}

/// 寫入 state 檔後，current_worktree_root 應優先回傳 state 記錄的 worktree 根。
#[test]
fn test_write_state_then_current_worktree_root() {
    let _lock = CWD_LOCK.lock().unwrap();
    let repo = tempfile::tempdir().unwrap();
    init_git_repo(&repo);

    let _guard = DirGuard::enter(repo.path());
    let wt = repo.path().join("worktree-a");
    let original = repo.path().join("original");
    fs::create_dir_all(&original).unwrap();

    write_state(&wt, &original).unwrap();
    assert_eq!(current_worktree_root(), Some(wt.clone()));
}
