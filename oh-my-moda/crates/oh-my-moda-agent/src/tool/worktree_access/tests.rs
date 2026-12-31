use super::*;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command as StdCommand;
use tempfile;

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

#[test]
fn test_is_write_tool() {
    assert!(is_write_tool("write", &serde_json::json!({})));
    assert!(is_write_tool("edit", &serde_json::json!({})));
    assert!(!is_write_tool("read", &serde_json::json!({})));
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
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, _a, _b, outside) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&repo);
    assert_eq!(current_worktree_root(), None);
    // 一般 repo 內寫入 repo 外也不因 worktree 隔離被拒（回到一般權限流程）
    assert!(is_path_allowed(&outside, &Settings::default(), true));
}

/// D-032／FR-189-04/09：cwd 在 linked worktree 時，fallback 回傳該 worktree 根。
#[test]
fn test_cwd_fallback_linked_worktree_root() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, _repo, wt_a, _b, _o) = linked_worktree_fixture();
    let sub = wt_a.join("sub");
    fs::create_dir_all(&sub).unwrap();
    let _guard = DirGuard::enter(&sub);
    assert_eq!(current_worktree_root(), Some(wt_a));
}

/// D-028／D-032：cwd 在 wtA，寫入 wtB 被拒（Write 與 Bash 重導向），寫入 wtA 允許。
#[test]
fn test_linked_worktree_cross_write_denied() {
    let _lock = crate::tool::test_cwd::lock();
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
    let _lock = crate::tool::test_cwd::lock();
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
    let _lock = crate::tool::test_cwd::lock();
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
    let _lock = crate::tool::test_cwd::lock();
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

/// D-235：會話進入的 worktree 只在目前目錄不屬於 linked worktree 時採用，而且必須是登記的 worktree。
/// 沒有綁定會話，因此只存在行程內，不寫檔。
#[test]
fn test_session_state_applies_only_outside_linked_worktrees() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, wt_b, outside) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&repo);
    assert_eq!(state::enter(&wt_a, &repo, state::Entry::Created), None);
    assert_eq!(current_worktree_root(), Some(wt_a.clone()));
    assert!(!is_path_allowed(&wt_b.join("x"), &Settings::default(), true));
    {
        let _guard = DirGuard::enter(&wt_b);
        assert_eq!(current_worktree_root(), Some(wt_b.clone()));
    }
    {
        let _guard = DirGuard::enter(outside.parent().unwrap());
        assert_eq!(current_worktree_root(), None, "不同的庫");
    }
    fs::remove_dir_all(&wt_a).unwrap();
    assert_eq!(current_worktree_root(), None, "worktree 已不存在");
    state::clear();
}

/// D-284／SA-213 疑點：子代理進入 worktree 只改寫自己的單元；主 session 的目錄、寫入範圍與狀態都不變。
#[tokio::test]
async fn test_subagent_enter_leaves_main_session_unchanged() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, _wt_b, _outside) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&repo);
    let process_before = env::current_dir().unwrap();
    state::scope_unit(async {
        assert_eq!(crate::exec_cwd::current().unwrap(), repo, "子代理單元起始於呼叫者的目錄");
        crate::exec_cwd::set(&wt_a);
        assert_eq!(state::enter(&wt_a, &repo, state::Entry::Existing), None);
        assert_eq!(crate::exec_cwd::current().unwrap().join("x"), wt_a.join("x"), "子代理的相對路徑指向其 worktree");
        assert_eq!(current_worktree_root(), Some(wt_a.clone()));
    })
    .await;
    assert_eq!(env::current_dir().unwrap(), process_before, "行程目錄不變");
    assert_eq!(crate::exec_cwd::current().unwrap().join("x"), repo.join("x"), "主 session 的相對路徑仍指向原目錄");
    assert_eq!(current_worktree_root(), None, "主 session 的寫入範圍不因子代理改變");
    assert!(state::current().is_none());
}

