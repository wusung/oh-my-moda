use super::*;
use crate::exec_cwd;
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

/// AC-189-28（FR-189-24，Bash 寫入目標）：進入與手動兩種會話。
#[test]
fn test_ac_189_28_bash_write_targets() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, wt_b, _o) = linked_worktree_fixture();
    let repo_s = repo.to_str().unwrap();
    let wt_b_s = wt_b.to_str().unwrap();
    let s = Settings::default();

    fn run_in(
        cwd: &Path,
        repo: &Path,
        entered: bool,
        cmd: &str,
        s: &Settings,
    ) -> Option<String> {
        let prev_cwd = exec_cwd::current().unwrap_or_else(|_| PathBuf::from("/"));
        let prev_env = env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        let _ = env::set_current_dir(cwd);
        exec_cwd::set(cwd);
        if entered {
            let _ = state::enter(cwd, repo, state::Entry::Created);
        }
        let msg = deny_message("bash", &serde_json::json!({"command": cmd}), &s);
        state::clear();
        let _ = env::set_current_dir(&prev_env);
        exec_cwd::set(&prev_cwd);
        msg
    }

    // ---- 進入的會話（cwd=wt_a，state 綁定）----
    // 重導向寫入 w2 → 拒
    assert!(
        run_in(&wt_a, &repo, true, &format!("echo x > {}/f", wt_b_s), &s).is_some()
    );
    // 雙引號絕對路徑寫入 w2 → 拒（對應 AC-189-28 的 ~/… 與 "$HOME/…" 寫法）
    assert!(run_in(&wt_a, &repo, true, &format!("echo x > \"{}\"/f", wt_b_s), &s).is_some());
    // 相對路徑寫入 w2 → 拒
    assert!(run_in(&wt_a, &repo, true, "echo x > ../wtB/f", &s).is_some());
    // cp → 拒
    assert!(run_in(&wt_a, &repo, true, &format!("cp a {}/f", wt_b_s), &s).is_some());
    // cd <w2> && → 拒
    assert!(run_in(&wt_a, &repo, true, &format!("cd {} && echo x > f", wt_b_s), &s).is_some());
    // 多目標，w2 不是第一個 → 拒，兩邊都沒有新檔
    assert!(run_in(
        &wt_a,
        &repo,
        true,
        &format!("echo x > /tmp/x; echo x > {}/f", wt_b_s),
        &s
    )
    .is_some());
    assert!(!Path::new(&format!("{}/f", wt_b_s)).exists());
    assert!(!Path::new("/tmp/x").exists());
    // 對照：cat <w2>/a > mine → 成功（唯讀來源＋寫入自身）
    assert!(run_in(&wt_a, &repo, true, &format!("cat {}/a > mine", wt_b_s), &s).is_none());
    // 對照：cp <w2>/a mine → 成功
    assert!(run_in(&wt_a, &repo, true, &format!("cp {}/a mine", wt_b_s), &s).is_none());
    // 對照：echo x > <主工作樹>/f → 成功（Bash 寫入主工作樹不擋，FR-189-24）
    assert!(run_in(&wt_a, &repo, true, &format!("echo x > {}/f", repo_s), &s).is_none());
    // 對照：cp a <主工作樹>/f → 成功
    assert!(run_in(&wt_a, &repo, true, &format!("cp a {}/f", repo_s), &s).is_none());
    state::clear();

    // ---- 手動會話（cwd=wt_b，無 state，D-034 不得退步）----
    // 寫入主工作樹 → 成功
    assert!(run_in(&wt_b, &repo, false, &format!("echo x > {}/f", repo_s), &s).is_none());
    // git -C 主工作樹 → 成功（AC-189-27 對照）
    assert!(run_in(&wt_b, &repo, false, &format!("git -C {} status", repo_s), &s).is_none());
    // 寫入另一個 linked worktree（wt_a）→ 拒
    assert!(run_in(
        &wt_b,
        &repo,
        false,
        &format!("echo x > {}/cross.txt", wt_a.to_str().unwrap()),
        &s
    )
    .is_some());
    state::clear();
}

/// AC-189-29（FR-189-25，git）：進入的會話，所有列出的 git 寫法都被拒；四個對照成功。
#[test]
fn test_ac_189_29_git() {
    let _lock = crate::tool::test_cwd::lock();
    let (_tmp, repo, wt_a, wt_b, _o) = linked_worktree_fixture();
    let repo_s = repo.to_str().unwrap();
    let wt_b_s = wt_b.to_str().unwrap();
    let other = _tmp.path().join("other");
    StdCommand::new("git")
        .arg("init")
        .arg("-q")
        .arg("-b")
        .arg("main")
        .arg(&other)
        .output()
        .unwrap();
    let other_s = other.to_str().unwrap().to_string();
    let s = Settings::default();

    let _g = DirGuard::enter(&wt_a);
    exec_cwd::set(&wt_a);
    assert_eq!(state::enter(&wt_a, &repo, state::Entry::Created), None);

    let denied = |cmd: &str| {
        deny_message("bash", &serde_json::json!({"command": cmd}), &s).is_some()
    };
    let allowed = |cmd: &str| {
        deny_message("bash", &serde_json::json!({"command": cmd}), &s).is_none()
    };

    assert!(denied(&format!("git -C {} status", repo_s)));
    assert!(denied(&format!("git -C {} log", wt_b_s)));
    assert!(denied(&format!("git -C {} commit --allow-empty -m z", repo_s)));
    assert!(denied(&format!("git --git-dir={}/.git log", repo_s)));
    assert!(denied(&format!("git --work-tree={} status", repo_s)));
    assert!(denied(&format!("GIT_DIR={}/.git git log", repo_s)));
    assert!(denied(&format!("export GIT_DIR={}/.git; git log", repo_s)));
    assert!(denied(&format!("cd {} && git status", repo_s)));
    assert!(denied(&format!("pushd {} && git status", repo_s)));
    assert!(denied(&format!("(cd {} && git status)", repo_s)));
    assert!(denied(&format!("env -C {} git status", repo_s)));
    assert!(denied(&format!("D={}; git -C \"$D\" status", repo_s)));
    assert!(denied(&format!("git -C {} status", wt_b_s)));
    // 對照
    assert!(allowed("git status"));
    assert!(allowed("git worktree list"));
    assert!(allowed("git log main"));
    assert!(allowed(&format!("git -C {other_s} status")));
    // commit 被拒後主工作樹 HEAD 不變
    state::clear();
    drop(_g);
    exec_cwd::set(&repo);
}
