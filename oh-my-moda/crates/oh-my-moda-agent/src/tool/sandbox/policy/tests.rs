use super::*;
use super::super::mounts::Mounts;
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
        self.policy_with(fs, None)
    }

    fn policy_with(&self, fs: &SandboxFilesystem, shell: Option<&Path>) -> Policy {
        let (cwd, home, tmp) = (self.at("home/w"), self.at("home"), self.at("tmp"));
        let context = Context { cwd: &cwd, home: Some(&home), tmp: Some(&tmp), additional: &[], other_settings: &[], shell, session: &self.1, links: &Expected::default(), registry: None, loading: false };
        Policy::new(fs, &context, &Credentials::default()).unwrap()
    }
}

/// D-225：bash 在可寫或隱藏的目錄內時，單獨以唯讀加入；其他位置不必處理。
#[test]
fn the_shell_is_visible_and_read_only() {
    let d = Dirs::new(&["home/w/bin", "home/tools", "tmp"]);
    for file in ["home/w/bin/bash", "home/tools/bash"] {
        std::fs::write(d.at(file), "").unwrap();
    }
    std::os::unix::fs::symlink("bin/bash", d.at("home/w/link")).unwrap();
    let nothing = SandboxFilesystem::default();
    let inside = d.policy_with(&nothing, Some(&d.at("home/w/link")));
    assert_eq!(inside.visible, [d.at("home/w/bin/bash")]);
    assert!(inside.read_only.contains(&d.at("home/w/bin/bash")) && inside.links.iter().any(|(link, _)| *link == d.at("home/w/link")));
    let outside = d.policy_with(&nothing, Some(&d.at("home/tools/bash")));
    assert!(outside.visible.is_empty() && !outside.read_only.contains(&d.at("home/tools/bash")));
    for (denied, hidden) in [("~/tools", vec![d.at("home/tools")]), ("~/tools/bash", vec![])] {
        let fs = SandboxFilesystem { deny_read: list(&[denied]), ..Default::default() };
        let policy = d.policy_with(&fs, Some(&d.at("home/tools/bash")));
        assert_eq!((policy.visible, policy.hidden), (vec![d.at("home/tools/bash")], hidden), "{denied}");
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
    let fs = SandboxFilesystem { allow_write: list(&["~/a/in", "~/b"]), deny_write: list(&["~/a"]), deny_read: list(&["~/b"]), ..Default::default() };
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
    let context = Context { cwd: &cwd, home: None, tmp: None, additional: &[], other_settings: &[], shell: None, session: &d.1, links: &Expected::default(), registry: None, loading: false };
    let deny = |fs| Policy::new(&fs, &context, &Credentials::default()).unwrap_err().to_string();
    assert!(deny(SandboxFilesystem { deny_write: list(&["loop"]), ..Default::default() }).contains("命令未執行"));
    assert!(deny(SandboxFilesystem { deny_read: list(&["loop"]), ..Default::default() }).contains("命令未執行"));
}

// ---- FR-073-18：憑證位置接入（SA-340）----

fn cred_policy(d: &Dirs, fs: &SandboxFilesystem, cred: &Credentials) -> Policy {
    let (cwd, home, tmp) = (d.at("home/w"), d.at("home"), d.at("tmp"));
    let context = Context { cwd: &cwd, home: Some(&home), tmp: Some(&tmp), additional: &[], other_settings: &[], shell: None, session: &d.1, links: &Expected::default(), registry: None, loading: false };
    Policy::new(fs, &context, cred).unwrap()
}

fn reopen_of(d: &Dirs, rel: &str) -> super::super::credentials::Reopen {
    super::super::credentials::Reopen { location: d.at("home/.aws"), path: d.at(rel) }
}

#[test]
fn credential_location_is_hidden_and_trusted_reopen_of_existing_file_is_visible() {
    let d = Dirs::new(&["home/w", "home/.aws", "tmp"]);
    std::fs::write(d.at("home/.aws/config"), "fake").unwrap();
    let cred = Credentials { locations: vec![d.at("home/.aws")], reopened: vec![reopen_of(&d, "home/.aws/config")], ..Default::default() };
    let policy = cred_policy(&d, &SandboxFilesystem::default(), &cred);
    assert!(policy.hidden.contains(&d.at("home/.aws")));
    assert!(policy.visible.contains(&d.at("home/.aws/config")));
}

#[test]
fn missing_trusted_reopen_target_does_not_break_the_sandbox() {
    // 不存在的檔案不掛載（否則所有命令都會失敗）。
    let d = Dirs::new(&["home/w", "home/.aws", "tmp"]);
    let cred = Credentials { locations: vec![d.at("home/.aws")], reopened: vec![reopen_of(&d, "home/.aws/credentials")], ..Default::default() };
    let policy = cred_policy(&d, &SandboxFilesystem::default(), &cred);
    assert!(!policy.visible.contains(&d.at("home/.aws/credentials")));
    assert!(policy.hidden.contains(&d.at("home/.aws")));
}

#[test]
fn whole_trusted_location_is_not_hidden() {
    // allowRead 指到整個憑證位置：不再隱藏，改為唯讀可見。
    let d = Dirs::new(&["home/w", "home/.aws", "tmp"]);
    let cred = Credentials { locations: vec![d.at("home/.aws")], reopened: vec![reopen_of(&d, "home/.aws")], ..Default::default() };
    let policy = cred_policy(&d, &SandboxFilesystem::default(), &cred);
    assert!(!policy.hidden.contains(&d.at("home/.aws")));
    assert!(policy.visible.contains(&d.at("home/.aws")));
}

#[test]
fn user_deny_read_on_same_path_keeps_trusted_reopen_hidden() {
    let d = Dirs::new(&["home/w", "home/.aws", "tmp"]);
    std::fs::write(d.at("home/.aws/config"), "fake").unwrap();
    let fs = SandboxFilesystem { deny_read: vec![d.at("home/.aws/config").to_string_lossy().into_owned()], ..Default::default() };
    let cred = Credentials { locations: vec![d.at("home/.aws")], reopened: vec![reopen_of(&d, "home/.aws/config")], ..Default::default() };
    let policy = cred_policy(&d, &fs, &cred);
    assert!(!policy.visible.contains(&d.at("home/.aws/config")));
}

#[test]
fn project_write_inside_credentials_is_removed_but_trusted_write_stays() {
    let d = Dirs::new(&["home/w", "home/.aws", "tmp"]);
    let fs = SandboxFilesystem { allow_write: vec![d.at("home/.aws").to_string_lossy().into_owned()], ..Default::default() };
    let project = Credentials { locations: vec![d.at("home/.aws")], ..Default::default() };
    assert!(!cred_policy(&d, &fs, &project).writable.contains(&d.at("home/.aws")));
    let trusted = Credentials { locations: vec![d.at("home/.aws")], writable: vec![reopen_of(&d, "home/.aws")], reopened: vec![reopen_of(&d, "home/.aws")], ..Default::default() };
    assert!(cred_policy(&d, &fs, &trusted).writable.contains(&d.at("home/.aws")));
}

#[test]
fn general_allow_on_writable_workdir_does_not_make_it_read_only() {
    // denyRead ~ 加 allowRead 工作目錄：工作目錄本來就可讀寫，不得被唯讀蓋過。
    let d = Dirs::new(&["home/w", "tmp"]);
    let cwd = d.at("home/w");
    let fs = SandboxFilesystem { deny_read: vec![d.at("home").to_string_lossy().into_owned()], ..Default::default() };
    let cred = Credentials { general: vec![super::super::credentials::General { trusted: false, path: cwd.clone() }], ..Default::default() };
    let policy = cred_policy(&d, &fs, &cred);
    assert!(policy.writable.contains(&cwd));
    assert!(!policy.visible.contains(&cwd));
}

#[test]
fn general_allow_deeper_than_deny_inside_workdir_is_read_only_visible() {
    // 工作目錄內 denyRead ./secret、allowRead ./secret/a：a 可見（唯讀），secret 其餘仍隱藏。
    let d = Dirs::new(&["home/w/secret", "tmp"]);
    std::fs::write(d.at("home/w/secret/a"), "A").unwrap();
    let fs = SandboxFilesystem { deny_read: vec![d.at("home/w/secret").to_string_lossy().into_owned()], ..Default::default() };
    let a = d.at("home/w/secret/a");
    let cred = Credentials { general: vec![super::super::credentials::General { trusted: false, path: a.clone() }], ..Default::default() };
    let policy = cred_policy(&d, &fs, &cred);
    assert!(policy.visible.contains(&a));
    assert!(policy.hidden.contains(&d.at("home/w/secret")));
}

/// SA-353：linked worktree 只開放主 git 目錄與自己的 worktree 目錄；主工作樹其餘檔案與保護檔案唯讀。
#[test]
fn a_linked_worktree_opens_only_its_git_registry_entry() {
    let d = Dirs::new(&["home/main/.git/objects", "home/main/.git/refs", "home/main/.git/worktrees/w", "home/w", "tmp"]);
    std::fs::write(d.at("home/main/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(d.at("home/main/.git/config"), "").unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/commondir"), "../..\n").unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/gitdir"), format!("{}\n", d.at("home/w/.git").display())).unwrap();
    std::fs::write(d.at("home/w/.git"), format!("gitdir: {}\n", d.at("home/main/.git/worktrees/w").display())).unwrap();
    let policy = d.policy(&SandboxFilesystem::default());
    assert!(policy.writable.contains(&d.at("home/main/.git")) && policy.writable.contains(&d.at("home/main/.git/worktrees/w")));
    assert!(!policy.writable.contains(&d.at("home/main")));
    assert!(policy.read_only.contains(&d.at("home/main/.git/config")) && policy.read_only.contains(&d.at("home/main/.git/worktrees/w/commondir")));
    assert!(policy.read_only.contains(&d.at("home/w/.git")));
}

/// SA-353 點 1：主 git 目錄可寫時，config、hooks 一律唯讀，不論指標是相對路徑、途中有連結，或由 allowWrite 直接列出。
#[test]
fn a_writable_git_directory_is_protected_however_it_became_writable() {
    let fixture = |d: &Dirs, pointer: String| {
        std::fs::write(d.at("home/w/.git"), format!("gitdir: {pointer}\n")).unwrap();
    };
    let registry = ["home/main/.git/objects", "home/main/.git/refs", "home/main/.git/worktrees/w", "home/w", "tmp"];
    let setup = |d: &Dirs| {
        std::fs::write(d.at("home/main/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(d.at("home/main/.git/worktrees/w/commondir"), "../..\n").unwrap();
        std::fs::write(d.at("home/main/.git/worktrees/w/gitdir"), format!("{}\n", d.at("home/w/.git").display())).unwrap();
    };
    let assert_protected = |policy: &Policy, d: &Dirs| {
        for file in ["config", "hooks"] {
            assert!(policy.read_only.contains(&d.at(&format!("home/main/.git/{file}"))), "{file}");
        }
    };
    // 相對路徑
    let d = Dirs::new(&registry);
    setup(&d);
    fixture(&d, "../main/.git/worktrees/w".into());
    assert_protected(&d.policy(&SandboxFilesystem::default()), &d);
    // 途中有連結
    let d = Dirs::new(&registry);
    setup(&d);
    std::os::unix::fs::symlink(d.at("home/main"), d.at("home/link")).unwrap();
    fixture(&d, d.at("home/link/.git/worktrees/w").display().to_string());
    assert_protected(&d.policy(&SandboxFilesystem::default()), &d);
    // allowWrite 直接列出 .git（一般 repo，不是 worktree）
    let d = Dirs::new(&["home/main/.git/objects", "home/main/.git/refs", "home/w", "tmp"]);
    std::fs::write(d.at("home/main/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let fs = SandboxFilesystem { allow_write: list(&["~/main/.git"]), ..Default::default() };
    let policy = d.policy(&fs);
    assert!(policy.writable.contains(&d.at("home/main/.git")));
    assert_protected(&policy, &d);
}

/// SA-353 點 3：`denyWrite` 列出 worktree 的登記目錄時，worktree 自己的目錄不得可寫。
#[test]
fn a_denied_worktree_registry_stays_read_only() {
    let d = Dirs::new(&["home/main/.git/objects", "home/main/.git/refs", "home/main/.git/worktrees/w", "home/w", "tmp"]);
    std::fs::write(d.at("home/main/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/commondir"), "../..\n").unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/gitdir"), format!("{}\n", d.at("home/w/.git").display())).unwrap();
    std::fs::write(d.at("home/w/.git"), format!("gitdir: {}\n", d.at("home/main/.git/worktrees/w").display())).unwrap();
    let fs = SandboxFilesystem { deny_write: list(&["~/main/.git/worktrees"]), ..Default::default() };
    let policy = d.policy(&fs);
    assert!(!policy.writable.contains(&d.at("home/main/.git/worktrees/w")));
    assert!(policy.read_only.contains(&d.at("home/main/.git/worktrees")));
}

/// SA-353 點 1：工作目錄偽造出 git 目錄的條件（HEAD、objects、refs）時，設定檔保護仍在，git 保護是額外加上的。
#[test]
fn a_forged_git_directory_keeps_the_settings_protection() {
    let d = Dirs::new(&["home/w/objects", "home/w/refs", "tmp"]);
    std::fs::write(d.at("home/w/HEAD"), "ref: refs/heads/main\n").unwrap();
    let policy = d.policy(&SandboxFilesystem::default());
    for file in [".claude/settings.json", ".mcp.json", "ommd.json"] {
        assert!(policy.read_only.contains(&d.at(&format!("home/w/{file}"))), "{file}");
    }
    assert!(policy.read_only.contains(&d.at("home/w/config")) && policy.read_only.contains(&d.at("home/w/hooks")));
}

/// SA-353 點 2：同一會話中判定過的 git 目錄，之後移走 `refs` 也不解除保護。
#[test]
fn a_git_directory_seen_once_stays_protected_after_refs_are_moved() {
    let d = Dirs::new(&["home/main/.git/objects", "home/main/.git/refs", "home/w", "tmp"]);
    std::fs::write(d.at("home/main/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let fs = SandboxFilesystem { allow_write: list(&["~/main/.git"]), ..Default::default() };
    assert!(d.policy(&fs).read_only.contains(&d.at("home/main/.git/config")));
    std::fs::rename(d.at("home/main/.git/refs"), d.at("home/main/.git/r")).unwrap();
    let policy = d.policy(&fs);
    assert!(policy.read_only.contains(&d.at("home/main/.git/config")) && policy.read_only.contains(&d.at("home/main/.git/hooks")));
    assert!(policy.marks.contains(&(d.at("home/main/.git/hooks"), Mark::GitDir)));
}

/// SA-353 裁決 5：巢狀 repo 的 `.git` 目錄與子模組工作目錄的 `.git` 檔唯讀；子模組的 git 目錄可寫，但其 config 唯讀。
#[test]
fn nested_repositories_and_submodule_files_are_protected() {
    let d = Dirs::new(&[
        "home/w/inner/.git/objects",
        "home/w/inner/.git/refs",
        "home/w/.git/objects",
        "home/w/.git/refs",
        "home/w/.git/modules/s/objects",
        "home/w/.git/modules/s/refs",
        "home/w/sub",
        "tmp",
    ]);
    for gitdir in ["home/w/inner/.git", "home/w/.git", "home/w/.git/modules/s"] {
        std::fs::write(d.at(&format!("{gitdir}/HEAD")), "ref: refs/heads/main\n").unwrap();
    }
    std::fs::write(d.at("home/w/sub/.git"), "gitdir: ../.git/modules/s\n").unwrap();
    let policy = d.policy(&SandboxFilesystem::default());
    assert!(policy.read_only.contains(&d.at("home/w/inner/.git/config")) && policy.read_only.contains(&d.at("home/w/inner/.git/hooks")));
    assert!(policy.read_only.contains(&d.at("home/w/sub/.git")));
    assert!(policy.writable.contains(&d.at("home/w/.git/modules/s")));
    assert!(policy.read_only.contains(&d.at("home/w/.git/modules/s/config")));
}

/// 審查：巢狀 repo 的精簡保護清單，表格每一列都有「保護」與「不保護」的對照。
#[test]
fn nested_repository_protection_list_is_lean() {
    let d = Dirs::new(&[
        "home/w/plain/.git/objects/info",
        "home/w/plain/.git/refs",
        "home/w/wtcfg/.git/objects",
        "home/w/wtcfg/.git/refs",
        "home/w/mods/.git/objects",
        "home/w/mods/.git/refs",
        "home/w/incl/.git/objects",
        "home/w/incl/.git/refs",
        "home/w/badutf/.git/objects",
        "home/w/badutf/.git/refs",
        "home/w/cwexists/.git/objects",
        "home/w/cwexists/.git/refs",
        "home/w/wt/.git/objects",
        "home/w/wt/.git/refs",
        "home/w/wt/.git/worktrees/x",
        "tmp",
    ]);
    for repo in ["plain", "wtcfg", "mods", "wt", "incl", "badutf", "cwexists"] {
        std::fs::write(d.at(&format!("home/w/{repo}/.git/HEAD")), "ref: refs/heads/main\n").unwrap();
        std::fs::write(d.at(&format!("home/w/{repo}/.git/config")), "[core]\n\tbare = false\n").unwrap();
    }
    // config 含 include：config.worktree 需要保護；config 不是有效 UTF-8：讀不到，也保護。
    std::fs::write(d.at("home/w/incl/.git/config"), "[include]\n\tpath = x\n").unwrap();
    std::fs::write(d.at("home/w/badutf/.git/config"), [0xffu8, 0xfe, 0x00]).unwrap();
    // config.worktree 已存在、config 沒有相關設定：仍保護（已存在即列）。
    std::fs::write(d.at("home/w/cwexists/.git/config.worktree"), "[core]\n\tbare = false\n").unwrap();
    // 含 worktreeConfig 的 config：config.worktree 需要保護。
    std::fs::write(d.at("home/w/wtcfg/.git/config"), "[extensions]\n\tworktreeConfig = true\n").unwrap();
    let policy = d.policy(&SandboxFilesystem::default());
    let ro = |rel: &str| policy.read_only.contains(&d.at(&format!("home/w/{rel}")));
    // 一律保護（即使不存在）。
    for repo in ["plain", "wtcfg", "mods", "wt", "incl", "badutf", "cwexists"] {
        assert!(ro(&format!("{repo}/.git/config")) && ro(&format!("{repo}/.git/hooks")) && ro(&format!("{repo}/.git/commondir")), "{repo}");
        // modules 一律保護（審查更正），即使不存在、工作目錄沒有 .gitmodules。
        assert!(ro(&format!("{repo}/.git/modules")), "{repo}");
    }
    // config.worktree：不存在且 config 沒有相關設定 → 不列；config 含 worktreeConfig、include → 列；config 讀不到 → 列。
    assert!(!ro("plain/.git/config.worktree") && ro("wtcfg/.git/config.worktree"));
    assert!(ro("incl/.git/config.worktree") && ro("badutf/.git/config.worktree"));
    assert!(ro("cwexists/.git/config.worktree"), "config.worktree 已存在且 config 沒有相關設定，仍須列入");
    // worktrees：不存在 → 不列；存在 → 列。
    assert!(!ro("plain/.git/worktrees") && ro("wt/.git/worktrees"));
    // objects/info/alternates：一律不列，即使 objects/info 存在。
    assert!(!ro("plain/.git/objects/info/alternates"));
}

/// 審查第 2 點：工作目錄經由符號連結時，未明列的子模組仍不建設定檔佔位（比對的是解析後的路徑）。
#[test]
fn implicit_submodules_match_through_a_symlinked_workdir() {
    let d = Dirs::new(&["home/real/.git/objects", "home/real/.git/refs", "home/real/.git/modules/s/objects", "home/real/.git/modules/s/refs", "tmp"]);
    std::fs::write(d.at("home/real/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(d.at("home/real/.git/modules/s/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::os::unix::fs::symlink(d.at("home/real"), d.at("home/w")).unwrap();
    let policy = d.policy(&SandboxFilesystem::default());
    let s = d.at("home/real/.git/modules/s");
    assert!(policy.writable.contains(&s) && policy.read_only.contains(&s.join("config")));
    assert!(!policy.read_only.contains(&s.join(".mcp.json")), "未明列的子模組不得建立設定檔佔位");
}

/// SA-353 裁決 5：掃描後移除的巢狀 repo 不得因保護而被重新建立（不建佔位，也不列入）。
#[test]
fn a_removed_nested_repository_is_not_recreated() {
    let d = Dirs::new(&["home/w/inner/.git/objects", "home/w/inner/.git/refs", "tmp"]);
    std::fs::write(d.at("home/w/inner/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    assert!(d.policy(&SandboxFilesystem::default()).read_only.contains(&d.at("home/w/inner/.git/config")));
    std::fs::remove_dir_all(d.at("home/w/inner/.git")).unwrap();
    let policy = d.policy(&SandboxFilesystem::default());
    let gone = d.at("home/w/inner/.git");
    assert!(!policy.read_only.iter().any(|p| p.starts_with(&gone)) && !policy.marks.iter().any(|(p, _)| p.starts_with(&gone)));
    assert!(!gone.exists());
}

/// 審查第 2 點：linked worktree 自己的 `modules` 與主 git 目錄一致：子模組的 config、hooks 唯讀，子模組目錄本身可寫。
#[test]
fn a_worktree_registry_submodule_keeps_its_config_read_only() {
    let d = Dirs::new(&[
        "home/main/.git/objects",
        "home/main/.git/refs",
        "home/main/.git/worktrees/w/modules/x/objects",
        "home/main/.git/worktrees/w/modules/x/refs",
        "home/w",
        "tmp",
    ]);
    std::fs::write(d.at("home/main/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/HEAD"), "ref: refs/heads/w\n").unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/commondir"), "../..\n").unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/gitdir"), format!("{}\n", d.at("home/w/.git").display())).unwrap();
    std::fs::write(d.at("home/main/.git/worktrees/w/modules/x/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(d.at("home/w/.git"), format!("gitdir: {}\n", d.at("home/main/.git/worktrees/w").display())).unwrap();
    let policy = d.policy(&SandboxFilesystem::default());
    let x = d.at("home/main/.git/worktrees/w/modules/x");
    assert!(policy.writable.contains(&x));
    assert!(policy.read_only.contains(&x.join("config")) && policy.read_only.contains(&x.join("hooks")));
    assert!(policy.read_only.contains(&d.at("home/main/.git/worktrees/w/modules")));
}

/// 審查第 3 點：使用者沒有明列的子模組不建立設定檔佔位；明列的仍保護。兩種都保護 git 目錄本身。
#[test]
fn implicit_submodules_skip_settings_but_listed_ones_keep_them() {
    let d = Dirs::new(&[
        "home/w/.git/objects",
        "home/w/.git/refs",
        "home/w/.git/modules/s/objects",
        "home/w/.git/modules/s/refs",
        "home/w/.git/modules/t/objects",
        "home/w/.git/modules/t/refs",
        "tmp",
    ]);
    for gitdir in ["home/w/.git", "home/w/.git/modules/s", "home/w/.git/modules/t"] {
        std::fs::write(d.at(&format!("{gitdir}/HEAD")), "ref: refs/heads/main\n").unwrap();
    }
    let s = d.at("home/w/.git/modules/s");
    let t = d.at("home/w/.git/modules/t");
    let implicit = d.policy(&SandboxFilesystem::default());
    assert!(implicit.read_only.contains(&s.join("config")) && implicit.writable.contains(&s));
    assert!(!implicit.read_only.contains(&s.join(".mcp.json")));
    let listed = d.policy(&SandboxFilesystem { allow_write: list(&["~/w/.git/modules/t"]), ..Default::default() });
    assert!(listed.read_only.contains(&t.join("config")) && listed.read_only.contains(&t.join(".mcp.json")));
}

/// D-426：`~/.local/state/ommd` 存在、兩個狀態目錄不存在、家目錄可寫。
fn d426_policy(extra: &[&str]) -> (Dirs, Policy, [PathBuf; 2]) {
    let d = Dirs::new(&[&["home/w", "tmp"], extra].concat());
    let policy = d.policy(&SandboxFilesystem { allow_write: list(&["~"]), ..Default::default() });
    let state = ["home/.local/state/ommd/worktrees", "home/.local/state/ommd/settings"].map(|p| d.at(p));
    (d, policy, state)
}

/// 佔位是目錄，沙箱內唯讀；執行期間主機端照常寫入。釋放時空目錄刪除、有檔案的保留。
#[test]
fn d426_state_directories_are_held_as_directories() {
    for write in [false, true] {
        let (_d, policy, state) = d426_policy(&["home/.local/state/ommd"]);
        let mounts = Mounts::build(&policy).unwrap();
        for dir in &state {
            assert!(dir.symlink_metadata().unwrap().is_dir(), "{}", dir.display());
            let read_only = mounts.args.windows(3).any(|a| a[0] == "--ro-bind" && a[1] == dir.as_os_str() && a[2] == dir.as_os_str());
            assert!(read_only, "{:?}", mounts.args);
            if write {
                // 與 `worktree` 狀態的寫法相同。
                oh_my_moda_config::env::ensure_dir_700(dir).unwrap();
                std::fs::write(dir.join("state.json"), "{}").unwrap();
            }
        }
        if write {
            let _lock = crate::agent::tests::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let home = std::env::var_os("HOME");
            crate::agent::tests::set_home(&_d.at("home"));
            let stored = oh_my_moda_config::inline_settings::store("{}");
            if let Some(home) = &home {
                crate::agent::tests::set_home(Path::new(home));
            }
            assert!(stored.unwrap().starts_with(&state[1]));
        }
        drop(mounts);
        for dir in &state {
            assert_eq!(dir.join("state.json").is_file(), write, "{}", dir.display());
            assert_eq!(dir.exists(), write, "{}", dir.display());
        }
    }
}

/// 對照：上層也不存在時佔位的是上層目錄，結束後不留東西。
#[test]
fn d426_missing_parents_are_removed_afterwards() {
    let (d, policy, _) = d426_policy(&[]);
    let mounts = Mounts::build(&policy).unwrap();
    assert!(d.at("home/.local").is_dir());
    drop(mounts);
    assert!(!d.at("home/.local").exists());
}

/// 舊版遺留的 JSON 佔位檔在一次命令後清除；使用者自己的同名檔案不動。
#[test]
fn d426_only_a_leftover_placeholder_file_is_removed() {
    let (_d, policy, state) = d426_policy(&["home/.local/state/ommd"]);
    std::fs::write(&state[0], "{}\n \n  \n").unwrap();
    std::fs::write(&state[1], "mine\n").unwrap();
    drop(Mounts::build(&policy).unwrap());
    assert!(!state[0].exists());
    assert_eq!(std::fs::read_to_string(&state[1]).unwrap(), "mine\n");
}