/// D-284 第 3 輪：子代理沿用主 session 建立的 worktree 時只能 keep，不能 remove；否則主 session 的目錄會被刪除。
#[tokio::test]
async fn test_subagent_cannot_remove_worktree_created_by_main_session() {
    use crate::tool::exit_worktree_tool::ExitWorktreeTool;
    use crate::tool::Tool;
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, _wt_b, _outside) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&repo);
    assert_eq!(state::enter(&wt_a, &repo, state::Entry::Created), None);
    crate::exec_cwd::set(&wt_a);
    let refused = state::scope_unit(async {
        assert_eq!(state::current().map(|s| s.entry), Some(state::Entry::Existing), "子代理沿用的狀態降為 Existing");
        ExitWorktreeTool::new().invoke(serde_json::json!({"action": "remove"})).await
    })
    .await;
    assert!(refused.is_err(), "子代理不得移除主 session 的 worktree");
    assert!(wt_a.is_dir(), "worktree 目錄仍存在");
    assert_eq!(crate::exec_cwd::current().unwrap(), wt_a, "主 session 目錄不變");
    assert_eq!(state::current().map(|s| s.entry), Some(state::Entry::Created), "主 session 狀態不變");
    state::clear();
    crate::exec_cwd::set(&repo);
}

/// D-284 第 5 輪：`ommd --worktree` 啟動後行程目錄在 worktree 內；remove 後行程目錄不得指向已刪除的目錄。
#[tokio::test]
async fn test_remove_moves_process_dir_out_of_deleted_worktree() {
    use crate::tool::exit_worktree_tool::ExitWorktreeTool;
    use crate::tool::Tool;
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, _wt_b, _outside) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&repo);
    assert_eq!(state::enter(&wt_a, &repo, state::Entry::Created), None);
    env::set_current_dir(&wt_a).unwrap();
    crate::exec_cwd::set(&wt_a);
    let out = ExitWorktreeTool::new().invoke(serde_json::json!({"action": "remove"})).await;
    assert!(out.is_ok(), "remove 應成功: {out:?}");
    assert!(!wt_a.exists(), "worktree 目錄已刪除");
    assert_eq!(env::current_dir().unwrap(), repo, "行程目錄離開已刪除的 worktree");
    assert_eq!(crate::exec_cwd::current().unwrap(), repo, "執行單元目錄回到原目錄");
    state::clear();
}

/// D-289：Bash 寫入經符號連結指向另一個 linked worktree 時一律拒絕（含 QA #22 的 `; echo RC=$?` 寫法）；
/// 寫入本 worktree 的檔案允許。變數與命令替換無法靜態判定，fail-closed 一律拒絕。
#[cfg(unix)]
#[test]
fn test_bash_write_through_link_to_other_worktree_denied() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, wt_b, _o) = linked_worktree_fixture();
    let _guard = DirGuard::enter(&repo);
    let s = Settings::default();
    assert_eq!(state::enter(&wt_a, &repo, state::Entry::Created), None);
    let _cwd = DirGuard::enter(&wt_a);
    std::os::unix::fs::symlink(wt_b.join("new.txt"), wt_a.join("l_abs")).unwrap();
    std::os::unix::fs::symlink("../wtB/new.txt", wt_a.join("l_rel")).unwrap();
    std::os::unix::fs::symlink("l_abs", wt_a.join("l_two")).unwrap();
    let fixed = [
        "echo x > {L}",
        "echo x > {L}; echo RC=$?",
        "echo x >{L}",
        "echo x 2>{L}",
        "echo x &>{L}",
        "echo x >> {L}",
        "echo x >\"{L}\"",
        "echo x | tee {L}",
        "cp x {L}",
        "mv x {L}",
        "rm {L}",
        "touch {L}",
        "mkdir {L}",
        "sh -c 'echo x > {L}'",
        "eval 'echo x > {L}'",
    ];
    let dynamic = ["T={L}; echo x > $T", "echo x > $(echo {L})"];
    let links = [wt_a.join("l_abs").display().to_string(), "l_rel".to_string(), "l_two".to_string()];
    for template in fixed.iter().chain(dynamic.iter()) {
        for link in &links {
            let cmd = template.replace("{L}", link);
            let args = serde_json::json!({"command": cmd});
            assert!(deny_message("bash", &args, &s).is_some(), "應拒絕：{cmd}");
        }
    }
    for template in fixed {
        for own in ["own.txt", "./own.txt"] {
            let cmd = template.replace("{L}", own);
            let args = serde_json::json!({"command": cmd});
            assert_eq!(deny_message("bash", &args, &s), None, "應允許寫入本 worktree：{cmd}");
        }
    }
    assert!(!wt_b.join("new.txt").exists(), "被拒絕的命令不得建立 w2/new.txt");
    state::clear();
}

