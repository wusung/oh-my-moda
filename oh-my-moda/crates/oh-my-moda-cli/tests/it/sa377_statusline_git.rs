//! SA-377（REQ-076 FR-076-09、AC-076-10～13）：狀態列 JSON 的 git 欄位——整合測試。
//!
//! 隔離 HOME 與暫存 git repo；狀態列命令每次將收到的 JSON 附加一行到 jsonl 檔，
//! 測試等到「某一行符合條件」，不能只看第一行。

#![cfg(unix)]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(40);

/// 建立 git 子行程；不讀使用者與系統設定，失敗就中止測試。
fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 行程是否存在（/proc/<pid>）。
fn process_exists(pid: i32) -> bool {
    std::fs::metadata(format!("/proc/{pid}")).is_ok()
}

/// /proc 下是否還有任何 `sleep` 行程（殘留視為查詢沒終止）。
fn sleep_process_exists() -> bool {
    let Ok(entries) = fs::read_dir("/proc") else { return false };
    for entry in entries.flatten() {
        let Ok(cmdline) = fs::read_to_string(entry.path().join("cmdline")) else { continue };
        if cmdline.contains("sleep") {
            return true;
        }
    }
    false
}

struct Env {
    root: tempfile::TempDir,
    status: PathBuf,
}

impl Env {
    fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-sa377git-").tempdir().unwrap();
        for dir in ["home/.claude", "work", "tmp", "sessions", "memory"] {
            fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let status = root.path().join("status.jsonl");
        let command = format!("cat >> '{0}' && echo >> '{0}'", status.display());
        let settings = json!({"statusLine": {"type": "command", "command": command}});
        fs::write(root.path().join("home/.claude/settings.json"), settings.to_string()).unwrap();
        Self { root, status }
    }

    /// 啟動互動模式，回傳 statusLine 命令第一次收到的 JSON（第一行）。
    fn run_once(&self, cwd: &Path, args: &[&str], envs: &[(&str, &str)]) -> Value {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(args)
            .current_dir(cwd)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.root.path().join("home"))
            .env("OMMD_TMPDIR", self.root.path().join("tmp"))
            .env("TMPDIR", self.root.path().join("tmp"))
            .env("OMMD_SESSIONS_DIR", self.root.path().join("sessions"))
            .env("OMMD_MEMORY_DIR", self.root.path().join("memory"))
            .env("OMMD_BASE_URL", "http://127.0.0.1:9")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "claude-sonnet-4")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1")
            .envs(envs.iter().copied());
        let (mut master, slave) = pty::open(Some((100, 30)));
        let _child = pty::spawn(cmd, &slave);
        drop(slave);
        let mut reader = master.try_clone().unwrap();
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                let _ = tx.send(buf[..n].to_vec());
            }
        });
        let start = Instant::now();
        loop {
            if let Ok(text) = fs::read_to_string(&self.status) {
                if let Some(line) = text.lines().next() {
                    if let Ok(v) = serde_json::from_str(line) {
                        let _ = Write::write_all(&mut master, b"/exit\n");
                        return v;
                    }
                }
            }
            if start.elapsed() > DEADLINE {
                panic!("狀態列沒有更新");
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

/// AC-076-10：非 git 目錄沒有 git 相關鍵；cwd 必須存在。
#[test]
fn non_git_dir_omits_git_fields() {
    let env = Env::new();
    let v = env.run_once(env.root.path().join("work").as_path(), &[], &[]);
    assert!(v.get("cwd").is_some(), "{v}");
    assert!(v["workspace"].get("repo").is_none(), "{v}");
    assert!(v["workspace"].get("git_worktree").is_none(), "{v}");
    assert!(v.get("worktree").is_none(), "{v}");
}

/// AC-076-11：帶帳密的 origin → 欄位正確，整份 JSON 不含 `tok`。
#[test]
fn origin_with_credentials_fields_correct_no_tok() {
    let env = Env::new();
    let repo = env.root.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["commit", "--allow-empty", "--quiet", "-m", "init"]);
    git(&repo, &["remote", "add", "origin", "https://user:tok@github.com/ex/repo.git"]);
    let v = env.run_once(&repo, &[], &[]);
    assert_eq!(v["workspace"]["repo"]["host"], "github.com");
    assert_eq!(v["workspace"]["repo"]["owner"], "ex");
    assert_eq!(v["workspace"]["repo"]["name"], "repo");
    let s = serde_json::to_string(&v).unwrap();
    assert!(!s.contains("tok"), "{s}");
}

/// AC-076-12：linked worktree 有 `git_worktree`、沒有 `worktree`。
#[test]
fn linked_worktree_has_git_worktree_not_worktree() {
    let env = Env::new();
    let repo = env.root.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["commit", "--allow-empty", "--quiet", "-m", "init"]);
    let wt = env.root.path().join("wt");
    git(&repo, &["worktree", "add", "--quiet", wt.to_str().unwrap(), "-b", "wt-branch"]);
    let wt_sub = wt.join("sub");
    fs::create_dir_all(&wt_sub).unwrap();
    let v = env.run_once(&wt_sub, &[], &[]);
    assert_eq!(v["workspace"]["git_worktree"], "wt");
    assert!(v["workspace"].get("repo").is_none(), "{v}");
    assert!(v.get("worktree").is_none(), "{v}");
}

