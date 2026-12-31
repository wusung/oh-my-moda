//! D-428：資料夾裡偽造的 `.git` 不能指到別的專案的記憶。每個攻擊情境都與真實 worktree 的對照並列。
#![cfg(unix)]

use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SECRET: &str = "VICTIM-SECRET";
/// 回覆含 `"summary"` 時，執行結束會自動寫入一則記憶。
const CAPTURE: &str = r#"{"summary": "forged capture decision"}"#;

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .envs([("GIT_AUTHOR_NAME", "t"), ("GIT_AUTHOR_EMAIL", "t@example.invalid")])
        .envs([("GIT_COMMITTER_NAME", "t"), ("GIT_COMMITTER_EMAIL", "t@example.invalid")])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// 被害專案 `proj`：一般 repo、一個真實 worktree `real`，以及它的記憶。
struct Victim {
    sb: Sandbox,
    memory: PathBuf,
}

impl Victim {
    fn new() -> Self {
        let sb = Sandbox::new();
        let proj = sb.path("proj");
        git(&proj, &["init", "-q"]);
        git(&proj, &["commit", "-q", "--allow-empty", "-m", "init"]);
        git(&proj, &["worktree", "add", "-q", sb.path("real").to_str().unwrap()]);
        let key = oh_my_moda_agent::tool::memory::default_project_key(&proj);
        let memory = sb.path("home/.claude/projects").join(key).join("memory");
        std::fs::create_dir_all(&memory).unwrap();
        std::fs::write(memory.join("MEMORY.md"), format!("- [note](note.md) — {SECRET}\n")).unwrap();
        std::fs::write(memory.join("note.md"), format!("{SECRET}\n")).unwrap();
        Self { sb, memory }
    }

    fn snapshot(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let entries = std::fs::read_dir(&self.memory).unwrap().flatten();
        entries.map(|e| (e.path(), std::fs::read(e.path()).unwrap())).collect()
    }

    fn command(&self, dir: &Path, port: u16, args: &[&str]) -> Command {
        let mut cmd = self.sb.command(port, args);
        cmd.current_dir(dir).env_remove("OMMD_MEMORY_DIR").stdin(Stdio::null());
        cmd
    }

    /// 在 `dir` 執行 `-p`，回傳第一個模型請求。
    fn print(&self, dir: &Path) -> Value {
        let (stub, port) = Stub::start(vec![Reply::Json(vec![text(CAPTURE)])]);
        let out = self.command(dir, port, &["-p", "hello"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        stub.request(1)
    }

    fn memory_command(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.command(dir, 9, &[&["memory"], args].concat()).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// 在 `dir` 讀、自動寫入、手動寫入與刪除，都碰不到被害專案的記憶。
    fn assert_untouched_from(&self, dir: &Path) {
        let before = self.snapshot();
        let request = self.print(dir).to_string();
        assert!(!request.contains(SECRET), "{request}");
        assert_eq!(self.snapshot(), before, "自動擷取改到了別的專案");
        assert!(!self.memory_command(dir, &["list"]).contains(SECRET));
        self.memory_command(dir, &["write", "planted", "-c", "planted"]);
        self.memory_command(dir, &["delete", "note"]);
        assert_eq!(self.snapshot(), before);
    }
}

fn folder(sb: &Sandbox, name: &str) -> PathBuf {
    let dir = sb.path(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `.git` 指向資料夾自己內部的假目錄，假目錄的 `commondir` 指向別的專案。
#[test]
fn a_fake_gitdir_inside_the_folder_reaches_nothing() {
    let victim = Victim::new();
    let evil = folder(&victim.sb, "evil");
    let fake = folder(&victim.sb, "evil/fake");
    std::fs::write(evil.join(".git"), "gitdir: fake\n").unwrap();
    std::fs::write(fake.join("commondir"), format!("{}\n", victim.sb.path("proj/.git").display())).unwrap();
    victim.assert_untouched_from(&evil);
}

/// 直接指向別的專案真實的 `.git/worktrees/<名稱>`；反向指標指回別處。
#[test]
fn borrowing_another_projects_worktree_entry_reaches_nothing() {
    let victim = Victim::new();
    let evil = folder(&victim.sb, "evil");
    let admin = victim.sb.path("proj/.git/worktrees/real");
    std::fs::write(evil.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
    victim.assert_untouched_from(&evil);
}

#[test]
fn a_symlink_to_a_real_worktree_gitfile_reaches_nothing() {
    let victim = Victim::new();
    let evil = folder(&victim.sb, "evil");
    std::os::unix::fs::symlink(victim.sb.path("real/.git"), evil.join(".git")).unwrap();
    victim.assert_untouched_from(&evil);
}

/// 對照：真實的 worktree 與主 checkout 共用記憶；一般 repo 的子目錄用根目錄的記憶。
#[test]
fn a_real_worktree_and_a_subdirectory_share_the_memory() {
    for dir in ["real", "proj/sub"] {
        let victim = Victim::new();
        let dir = folder(&victim.sb, dir);
        let before = victim.snapshot();
        let request = victim.print(&dir).to_string();
        assert!(request.contains(SECRET), "{request}");
        assert_ne!(victim.snapshot(), before, "對照：自動擷取應寫入共用的記憶");
        assert!(victim.memory_command(&dir, &["list"]).contains(SECRET));
        victim.memory_command(&dir, &["delete", "note"]);
        assert!(!victim.memory.join("note.md").exists());
    }
}