/// 以 cwd 為 `cwd` 的會話判定每個 Bash 命令；`entered` 時會話已進入該 worktree。
fn assert_bash(cwd: &Path, original: &Path, entered: bool, denied: bool, commands: &[String]) {
    let _dir = DirGuard::enter(cwd);
    if entered {
        assert_eq!(state::enter(cwd, original, state::Entry::Created), None);
    }
    for command in commands {
        let message = deny_message("bash", &serde_json::json!({ "command": command }), &Settings::default());
        assert_eq!(message.is_some(), denied, "entered={entered} {command}: {message:?}");
    }
    state::clear();
}

/// AC-189-28（FR-189-24）：寫入另一個 linked worktree 拒絕，寫入主工作樹與只讀取其他 worktree 不擋；兩種會話相同。
#[test]
fn bash_write_targets_in_both_kinds_of_session() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, wt_b, _o) = linked_worktree_fixture();
    let (r, b) = (repo.display(), wt_b.display());
    let denied = [
        format!("echo x > {b}/f"),
        "echo x > ../wtB/f".into(),
        format!("cp a {b}/f"),
        format!("cd {b} && echo x > f"),
        format!("echo x > ../outside/f; echo x > {b}/f"),
        format!("echo x | tee ../outside/f {b}/f"),
        format!("touch ok {b}/f"),
        format!("(echo x > ../outside/f && echo x > {b}/f)"),
    ];
    let allowed = [
        format!("cat {b}/a > mine"),
        format!("cp {b}/a mine"),
        format!("echo x > {r}/f"),
        format!("cp a {r}/f"),
        format!("git archive -o {r}/x.tar HEAD"),
    ];
    for entered in [true, false] {
        assert_bash(&wt_a, &repo, entered, true, &denied);
        assert_bash(&wt_a, &repo, entered, false, &allowed);
    }
}

/// AC-189-29（FR-189-25）：進入的會話不能把 git 指向主工作樹；手動進入的可以。兩者都不能指向另一個 linked worktree。
#[test]
fn bash_git_in_both_kinds_of_session() {
    let _lock = crate::tool::test_cwd::lock();
    let (tmp, repo, wt_a, wt_b, _o) = linked_worktree_fixture();
    let other = tmp.path().join("other");
    assert!(StdCommand::new("git").args(["init", "-q"]).arg(&other).status().unwrap().success());
    let (r, a, b, o) = (repo.display(), wt_a.display(), wt_b.display(), other.display());
    let main_tree = [
        format!("git -C {r} status"),
        format!("git -C {r} commit --allow-empty -m z"),
        format!("git -c user.name=x -C {r} log"),
        format!("git --git-dir={r}/.git log"),
        format!("git --work-tree={r} status"),
        format!("GIT_DIR={r}/.git git log"),
        format!("export GIT_DIR={r}/.git GIT_WORK_TREE={a}; git log"),
        format!("cd {r} && git status"),
        format!("cd {r}&&git status"),
        "cd .. && cd repo && git status".into(),
        format!("pushd {r} && git status"),
        format!("(cd {r} && git status)"),
        format!("env -C {r} git status"),
        format!("D={r}; git -C \"$D\" status"),
    ];
    let linked = [format!("git -C {b} status"), format!("cd {b} && git log"), "git -C \"$X\" commit -m z".into()];
    let allowed = [
        "git status".into(),
        "git worktree list".into(),
        "git log main".into(),
        format!("git -C {o} status"),
        format!("D={o}; git -C \"$D\" status"),
        format!("cd {r} && git -C {a} status"),
        format!("env -C {r} true; git status"),
        "git -C \"$X\" status".into(),
        "cd \"$X\" && git status".into(),
        format!("bash -c 'git -C {r} status'"),
    ];
    assert_bash(&wt_a, &repo, true, true, &main_tree);
    assert_bash(&wt_a, &repo, false, false, &main_tree);
    for entered in [true, false] {
        assert_bash(&wt_a, &repo, entered, true, &linked);
        assert_bash(&wt_a, &repo, entered, false, &allowed);
    }
}

/// FR-189-25：訊息寫出目前的 worktree，並要求在其中執行 git。
#[test]
fn git_denial_names_the_current_worktree() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, _b, _o) = linked_worktree_fixture();
    let _dir = DirGuard::enter(&wt_a);
    assert_eq!(state::enter(&wt_a, &repo, state::Entry::Created), None);
    let command = format!("git -C {} status", repo.display());
    let message = deny_message("bash", &serde_json::json!({ "command": command }), &Settings::default()).unwrap();
    state::clear();
    assert!(message.contains("worktree isolation blocks access") && message.contains("the main working tree"), "{message}");
    assert!(message.contains(&format!("'{}'. Run git commands there instead.", wt_a.display())), "{message}");
}
