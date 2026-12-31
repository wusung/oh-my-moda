//! 建立與核對。以小腳本代替 `ommd`：它只回應安裝後的確認，不刪除任何檔案。

use super::*;
use std::os::unix::fs::symlink;
use std::process::Command;

const PROGRAM: &str = "#!/bin/sh\n[ \"$*\" = --ommd-rm-guard-check ] && echo ommd-rm-guard\n";

struct Home(tempfile::TempDir);

impl Home {
    fn new() -> Self {
        let home = Self(tempfile::tempdir().unwrap());
        home.program("ommd", PROGRAM);
        std::fs::create_dir(home.at("home")).unwrap();
        home
    }

    fn at(&self, path: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(path)
    }

    fn program(&self, name: &str, text: &str) {
        std::fs::write(self.at(name), text).unwrap();
        std::fs::set_permissions(self.at(name), Permissions::from_mode(0o755)).unwrap();
    }

    fn install(&self) -> Install {
        Install::new(File::open(self.at("ommd")).unwrap(), "1.2.3", &self.at("home")).unwrap()
    }

    fn root(&self) -> PathBuf {
        self.at("home/.ommd/rm-guard")
    }
}

fn mode(path: &Path) -> u32 {
    path.symlink_metadata().unwrap().mode() & 0o7777
}

fn age(path: &Path, days: u64) {
    let time = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
    File::open(path).unwrap().set_modified(time).unwrap();
}

#[test]
fn sessions_share_one_private_directory() {
    let home = Home::new();
    let first = home.install();
    let dir = first.ensure().unwrap().to_path_buf();
    assert!(dir.parent() == Some(&home.root()) && dir.file_name().unwrap().to_str().unwrap().starts_with("1.2.3-"), "{dir:?}");
    assert_eq!(std::fs::read_to_string(dir.join("rm")).unwrap(), PROGRAM);
    assert_eq!([&home.root(), &dir, &dir.join("rm")].map(|p| mode(p)), [0o700; 3]);
    let inode = dir.join("rm").metadata().unwrap().ino();
    assert_eq!(home.install().ensure().unwrap(), dir);
    assert_eq!(dir.join("rm").metadata().unwrap().ino(), inode, "內容相同時不重建");
    // 內容不同的 ommd 使用另一個路徑
    home.program("new", "#!/bin/sh\necho ommd-rm-guard # new\n");
    let other = Install::new(File::open(home.at("new")).unwrap(), "1.2.3", &home.at("home")).unwrap();
    assert_ne!(other.ensure().unwrap(), dir);
    assert!(first.ensure().is_ok());
}

/// AC-328-10：命令覆寫、搬走或改權限之後，下一個命令已恢復。
#[test]
fn every_change_is_repaired() {
    let home = Home::new();
    let install = home.install();
    let dir = install.ensure().unwrap().to_path_buf();
    let rm = dir.join("rm");
    let changes: [(&str, &dyn Fn()); 12] = [
        ("覆寫", &|| std::fs::write(&rm, "#!/bin/sh\n").unwrap()),
        ("同樣長度的內容", &|| std::fs::write(&rm, PROGRAM.replace("echo", "ECHO")).unwrap()),
        ("刪除", &|| std::fs::remove_file(&rm).unwrap()),
        ("搬走", &|| std::fs::rename(&rm, dir.join("moved")).unwrap()),
        ("移除執行權限", &|| std::fs::set_permissions(&rm, Permissions::from_mode(0o644)).unwrap()),
        ("換成連結", &|| { std::fs::remove_file(&rm).unwrap(); symlink(home.at("ommd"), &rm).unwrap() }),
        ("換成目錄", &|| { std::fs::remove_file(&rm).unwrap(); std::fs::create_dir_all(rm.join("x")).unwrap() }),
        ("多出的程式", &|| home.program("home/.ommd/rm-guard/ls", "")),
        ("目錄中多出的程式", &|| std::fs::write(dir.join("ls"), "").unwrap()),
        ("放寬目錄權限", &|| std::fs::set_permissions(&dir, Permissions::from_mode(0o777)).unwrap()),
        ("放寬上層權限", &|| std::fs::set_permissions(home.root(), Permissions::from_mode(0o755)).unwrap()),
        ("刪除整個目錄", &|| std::fs::remove_dir_all(home.root()).unwrap()),
    ];
    for (what, change) in changes {
        // 已核對過的狀態也要能發現改變
        std::thread::sleep(SETTLED + Duration::from_millis(50));
        assert!(install.ensure().is_ok(), "{what}");
        assert!(install.state.lock().unwrap().verified.is_some(), "{what}：沒有記下核對結果");
        change();
        assert_eq!(install.ensure().unwrap(), dir, "{what}");
        assert_eq!(std::fs::read_to_string(&rm).unwrap(), PROGRAM, "{what}");
        assert_eq!([&home.root(), &dir, &rm].map(|p| mode(p)), [0o700; 3], "{what}");
        assert_eq!(names(&dir).unwrap(), ["rm"], "{what}");
    }
}

