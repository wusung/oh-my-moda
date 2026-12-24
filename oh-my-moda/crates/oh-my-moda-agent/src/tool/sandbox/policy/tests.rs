use super::*;
use std::fs::create_dir_all;

struct Dirs(tempfile::TempDir, Session);

impl Dirs {
    fn new(dirs: &[&str]) -> Self {
        let base = tempfile::tempdir().unwrap();
        dirs.iter().for_each(|d| create_dir_all(base.path().join(d)).unwrap());
        Self(base, Session::new())
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    fn policy(&self, fs: &SandboxFilesystem) -> Policy {
        let (cwd, home, tmp) = (self.at("home/w"), self.at("home"), self.at("tmp"));
        let context = Context { cwd: &cwd, home: Some(&home), tmp: Some(&tmp), additional: &[], other_settings: &[], session: &self.1, links: &Expected::default(), registry: None, loading: false };
        Policy::new(fs, &context).unwrap()
    }
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn defaults_and_allow_write() {
    let d = Dirs::new(&["home/w", "home/out", "tmp"]);
    let policy = d.policy(&SandboxFilesystem { allow_write: list(&["~/out", "../missing", " "]), ..Default::default() });
    assert_eq!(policy.writable, [d.at("home/w"), d.at("home/out"), d.at("tmp")]);
    assert!(policy.visible.is_empty() && policy.hidden.is_empty());
}

#[test]
fn deny_beats_allow() {
    let d = Dirs::new(&["home/w", "home/a/in", "home/b", "tmp"]);
    let fs = SandboxFilesystem { allow_write: list(&["~/a/in", "~/b"]), deny_write: list(&["~/a"]), deny_read: list(&["~/b"]) };
    let policy = d.policy(&fs);
    assert_eq!(policy.writable, [d.at("home/w"), d.at("tmp")]);
    assert_eq!(policy.hidden, [d.at("home/b")]);
}

/// 工作目錄與暫存目錄在 `denyRead` 之內時仍可用；列入 `denyWrite` 時唯讀但看得到。
#[test]
fn working_directory_stays_usable() {
    let d = Dirs::new(&["home/w", "tmp"]);
    let root = d.at("").display().to_string();
    let policy = d.policy(&SandboxFilesystem { deny_read: list(&[&root, "."]), ..Default::default() });
    assert_eq!(policy.writable, [d.at("home/w"), d.at("tmp")]);
    assert_eq!(policy.hidden, [d.at("").components().collect::<PathBuf>()]);
    let policy = d.policy(&SandboxFilesystem { deny_read: list(&["~/"]), deny_write: list(&["~/"]), ..Default::default() });
    assert_eq!((policy.writable, policy.visible), (vec![d.at("tmp")], vec![d.at("home/w")]));
}

#[test]
fn settings_are_protected_in_every_writable_root() {
    let d = Dirs::new(&["home/w/.git", "home/w/.vscode", "home/.claude", "tmp"]);
    let policy = d.policy(&SandboxFilesystem { allow_write: list(&["~/.claude"]), ..Default::default() });
    let has = |p: &str| policy.read_only.contains(&d.at(p));
    for path in ["home/w/ommd.json", "home/w/.claude/settings.local.json", "home/w/.git/hooks", "home/w/.git/config", "home/w/.vscode"] {
        assert!(has(path), "{path}");
    }
    assert!(has("home/.claude/settings.json") && has("home/.claude/settings.local.json") && has("home/.ommd/settings.json"));
    assert!(has("home/.config/ommd/trusted-folders") && has("home/.ommd.json"), "信任清單與 MCP 核准紀錄");
    assert!(has("home/.local/state/ommd/worktrees"), "worktree 狀態（D-235）");
    assert!(has("home/.local/state/ommd/settings"), "行內設定（D-268）");
    assert!(!has("home/w/.idea"), "不存在的不擺佔位檔");
}

/// 連結換掉後，原本的位置仍受限制；從設定移除該項目才解除。途中每一層連結都要列出。
#[test]
fn denied_targets_stay_denied_after_a_link_changes() {
    let d = Dirs::new(&["home/w", "home/one", "home/two", "tmp"]);
    let link = |target: &str, at: &str| std::os::unix::fs::symlink(target, d.at(at)).unwrap();
    link("mid", "home/w/s");
    link("../one", "home/w/mid");
    let fs = SandboxFilesystem { deny_read: list(&["s"]), deny_write: list(&["mid"]), ..Default::default() };
    let policy = d.policy(&fs);
    assert_eq!(policy.hidden, [d.at("home/one")]);
    assert!(["home/w/s", "home/w/mid"].iter().all(|p| policy.links.iter().any(|(link, _)| *link == d.at(p))), "{:?}", policy.links);

    std::fs::remove_file(d.at("home/w/mid")).unwrap();
    link("../two", "home/w/mid");
    let policy = d.policy(&fs);
    assert_eq!(policy.hidden, [d.at("home/one"), d.at("home/two")]);
    assert!([d.at("home/one"), d.at("home/two")].iter().all(|p| policy.read_only.contains(p)));
    assert!(d.policy(&SandboxFilesystem::default()).hidden.is_empty());
}

#[test]
fn symlink_loops_are_errors() {
    let d = Dirs::new(&["home/w", "tmp"]);
    std::os::unix::fs::symlink("loop", d.at("home/w/loop")).unwrap();
    let cwd = d.at("home/w");
    let context = Context { cwd: &cwd, home: None, tmp: None, additional: &[], other_settings: &[], session: &d.1, links: &Expected::default(), registry: None, loading: false };
    let deny = |fs| Policy::new(&fs, &context).unwrap_err().to_string();
    assert!(deny(SandboxFilesystem { deny_write: list(&["loop"]), ..Default::default() }).contains("命令未執行"));
    assert!(deny(SandboxFilesystem { deny_read: list(&["loop"]), ..Default::default() }).contains("命令未執行"));
}
