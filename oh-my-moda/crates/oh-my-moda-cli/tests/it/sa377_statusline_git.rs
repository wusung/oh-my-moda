//! SA-377（REQ-076 FR-076-09、AC-076-10～13）：狀態列 JSON 的 git 欄位。
//!
//! 隔離 HOME、暫存 repo、假金鑰，不呼叫模型。git 欄位由背景查詢補上，不一定在第一次更新，
//! 因此狀態列命令把每次收到的 JSON 附加到同一個檔案，測試等到符合條件的一筆。
//! 「更新不等待 git」由 `statusline/git_watch/tests.rs` 以固定順序驗證，這裡不比較時間。
#![cfg(unix)]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(40);

/// 測試準備用的 git；不讀使用者與系統設定。
fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .envs([("GIT_CONFIG_GLOBAL", "/dev/null"), ("GIT_CONFIG_SYSTEM", "/dev/null")])
        .envs([("GIT_AUTHOR_NAME", "test"), ("GIT_AUTHOR_EMAIL", "test@example.invalid")])
        .envs([("GIT_COMMITTER_NAME", "test"), ("GIT_COMMITTER_EMAIL", "test@example.invalid")])
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
}

struct Env {
    /// 解析過符號連結的暫存目錄。
    root: PathBuf,
    _dir: tempfile::TempDir,
}

/// 執行中的 `ommd`；丟棄時終止。
struct Session<'a> {
    env: &'a Env,
    screen: Arc<Mutex<Vec<u8>>>,
    _child: pty::PtyChild,
    _master: fs::File,
}

impl Env {
    fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-sa377-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for sub in ["home/.claude", "work", "tmp", "bin"] {
            fs::create_dir_all(root.join(sub)).unwrap();
        }
        // `refreshInterval`：沒有新事件時也每秒以最新的 JSON 重跑，「一直沒有欄位」才有多筆可查。
        let command = format!("cat >> '{}'", root.join("status").display());
        let settings = json!({"statusLine": {"type": "command", "command": command, "refreshInterval": 1}});
        fs::write(root.join("home/.claude/settings.json"), settings.to_string()).unwrap();
        Self { root, _dir: dir }
    }

    /// 在 `main` 分支有一個 commit 的 repo。
    fn repo(&self) -> PathBuf {
        let repo = self.root.join("repo");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "--quiet", "-b", "main"]);
        git(&repo, &["commit", "--allow-empty", "--quiet", "-m", "init"]);
        repo
    }

    fn start(&self, cwd: &Path, args: &[&str]) -> Session<'_> {
        let path = std::env::var("PATH").unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(args)
            .current_dir(cwd)
            .env_clear()
            .env("PATH", format!("{}:{path}", self.root.join("bin").display()))
            .env("HOME", self.root.join("home"))
            .env("OMMD_TMPDIR", self.root.join("tmp"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("OMMD_SESSIONS_DIR", self.root.join("sessions"))
            .env("OMMD_MEMORY_DIR", self.root.join("memory"))
            .env("OMMD_BASE_URL", "http://127.0.0.1:9")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "claude-sonnet-4")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1");
        let (master, slave) = pty::open(Some((100, 30)));
        let child = pty::spawn(cmd, &slave);
        drop(slave);
        let screen = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), screen.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Session { env: self, screen, _child: child, _master: master }
    }
}