#[test]
fn concurrent_sessions_do_not_damage_each_other() {
    let home = Home::new();
    std::thread::scope(|scope| {
        let runs: Vec<_> = (0..10).map(|_| scope.spawn(|| home.install().ensure().map(Path::to_path_buf))).collect();
        let dirs: Vec<_> = runs.into_iter().map(|run| run.join().unwrap().unwrap()).collect();
        assert!(dirs.iter().all(|dir| *dir == dirs[0]), "{dirs:?}");
    });
    let mut left = names(&home.root()).unwrap();
    left.retain(|name| name != LOCK);
    assert_eq!(left.len(), 1, "{left:?}");
}

/// AC-328-13：不建立，也不改動連結指向的目錄。
#[test]
fn unsafe_places_are_not_used() {
    let refused = |home: &Home, reason: &str| {
        let error = home.install().ensure().unwrap_err();
        assert!(error.contains(reason), "{error}");
    };
    for place in ["home/.ommd", "home/.ommd/rm-guard"] {
        let home = Home::new();
        std::fs::create_dir_all(home.at(place).parent().unwrap()).unwrap();
        std::fs::create_dir(home.at("elsewhere")).unwrap();
        symlink(home.at("elsewhere"), home.at(place)).unwrap();
        refused(&home, "is a symbolic link");
        home.install().clean_up();
        assert!(names(&home.at("elsewhere")).unwrap().is_empty());
        std::fs::remove_file(home.at(place)).unwrap();
        std::fs::write(home.at(place), "").unwrap();
        refused(&home, "is not a directory");
    }
    let home = Home::new();
    std::fs::create_dir(home.at("home/.ommd")).unwrap();
    std::fs::set_permissions(home.at("home/.ommd"), Permissions::from_mode(0o777)).unwrap();
    refused(&home, "can be written by other users");
    // 群組可寫是常見的預設（umask 002）
    std::fs::set_permissions(home.at("home/.ommd"), Permissions::from_mode(0o775)).unwrap();
    assert!(home.install().ensure().is_ok());
    let home = Home::new();
    std::fs::create_dir(home.at("a:b")).unwrap();
    assert!(Install::new(File::open(home.at("ommd")).unwrap(), "1", &home.at("a:b")).is_err());
    // 建立後不能執行
    home.program("ommd", "#!/bin/sh\necho other\n");
    refused(&home, "unexpected result");
}

/// 沒有會話使用、超過 30 天的才刪除。
#[test]
fn only_old_unused_versions_are_removed() {
    let home = Home::new();
    let install = home.install();
    install.clean_up();
    assert!(!home.at("home/.ommd").exists(), "清理時不建立目錄");
    let current = install.ensure().unwrap().to_path_buf();
    let dir = |name: &str, days: u64| {
        let dir = home.root().join(name);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("rm"), "").unwrap();
        age(&dir, days);
        dir
    };
    let (old, used, recent) = (dir("old", 31), dir("used", 31), dir("recent", 29));
    let (abandoned, building) = (dir(".new-1", 2), dir(".new-2", 0));
    age(&current, 40);
    let held = File::open(&used).unwrap();
    assert!(flock(&held, libc::LOCK_SH));
    install.clean_up();
    assert_eq!([&old, &used, &recent, &abandoned, &building, &current].map(|d| d.exists()), [false, true, true, false, true, true]);
    drop(held);
    // 鎖跟著開啟的檔案描述，fork 後子行程在 exec 前仍持有描述；
    // clean_up() 的非阻塞 flock 可能略過，需重複直到用完。
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        install.clean_up();
        if !used.exists() {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "clean_up 10 秒內未刪除 used");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[test]
fn prepend_keeps_the_rest_of_path() {
    let path = |path: &str| prepend(Path::new("/g"), path.into()).into_string().unwrap();
    assert_eq!(path("/a:/b"), "/g:/a:/b");
    assert_eq!(path("/g:/a"), "/g:/a");
    assert_eq!(path("/a:/g"), "/g:/a:/g");
    assert_eq!(path(""), "/g:");
}

/// 只留下執行時載入的部分，仍可執行；這裡以測試執行檔代替 `ommd`。
#[test]
fn trimmed_programs_still_run() {
    let source = File::open(std::env::current_exe().unwrap()).unwrap();
    let image = Image::new(&source).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("copy");
    let mut file = OpenOptions::new().write(true).create_new(true).mode(PRIVATE).open(&path).unwrap();
    image.write_to(&mut file).unwrap();
    drop(file);
    let copy = File::open(&path).unwrap();
    assert!(image.matches(&copy).unwrap());
    if cfg!(target_os = "linux") {
        assert!(copy.metadata().unwrap().len() < source.metadata().unwrap().len(), "沒有略去符號表");
    }
    let run = || Command::new(&path).args(["--list", "--exact", "none"]).output();
    let out = std::iter::repeat_with(run).take(100).find(|out| !matches!(out, Err(e) if e.raw_os_error() == Some(libc::ETXTBSY)));
    let out = out.unwrap().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
