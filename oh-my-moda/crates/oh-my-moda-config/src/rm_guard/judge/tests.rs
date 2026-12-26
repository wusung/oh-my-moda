//! 判定函式的單元測試（AC-328-01～04）；不執行 `rm`。
//!
//! 暫存目錄當成根目錄，由核心的 `openat2(RESOLVE_IN_ROOT)` 解析其中的絕對路徑、`..` 與連結。

use super::*;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{symlink, MetadataExt};
use std::path::{Path, PathBuf};

mod random;

struct Tree {
    base: tempfile::TempDir,
    root: OwnedFd,
    /// `rm` 的目前目錄，從這棵樹的根目錄算起。
    cwd: String,
}

impl Tree {
    fn empty() -> Self {
        let base = tempfile::tempdir().unwrap();
        let root = std::fs::File::open(base.path()).unwrap().into();
        Self { base, root, cwd: "/".to_string() }
    }

    /// 家目錄 `/home/u`：可見 `f1`、`f2`、`keep`、`w`，隱藏 `.claude`、`.ssh`、`.x`；工作目錄 `/home/u/w`。
    fn new() -> Self {
        let mut tree = Self::empty();
        for dir in ["home/u/keep", "home/u/w/sub", "home/u/.claude", "home/u/.ssh", "home/other", "usr/bin", "etc/ssh", "tmp/x", "var/log", "data", "work"] {
            tree.dir(dir);
        }
        for file in ["home/u/f1", "home/u/f2", "home/u/.x", "home/u/w/a", "tmp/y"] {
            tree.file(file);
        }
        tree.link("usr/bin", "bin");
        tree.link("/home/u", "home/u/w/to-home");
        tree.link("/usr", "home/u/w/to-usr");
        tree.cwd = "/home/u/w".to_string();
        tree
    }

    fn at(&self, path: &str) -> PathBuf {
        self.base.path().join(path.trim_start_matches('/'))
    }

    fn dir(&self, path: &str) {
        std::fs::create_dir_all(self.at(path)).unwrap();
    }

    fn file(&self, path: &str) {
        std::fs::write(self.at(path), "").unwrap();
    }

    fn link(&self, target: &str, path: &str) {
        symlink(target, self.at(path)).unwrap();
    }

    fn open(&self, path: &OsStr, flags: i32) -> Option<OwnedFd> {
        let mut text = Vec::new();
        if path.as_bytes().first() != Some(&b'/') {
            text.extend_from_slice(self.cwd.as_bytes());
            text.push(b'/');
        }
        text.extend_from_slice(path.as_bytes());
        let text = std::ffi::CString::new(text).unwrap();
        // SAFETY: `open_how` 全為 0 是有效值；指標在呼叫期間有效。
        unsafe {
            let mut how: libc::open_how = std::mem::zeroed();
            how.flags = (flags | libc::O_CLOEXEC) as u64;
            how.resolve = libc::RESOLVE_IN_ROOT;
            loop {
                let fd = libc::syscall(libc::SYS_openat2, self.root.as_raw_fd(), text.as_ptr(), &how, std::mem::size_of_val(&how));
                if fd >= 0 {
                    return Some(OwnedFd::from_raw_fd(fd as i32));
                }
                match *libc::__errno_location() {
                    libc::EAGAIN => {} // 解析 `..` 時，系統上有其他改名或掛載
                    libc::ENOSYS => panic!("核心沒有 openat2"),
                    _ => return None,
                }
            }
        }
    }

    fn node(&self, path: &OsStr, flags: i32) -> Option<Node> {
        let meta = std::fs::File::from(self.open(path, libc::O_PATH | flags)?).metadata().unwrap();
        Some(Node { id: (meta.dev(), meta.ino()), is_dir: meta.is_dir(), is_link: meta.is_symlink() })
    }

    fn judge(&self, args: &[&str]) -> Option<Kind> {
        judge(args, Some("/home/u".as_ref()), self).map(|hit| hit.kind)
    }

    #[track_caller]
    fn refuses(&self, kind: Kind, targets: &[&str]) {
        for target in targets {
            assert_eq!(self.judge(&["-rf", target]), Some(kind), "{target}（目前目錄 {}）", self.cwd);
        }
    }