impl Session<'_> {
    /// 到目前為止收到的 JSON。更新時會終止執行中的命令，最後一筆可能不完整。
    fn statuses(&self) -> Vec<Value> {
        let text = fs::read_to_string(self.env.root.join("status")).unwrap_or_default();
        serde_json::Deserializer::from_str(&text).into_iter().map_while(Result::ok).collect()
    }

    fn wait<T>(&self, what: &str, mut ready: impl FnMut() -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(value) = ready() {
                return value;
            }
            if start.elapsed() > DEADLINE {
                let screen = String::from_utf8_lossy(&self.screen.lock().unwrap()).into_owned();
                panic!("沒有等到{what}；收到：{:?}\n畫面：\n{screen}", self.statuses());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn status_with(&self, what: &str, matches: impl Fn(&Value) -> bool) -> Value {
        self.wait(what, || self.statuses().into_iter().find(|v| matches(v)))
    }

    /// 再收到 3 筆之後，全部都沒有 git 欄位。
    fn assert_no_git_fields(&self) {
        let seen = self.statuses().len();
        let all = self.wait("更多更新", || Some(self.statuses()).filter(|all| all.len() >= seen + 3));
        for status in all {
            assert!(status["cwd"].is_string(), "{status}");
            assert!(status["workspace"].get("repo").is_none(), "{status}");
            assert!(status["workspace"].get("git_worktree").is_none(), "{status}");
            assert!(status.get("worktree").is_none(), "{status}");
        }
    }
}

fn has_repo(status: &Value) -> bool {
    status["workspace"].get("repo").is_some()
}

/// AC-076-10。
#[test]
fn outside_a_repo_there_are_no_git_fields() {
    let env = Env::new();
    env.start(&env.root.join("work"), &[]).assert_no_git_fields();
}

/// AC-076-11。
#[test]
fn origin_is_sent_without_its_credentials() {
    let env = Env::new();
    let repo = env.repo();
    git(&repo, &["remote", "add", "origin", "https://fakeuser:fakepassword@github.com/ex/repo.git"]);
    let session = env.start(&repo, &[]);
    let status = session.status_with("repo 欄位", has_repo);
    assert_eq!(status["workspace"]["repo"], json!({"host": "github.com", "owner": "ex", "name": "repo"}));
    assert!(status["workspace"].get("git_worktree").is_none(), "主工作樹：{status}");
    let raw = fs::read_to_string(env.root.join("status")).unwrap();
    assert!(!raw.contains("fakeuser") && !raw.contains("fakepassword"), "{raw}");
}

/// AC-076-12：使用者自己建立的 linked worktree，在其子目錄啟動。
#[test]
fn linked_worktree_is_named_but_is_not_a_worktree_session() {
    let env = Env::new();
    let repo = env.repo();
    let linked = env.root.join("linked");
    git(&repo, &["worktree", "add", "--quiet", "-b", "topic", linked.to_str().unwrap()]);
    fs::create_dir(linked.join("sub")).unwrap();
    let session = env.start(&linked.join("sub"), &[]);
    let status = session.status_with("git_worktree 欄位", |v| v["workspace"].get("git_worktree").is_some());
    assert_eq!(status["workspace"]["git_worktree"], "linked");
    assert!(status.get("worktree").is_none(), "{status}");
}

/// AC-076-12：`--worktree` 會話。
#[test]
fn worktree_session_describes_both_directories() {
    let env = Env::new();
    let repo = env.repo();
    let session = env.start(&repo, &["--worktree", "topic"]);
    let status = session.status_with("worktree 分支", |v| v["worktree"].get("original_branch").is_some());
    let want = json!({
        "name": "topic",
        "path": repo.join(".ommd-worktrees/topic"),
        "original_cwd": repo,
        "branch": "topic",
        "original_branch": "main",
    });
    assert_eq!(status["worktree"], want, "{status}");
    assert_eq!(status["workspace"]["git_worktree"], "topic", "{status}");
}

/// 行程群組內還有未結束的行程（殭屍算已結束）。
fn group_alive(group: &str) -> bool {
    fs::read_dir("/proc").unwrap().flatten().any(|entry| {
        let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else { return false };
        // `pid (名稱) 狀態 ppid pgrp …`；名稱可含空白與括號。
        let Some((_, rest)) = stat.rsplit_once(") ") else { return false };
        let fields: Vec<&str> = rest.split(' ').collect();
        fields[0] != "Z" && fields[2] == group
    })
}

/// AC-076-13：git 沒有回應時仍更新狀態列、省略欄位，並終止 git 與它的子行程。
#[cfg(target_os = "linux")]
#[test]
fn unresponsive_git_is_stopped_and_its_fields_are_omitted() {
    let env = Env::new();
    let repo = env.repo();
    git(&repo, &["remote", "add", "origin", "https://github.com/ex/repo.git"]);
    let origin = env.start(&repo, &[]).status_with("對照：正常的 git 有欄位", has_repo);
    assert_eq!(origin["workspace"]["repo"]["name"], "repo");
    fs::remove_file(env.root.join("status")).unwrap();

    // 只有狀態列的查詢不回應；ommd 其他的 git 命令照常執行。
    let real = std::env::split_paths(&std::env::var_os("PATH").unwrap()).map(|d| d.join("git")).find(|p| p.is_file()).unwrap();
    let pids = env.root.join("pids");
    let script = format!(
        "#!/bin/sh\ncase \"$*\" in\n*--path-format=absolute*--git-common-dir*|*'remote get-url origin'*)\n  echo $$ >> '{}'\n  sleep 60\n  exit 1;;\nesac\nexec '{}' \"$@\"\n",
        pids.display(),
        real.display()
    );
    let fake = env.root.join("bin/git");
    fs::write(&fake, script).unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();

    let session = env.start(&repo, &[]);
    let groups = || fs::read_to_string(&pids).unwrap_or_default().lines().map(str::to_string).collect::<Vec<_>>();
    session.wait("假的 git 執行後被終止", || Some(groups()).filter(|g| !g.is_empty() && !g.iter().any(|g| group_alive(g))));
    session.assert_no_git_fields();
    assert!(!groups().iter().any(|g| group_alive(g)));
}