/// AC-076-12：`--worktree` 會話有 `worktree.*`。
#[test]
fn worktree_session_has_worktree_fields() {
    let env = Env::new();
    let repo = env.root.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["commit", "--allow-empty", "--quiet", "-m", "init"]);
    let wt = env.root.path().join("wt");
    git(&repo, &["worktree", "add", "--quiet", wt.to_str().unwrap(), "-b", "wt-branch"]);
    let v = env.run_once(&repo, &["--worktree", wt.to_str().unwrap()], &[]);
    assert!(v.get("worktree").is_some(), "{v}");
    assert_eq!(v["worktree"]["name"], "wt");
    assert_eq!(v["worktree"]["path"], wt.to_string_lossy());
}

/// AC-076-13：`PATH` 中的 `git` 換成睡 10 秒的程式 → 提示框照常出現、不延遲、
/// JSON 沒有 git 欄位，且沒有殘留的 git 行程。對照：正常的 `git` 有欄位。
#[test]
fn slow_git_does_not_block_and_no_git_fields() {
    let env = Env::new();
    let repo = env.root.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["commit", "--allow-empty", "--quiet", "-m", "init"]);
    git(&repo, &["remote", "add", "origin", "https://github.com/ex/repo.git"]);
    // 假的 `git`：把自己的 PID 寫入檔案後 sleep 10。
    let bindir = env.root.path().join("bin");
    fs::create_dir_all(&bindir).unwrap();
    let fake_git = bindir.join("git");
    let pidfile = env.root.path().join("git.pid");
    fs::write(
        &fake_git,
        format!(
            "#!/bin/sh\necho $$ > {}\nsleep 10\n",
            pidfile.display()
        ),
    )
    .unwrap();
    PermissionsExt::set_mode(&fake_git, 0o755).unwrap();
    let mut path = bindir.to_string_lossy().to_string();
    path.push(':');
    path.push_str(&std::env::var_os("PATH").unwrap().to_string_lossy());
    let start = Instant::now();
    let v = env.run_once(&repo, &[], &[("PATH", path)]);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "提示框應在 5 秒內出現：{}",
        start.elapsed().as_secs_f64()
    );
    assert!(v.get("cwd").is_some(), "{v}");
    assert!(v["workspace"].get("repo").is_none(), "{v}");
    assert!(v["workspace"].get("git_worktree").is_none(), "{v}");
    // 等 4 秒後，假 git 行程與其 sleep 子行程都不應存在。
    thread::sleep(Duration::from_secs(4));
    let pid: i32 = fs::read_to_string(&pidfile).unwrap().trim().parse().unwrap();
    assert!(!process_exists(pid), "假 git 行程 {pid} 應已終止");
    assert!(!sleep_process_exists(), "不應殘留 sleep 行程");
}

/// 對照：正常的 `git` 有欄位。
#[test]
fn normal_git_has_fields() {
    let env = Env::new();
    let repo = env.root.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["commit", "--allow-empty", "--quiet", "-m", "init"]);
    git(&repo, &["remote", "add", "origin", "https://github.com/ex/repo.git"]);
    let v = env.run_once(&repo, &[], &[]);
    assert_eq!(v["workspace"]["repo"]["host"], "github.com");
    assert_eq!(v["workspace"]["repo"]["owner"], "ex");
    assert_eq!(v["workspace"]["repo"]["name"], "repo");
}