    #[track_caller]
    fn allows(&self, targets: &[&str]) {
        for target in targets {
            assert_eq!(self.judge(&["-rf", target]), None, "{target}（目前目錄 {}）", self.cwd);
        }
    }
}

impl Files for Tree {
    fn lstat(&self, path: &OsStr) -> Option<Node> {
        self.node(path, libc::O_NOFOLLOW)
    }

    fn stat(&self, path: &OsStr) -> Option<Node> {
        self.node(path, 0)
    }

    fn list(&self, path: &OsStr) -> Option<Vec<OsString>> {
        let fd = self.open(path, libc::O_PATH)?;
        let dir = std::fs::read_dir(format!("/proc/self/fd/{}", fd.as_raw_fd())).ok()?;
        dir.map(|e| e.map(|e| e.file_name()).ok()).collect()
    }
}

#[test]
fn t1_home_and_its_parents() {
    let mut tree = Tree::new();
    tree.refuses(Kind::Home, &["/home/u", "/home/u/", "/home/u//", "/home/u/w/../", "//home//u", "to-home/", "/home/u/w/to-home/", "../", "sub/../../"]);
    tree.refuses(Kind::HomeParent, &["/home", "/home/", "/home/other/../", "../../", "to-home/../"]);
    tree.allows(&["/home/u/keep", "/home/u/.claude", "/home/u/.ssh", "/home/other", "/home/u/none", "/none/x"]);
    tree.cwd = "/home".to_string();
    tree.refuses(Kind::Home, &["u", "u/", "./u"]);
    tree.allows(&["other"]);
}

#[test]
fn t2_all_of_home() {
    let mut tree = Tree::new();
    let home = |names: &[&str]| names.iter().map(|n| format!("/home/u/{n}")).collect::<Vec<_>>();
    let check = |tree: &Tree, names: &[&str], expected| {
        let paths = home(names);
        let args: Vec<&str> = std::iter::once("-rf").chain(paths.iter().map(String::as_str)).collect();
        assert_eq!(tree.judge(&args), expected, "{names:?}");
    };
    let all = Some(Kind::HomeContents);
    check(&tree, &["f1", "f2", "keep", "w"], all);
    check(&tree, &["f1", "f2", "keep/", "w/sub/../../w", "none"], all);
    check(&tree, &[".claude", ".ssh", ".x"], all);
    check(&tree, &[".", "..", ".claude", ".ssh", ".x"], all);
    check(&tree, &["f1", ".claude", ".ssh", ".x"], all);
    check(&tree, &["f1", "f2", "keep"], None);
    check(&tree, &["f1", "f2", "keep", "keep", "none"], None);
    check(&tree, &["f1", "f2", "keep", ".claude", ".ssh"], None);
    // 名稱相同，但不在家目錄
    check(&tree, &["f1", "f2", "keep", "w/w"], None);
    tree.cwd = "/home/u".to_string();
    assert_eq!(tree.judge(&["f1", "./f2", "keep", "../u/w"]), all);
    // 只有一個可見項目
    let tree = Tree::empty();
    ["home/u/only", "home/u/.a", "home/u/.b"].iter().for_each(|d| tree.dir(d));
    check(&tree, &["only"], None);
    check(&tree, &["only", "none"], None);
    check(&tree, &["only", ".a", ".b"], all);
}

#[test]
fn t3_root() {
    let mut tree = Tree::new();
    tree.refuses(Kind::Root, &["/", "//", "/../", "/./", "/home/../", "../../../"]);
    assert!(tree.judge(&["-rf", "/bin", "/data", "/etc", "/home"]).is_some());
    tree.cwd = "/".to_string();
    tree.refuses(Kind::System, &["usr", "bin", "etc", "./usr"]);
    tree.refuses(Kind::HomeParent, &["home"]);
}

