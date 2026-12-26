//! 訊息與尋找真正的 `rm`；不執行任何 `rm`。實際執行見 cli 的 `tests/d256_*.rs`。

use super::*;
use std::os::unix::ffi::OsStringExt;

fn hit(kind: Kind, target: &[u8]) -> Hit {
    Hit { kind, target: OsString::from_vec(target.to_vec()) }
}

#[test]
fn messages_name_the_target_and_the_reason() {
    for (kind, what) in [
        (Kind::Root, "the root directory"),
        (Kind::Home, "the home directory"),
        (Kind::HomeParent, "a parent of the home directory"),
        (Kind::HomeContents, "all visible or all hidden items in the home directory"),
        (Kind::System, "a system directory"),
    ] {
        let text = message(&hit(kind, b"/x y"));
        assert!(text.starts_with(&format!("rm: refused by ommd: this would delete {what}: '/x y'\n")), "{text}");
        for part in ["Only this rm was refused", "deleted nothing", "Do not delete it another way", "full path", "tell the user"] {
            assert!(text.contains(part), "{part}：{text}");
        }
    }
}

#[test]
fn targets_are_escaped_and_cut() {
    let text = message(&hit(Kind::Home, "/a\n\x1b[2K\u{202e}中文/../'b'\u{200b}".as_bytes()));
    assert_eq!(text.lines().count(), 3, "{text}");
    assert!(text.contains(r"'/a\n\u{1b}[2K\u{202e}中文/../'b'\u{200b}'"), "{text}");
    assert!(message(&hit(Kind::Home, b"/a\xff")).contains("/a\u{fffd}"));
    assert_eq!(shown("x".repeat(SHOWN).as_ref()).chars().count(), SHOWN);
    let long = shown("/".repeat(5000).as_ref());
    assert!(long.chars().count() == SHOWN + 1 && long.ends_with('…'));
}

#[test]
fn the_next_rm_comes_after_the_guard() {
    let base = tempfile::tempdir().unwrap();
    let dir = |name: &str| {
        let dir = base.path().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("rm"), "").unwrap();
        dir
    };
    let (guard, other, bin) = (dir("guard"), dir("other"), dir("bin"));
    let own = guard.join("rm");
    let list = |dirs: &[&Path]| {
        let path = std::env::join_paths(dirs).unwrap();
        candidates(Some(&path), Some(&own))
    };
    let system = [PathBuf::from("/usr/bin/rm"), PathBuf::from("/bin/rm")];
    let expect = |dirs: &[&Path]| dirs.iter().map(|d| d.join("rm")).chain(system.clone()).collect::<Vec<_>>();
    assert_eq!(list(&[&guard, &other, &bin]), expect(&[&other, &bin]));
    // 前面的目錄不再尋找，重複出現時從最後一次之後開始
    assert_eq!(list(&[&other, &guard, &bin]), expect(&[&bin]));
    assert_eq!(list(&[&guard, &other, &guard, &bin]), expect(&[&bin]));
    // 不在 `PATH` 中：以完整路徑執行
    assert_eq!(list(&[&other, &bin]), expect(&[&other, &bin]));
    assert_eq!(list(&[&guard]), system);
    assert_eq!(candidates(None, Some(&own)), system);
    // 空的一段是目前目錄
    assert_eq!(candidates(Some(OsStr::new(&format!("{}:", guard.display()))), Some(&own))[0], Path::new("./rm"));
}

/// 兩個攔截程式依序各檢查一次：後面的不會再執行前面的。
#[test]
fn two_guards_do_not_run_each_other() {
    let path = OsStr::new("/h1/.ommd/rm-guard/a:/h2/.ommd/rm-guard/b:/usr/bin");
    let next = |own: &str| candidates(Some(path), Some(Path::new(own)))[0].clone();
    assert_eq!(next("/h1/.ommd/rm-guard/a/rm"), Path::new("/h2/.ommd/rm-guard/b/rm"));
    assert_eq!(next("/h2/.ommd/rm-guard/b/rm"), Path::new("/usr/bin/rm"));
}

#[test]
fn home_comes_from_the_program_path() {
    let home = |path: &str| location::home_of(Path::new(path)).map(Path::to_path_buf);
    assert_eq!(home("/home/u/.ommd/rm-guard/1.0-ab/rm"), Some("/home/u".into()));
    assert_eq!(home("/.ommd/rm-guard/x/rm"), Some("/".into()));
    for path in ["/home/u/.ommd/rm-guard/rm", "/usr/bin/rm", "rm", "/home/u/.ommd/rm-guard/x/ommd", "/home/u/.ommd/other/x/rm"] {
        assert_eq!(home(path), None, "{path}");
    }
}
