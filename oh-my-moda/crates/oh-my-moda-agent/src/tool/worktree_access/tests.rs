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

/// FR-189-04/09：無 state 檔時，current_worktree_root 應 fallback 到 cwd 所在的
/// git worktree 根，使 worktree 隔離能在 CLI 直接於 worktree 內啟動時生效。
#[test]
fn test_current_worktree_root_cwd_fallback() {
    // 鎖住全局 cwd，避免與其他測試並行時 set_current_dir 互相干擾。
    let _lock = CWD_LOCK.lock().unwrap();
    let repo = tempfile::tempdir().unwrap();
    init_git_repo(&repo);

    let _guard = DirGuard::enter(repo.path());
    // 確保沒有殘留 state 損害判斷
    let _ = fs::remove_file(repo.path().join(".claude/worktrees").join(STATE_FILE));
    assert_eq!(
        current_worktree_root(),
        Some(repo.path().to_path_buf())
    );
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
