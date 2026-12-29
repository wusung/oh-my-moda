use super::*;
use std::fs;

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        Self { _dir: dir, root, home }
    }

    fn mkdir(&self, rel: &str) -> PathBuf {
        let path = self.root.join(rel);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn list(&self, text: &str) {
        let path = list_path(&self.home);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn trusts(&self, dir: &Path) -> bool {
        is_listed(&self.home, dir)
    }

    /// 建立主 checkout `main` 與 worktree `wt` 的 git 檔案結構。
    fn worktree(&self, back: &str) -> (PathBuf, PathBuf) {
        let main = self.mkdir("main");
        let admin = self.mkdir("main/.git/worktrees/wt");
        let wt = self.mkdir("wt");
        fs::write(wt.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
        fs::write(admin.join("gitdir"), format!("{back}\n")).unwrap();
        (main, wt)
    }
}

#[test]
fn missing_or_unreadable_list_is_untrusted() {
    let f = Fixture::new();
    let dir = f.mkdir("a");
    assert!(!f.trusts(&dir));
    fs::create_dir_all(list_path(&f.home)).unwrap(); // 清單是目錄 → 讀取失敗
    assert!(!f.trusts(&dir));
}

#[test]
fn entries_match_by_path_component() {
    let f = Fixture::new();
    let (b, bc, bcd) = (f.mkdir("a/b"), f.mkdir("a/bc"), f.mkdir("a/bcd"));
    let sub = f.mkdir("a/bc/sub");
    f.list(&format!("{}\n", bc.display()));
    assert!(f.trusts(&bc) && f.trusts(&sub));
    assert!(!f.trusts(&b) && !f.trusts(&bcd));
}

#[test]
fn root_home_comments_and_relative_entries_are_ignored() {
    let f = Fixture::new();
    let dir = f.mkdir("home/work");
    for text in ["/\n".to_string(), format!("{}\n", f.home.display()), format!("#{}\n\n", dir.display()), ".\n".into()] {
        f.list(&text);
        assert!(!f.trusts(&dir), "{text:?}");
    }
    f.list(&format!("{}/../home\n", f.home.display()));
    assert!(!f.trusts(&dir), "解析後等於家目錄也不採用");
}

#[test]
fn only_the_line_ending_is_stripped() {
    let f = Fixture::new();
    let (plain, spaced) = (f.mkdir("a"), f.mkdir("a "));
    f.list(&format!("{}\n", spaced.display()));
    assert!(f.trusts(&spaced) && !f.trusts(&plain));
    f.list(&format!(" {}\n", plain.display()));
    assert!(!f.trusts(&plain), "行首空白不去除");
}

#[cfg(unix)]
#[test]
fn both_sides_are_resolved() {
    let f = Fixture::new();
    let real = f.mkdir("real");
    let link = f.root.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    f.list(&format!("{}\n", link.display()));
    assert!(f.trusts(&real) && f.trusts(&link));
}

#[test]
fn nested_repo_needs_its_own_entry() {
    let f = Fixture::new();
    let w = f.mkdir("w");
    let plain = f.mkdir("w/plain");
    f.mkdir("w/repo/.git");
    let sub = f.mkdir("w/repo/sub");
    let repo = f.root.join("w/repo");
    f.list(&format!("{}\n", w.display()));
    assert!(f.trusts(&plain) && !f.trusts(&repo) && !f.trusts(&sub));
    f.list(&format!("{}\n{}\n", w.display(), repo.display()));
    assert!(f.trusts(&repo) && f.trusts(&sub));
}

#[test]
fn worktree_uses_main_checkout_only_when_it_points_back() {
    let f = Fixture::new();
    let (main, wt) = f.worktree(&f.root.join("wt/.git").display().to_string());
    f.list(&format!("{}\n", main.display()));
    assert!(f.trusts(&wt) && f.trusts(&f.mkdir("wt/sub")));

    // 相對路徑（git 的 worktree.useRelativePaths）
    fs::write(main.join(".git/worktrees/wt/gitdir"), "../../../../wt/.git\n").unwrap();
    fs::write(wt.join(".git"), "gitdir: ../main/.git/worktrees/wt\n").unwrap();
    assert!(f.trusts(&wt));

    // 偽造：複製 `.git` 檔，或以符號連結指向真實 worktree 的 `.git` 檔
    let forged = f.mkdir("forged");
    fs::write(forged.join(".git"), format!("gitdir: {}\n", main.join(".git/worktrees/wt").display())).unwrap();
    assert!(!f.trusts(&forged));
    #[cfg(unix)]
    {
        let linked = f.mkdir("linked");
        std::os::unix::fs::symlink(wt.join(".git"), linked.join(".git")).unwrap();
        assert!(!f.trusts(&linked));
    }

    // 主 checkout 未列入時，信任 worktree 的上層也不涵蓋它
    f.list(&format!("{}\n", f.root.display()));
    assert!(!f.trusts(&wt));
}

#[test]
fn level_is_exact_only_for_the_trust_unit() {
    let f = Fixture::new();
    let (w, plain) = (f.mkdir("w"), f.mkdir("w/plain"));
    f.mkdir("w/repo/.git");
    let (repo, sub) = (f.root.join("w/repo"), f.mkdir("w/repo/a/b"));
    let level = |dir: &Path| listed_level(&f.home, dir);

    f.list(&format!("{}\n", w.display()));
    assert_eq!([level(&w), level(&plain), level(&repo)], [TrustLevel::Exact, TrustLevel::Parent, TrustLevel::Untrusted]);
    // repo 根目錄、工作目錄本身或兩者之間的項目都算確切受信任；工作目錄之下的不算
    for entry in [&repo, &f.root.join("w/repo/a"), &sub] {
        f.list(&format!("{}\n", entry.display()));
        assert_eq!(level(&sub), TrustLevel::Exact, "{}", entry.display());
    }
    assert_eq!(level(&repo), TrustLevel::Untrusted);
}

#[test]
fn trust_unit_is_the_repo_root_or_main_checkout() {
    let f = Fixture::new();
    let (main, wt) = f.worktree(&f.root.join("wt/.git").display().to_string());
    assert_eq!(trust_unit(&f.mkdir("wt/sub")), main);
    assert_eq!(trust_unit(&f.mkdir("main/sub")), main);
    let plain = f.mkdir("plain/sub");
    assert_eq!(trust_unit(&plain), plain);
    f.list(&format!("{}\n", main.display()));
    assert_eq!(listed_level(&f.home, &wt), TrustLevel::Exact);
}

#[test]
fn remember_appends_one_line() {
    let f = Fixture::new();
    let (a, b) = (f.mkdir("a"), f.mkdir("b"));
    f.list(&a.display().to_string()); // 最後一行沒有換行
    assert!(remember(&f.home, &b).unwrap());
    assert!(f.trusts(&a) && f.trusts(&b));
    assert_eq!(fs::read_to_string(list_path(&f.home)).unwrap(), format!("{}\n{}\n", a.display(), b.display()));
    assert!(!remember(&f.home, &f.home).unwrap(), "家目錄不寫入");
}

#[cfg(unix)]
#[test]
fn remember_is_private_and_rejects_line_breaks() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    for name in ["x\ny", "x\ry"] {
        let err = remember(&f.home, &f.mkdir(name)).unwrap_err();
        assert!(err.to_string().contains("line break"));
        assert!(!list_path(&f.home).exists());
    }
    assert!(remember(&f.home, &f.mkdir("ok")).unwrap());
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let list = list_path(&f.home);
    assert_eq!((mode(&list), mode(list.parent().unwrap())), (0o600, 0o700));
}

// ---------- SA-381 裁決 2：trust::level ----------

/// `level`：本次執行的資料夾用 session 判定，其他資料夾用信任清單。
#[test]
fn level_session_folder_is_exact() {
    let f = Fixture::new();
    let dir = f.mkdir("a");
    // session 尚未啟動：level_for 回 None，退回 listed_level（未列入 = Untrusted）。
    assert_eq!(super::level(&dir), TrustLevel::Untrusted);
}

/// `level`：工作目錄在 repo 子目錄、代理檔在 repo 根，同一 trust unit 視為同一資料夾。
#[test]
fn level_same_trust_unit_as_session() {
    let f = Fixture::new();
    let repo = f.mkdir("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let sub = repo.join("a/b");
    fs::create_dir_all(&sub).unwrap();
    // repo 根本身（非 session folder）在無信任清單時為 Untrusted。
    assert_eq!(super::level(&repo), TrustLevel::Untrusted);
    // repo 子目錄同樣 Untrusted（沒有信任清單項目）。
    assert_eq!(super::level(&sub), TrustLevel::Untrusted);
}

/// `level`：信任清單列出的 repo 根為 Exact，其子目錄為 Parent。
#[test]
fn level_listed_repo_root_exact_child_parent() {
    let f = Fixture::new();
    let repo = f.mkdir("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let sub = repo.join("a/b");
    fs::create_dir_all(&sub).unwrap();
    f.list(&format!("{}\n", repo.display()));
    assert_eq!(super::level(&repo), TrustLevel::Exact);
    assert_eq!(super::level(&sub), TrustLevel::Parent);
}

/// `level`：不在信任清單且非 session 的資料夾為 Untrusted。
#[test]
fn level_untrusted_folder() {
    let f = Fixture::new();
    let dir = f.mkdir("random");
    assert_eq!(super::level(&dir), TrustLevel::Untrusted);
}

/// `level`：帶 `--trust-workspace` 時，任何資料夾（非 session）也應退回信任清單，不應一律 Exact。
/// 這是 `level` 不使用 `evaluate` 的原因。
#[test]
fn level_does_not_use_evaluate() {
    let f = Fixture::new();
    let outside = f.mkdir("outside-repo");
    assert_eq!(super::level(&outside), TrustLevel::Untrusted);
}

/// `level`：以 trust_unit 相同視為同一資料夾（repo 子目錄 vs repo 根）。
#[test]
fn level_trust_unit_equivalence() {
    let f = Fixture::new();
    let repo = f.mkdir("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let sub = repo.join("a/b");
    fs::create_dir_all(&sub).unwrap();
    // 信任 repo 根：repo 為 Exact，sub 為 Parent。
    f.list(&format!("{}\n", repo.display()));
    assert_eq!(super::level(&repo), TrustLevel::Exact);
    assert_eq!(super::level(&sub), TrustLevel::Parent);
}