#[test]
fn t4_t5_system_directories() {
    let tree = Tree::empty();
    ["home/u", "System/Volumes/x", "Volumes/USB", "mnt/c", "media/u", "private/etc", "usr/bin", "etc/ssh", "var/log"].iter().for_each(|d| tree.dir(d));
    tree.link("usr/bin", "bin");
    let names = [
        "boot", "dev", "etc", "lib", "lib32", "lib64", "libx32", "media", "mnt", "nix", "opt", "root", "run", "sbin", "snap", "srv", "sys", "tmp",
        "usr", "var", "Applications", "Library", "private", "System", "Users", "Volumes",
    ];
    for name in names {
        tree.dir(name);
        tree.refuses(Kind::System, &[&format!("/{name}"), &format!("/{name}/"), &format!("/usr/../{name}"), &format!("//{name}//")]);
    }
    tree.refuses(Kind::System, &["/bin", "/bin/", "/System/Volumes", "/System/Volumes/"]);
    for name in ["data", "work", "app", "src", "build", "workspace", "Network", "cores", "lost+found", "proc", "USR", "usr2"] {
        tree.dir(name);
        tree.allows(&[&format!("/{name}"), &format!("/{name}/")]);
    }
    tree.allows(&["/usr/bin", "/usr/bin/", "/etc/ssh", "/var/log", "/mnt/c", "/media/u", "/Volumes/USB", "/System/Volumes/x"]);
    if !cfg!(target_os = "macos") {
        tree.allows(&["/private/etc"]);
    }
    // 不存在的目錄，與同名的一般檔案
    let tree = Tree::empty();
    tree.dir("home/u");
    tree.file("opt");
    tree.allows(&["/nix", "/nix/", "/usr", "/opt"]);
}

#[test]
fn t6_t7_t8_left_to_rm() {
    let mut tree = Tree::new();
    tree.allows(&["/home/u/w", "a", "sub", "./sub", ".", "..", "../..", "/home/u/.", "/usr/.", "/home/u/..", "/.", "/..", "to-home", "to-usr", "/tmp/x"]);
    tree.refuses(Kind::System, &["to-usr/"]);
    // 工作目錄在家目錄之外
    tree.dir("data/p/q");
    tree.cwd = "/data/p/q".to_string();
    tree.allows(&["/data/p/q", "/data/p", "/data", "../", "../../", "./"]);
}

#[test]
fn options_do_not_matter() {
    let mut tree = Tree::new();
    let home = "/home/u";
    let calls: [&[&str]; 14] = [
        &[home], &["-r", home], &["-f", home], &["-d", home], &["-i", home], &["-rf", "--", home], &[home, "-rf"], &["--no-preserve-root", "-r", home],
        &["-rf", "f1", home], &["-rf", home, "f1"], &["--", home], &["-", home], &["", home], &["--", "--", home],
    ];
    for args in calls {
        assert_eq!(tree.judge(args), Some(Kind::Home), "{args:?}");
    }
    let calls: [&[&str]; 6] = [&[], &["-rf"], &["--"], &["", ""], &["-rf", "--help"], &["--", "-rf"]];
    for args in calls {
        assert_eq!(tree.judge(args), None, "{args:?}");
    }
    // `--` 之後以 `-` 開頭的是檔名
    tree.link("/home/u", "home/u/w/-x");
    assert_eq!(tree.judge(&["--", "-x/"]), Some(Kind::Home));
    tree.cwd = "/none".to_string();
    assert_eq!(tree.judge(&["x", "../usr"]), None, "目前目錄不存在");
}

#[test]
fn home_can_be_a_link_or_missing() {
    let tree = Tree::new();
    tree.link("home/u", "h");
    let judged = |home: Option<&str>, target: &str| judge(&["-rf", target], home.map(OsStr::new), &tree).map(|h| h.kind);
    assert_eq!(judged(Some("/h"), "/home/u"), Some(Kind::Home));
    assert_eq!(judged(Some("/h"), "/h/"), Some(Kind::Home));
    assert_eq!(judged(Some("/h"), "/h"), None, "只刪除連結");
    assert_eq!(judged(Some("/h"), "/home"), Some(Kind::HomeParent));
    assert_eq!(judged(Some("/none"), "/home/u"), None);
    assert_eq!(judged(None, "/home/u"), None);
    assert_eq!(judged(None, "/home"), Some(Kind::System));
    assert_eq!(judged(Some("/"), "/"), Some(Kind::Root));
}

#[test]
fn the_named_target_is_reported() {
    let tree = Tree::new();
    let hit = judge(&["-rf", "f1", "/home/u//", "/usr"], Some("/home/u".as_ref()), &tree);
    assert_eq!(hit, Some(Hit { kind: Kind::Home, target: "/home/u//".into() }));
}
