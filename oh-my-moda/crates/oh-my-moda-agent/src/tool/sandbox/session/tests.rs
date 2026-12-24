use super::*;
use std::fs::{create_dir, remove_file, rename};
use std::os::unix::fs::symlink;

fn dirs(names: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    names.iter().for_each(|n| std::fs::create_dir_all(base.join(n)).unwrap());
    (temp, base)
}

#[test]
fn writable_paths_are_resolved_once() {
    let (_temp, base) = dirs(&["w/a/b", "real", "other/b"]);
    symlink("../real", base.join("w/link")).unwrap();
    let session = Session::new();
    let paths = ["w", "w/link", "w/new", "w/a/b"].map(|p| base.join(p));
    let writable = || session.writable(&paths, &Expected::default(), &base, false);
    assert_eq!(writable(), ["w", "real", "w/a/b"].map(|p| base.join(p)));

    remove_file(base.join("w/link")).unwrap();
    symlink("../other", base.join("w/link")).unwrap();
    symlink("../other", base.join("w/new")).unwrap();
    rename(base.join("w/a"), base.join("w/z")).unwrap();
    symlink("../other", base.join("w/a")).unwrap();
    assert_eq!(writable(), ["w", "real"].map(|p| base.join(p)));

    remove_file(base.join("w/a")).unwrap();
    rename(base.join("w/z"), base.join("w/a")).unwrap();
    assert_eq!(writable(), ["w", "real", "w/a/b"].map(|p| base.join(p)), "恢復後仍可寫");
}

/// 會話中才出現的路徑：命令改得到的連結不跟隨；設定剛載入時照常解析。
#[test]
fn late_paths_do_not_follow_links_a_command_could_plant() {
    let (_temp, base) = dirs(&["w", "real", "plain"]);
    let session = Session::new();
    session.writable(&[base.join("w")], &Expected::default(), &base, false);
    for link in ["w/planted", "w/configured", "outside"] {
        symlink(base.join("real"), base.join(link)).unwrap();
    }
    let writable = |path: &str, loading| session.writable(&[base.join(path)], &Expected::default(), &base, loading);
    assert!(writable("w/planted", false).is_empty() && writable("w/planted", true).is_empty());
    assert_eq!(writable("w/configured", true), [base.join("real")]);
    assert_eq!(writable("outside", false), [base.join("real")]);
    assert_eq!(writable("plain", false), [base.join("plain")]);
    assert!(writable("missing", true).is_empty());
    create_dir(base.join("missing")).unwrap();
    assert!(writable("missing", false).is_empty(), "開始時不存在的不加入");
}

#[test]
fn denied_positions_accumulate_per_entry() {
    let session = Session::new();
    let path = PathBuf::from;
    session.denied("a", path("/1"));
    assert_eq!(session.denied("a", path("/2")), [path("/1"), path("/2")]);
    assert_eq!(session.denied("a", path("/1")), [path("/1"), path("/2")]);
    assert_eq!(session.denied("b", path("/3")), [path("/3")]);
}
