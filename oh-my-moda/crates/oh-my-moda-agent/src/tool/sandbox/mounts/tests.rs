use super::*;

/// 每個掛載一行，路徑以暫存目錄為底。
fn lines(mounts: &Mounts, base: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for arg in &mounts.args {
        let text = Path::new(arg).strip_prefix(base).map_or_else(|_| arg.to_string_lossy().into_owned(), |p| p.display().to_string());
        match out.last_mut() {
            Some(line) if !text.starts_with("--") => {
                line.push(' ');
                line.push_str(&text);
            }
            _ => out.push(text),
        }
    }
    out
}

fn dirs(names: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    names.iter().for_each(|n| std::fs::create_dir_all(base.join(n)).unwrap());
    (temp, base)
}

#[test]
fn deeper_paths_come_later_and_parents_are_pinned() {
    let (_temp, base) = dirs(&["w/a/b/ro", "w/secret"]);
    std::fs::write(base.join("w/key"), "k").unwrap();
    let policy = Policy {
        writable: vec![base.join("w")],
        read_only: vec![base.join("w/a/b/ro"), base.join("elsewhere")],
        hidden: vec![base.join("w/secret"), base.join("w/key"), base.join("w/none")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(
        lines(&mounts, &base),
        [
            "--ro-bind / /",
            "--dev /dev",
            "--proc /proc",
            "--bind w w",
            "--bind w/a w/a",
            "--ro-bind /dev/null w/key",
            "--tmpfs w/secret",
            "--bind w/a/b w/a/b",
            "--ro-bind w/a/b/ro w/a/b/ro",
            "--remount-ro w/secret",
        ]
    );
    assert!(!base.join("elsewhere").exists(), "唯讀區域不需要佔位檔");
}

/// 被隱藏的範圍內，唯讀掛載不得讓內容重新出現。
#[test]
fn read_only_never_reveals_hidden_paths() {
    let (_temp, base) = dirs(&["h/ro", "h/w"]);
    let policy = Policy {
        writable: vec![base.join("h/w")],
        read_only: vec![base.join("h/ro")],
        hidden: vec![base.join("h")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(lines(&mounts, &base)[3..], ["--tmpfs h", "--bind h/w h/w", "--remount-ro h"]);
}

/// 可寫目錄位於另一個可寫目錄內時，中間的目錄不能搬走。
#[test]
fn parents_of_nested_writable_paths_are_pinned() {
    let (_temp, base) = dirs(&["w/a/b"]);
    let policy = Policy { writable: vec![base.join("w"), base.join("w/a/b")], ..Default::default() };
    assert_eq!(lines(&Mounts::build(&policy).unwrap(), &base)[3..], ["--bind w w", "--bind w/a w/a", "--bind w/a/b w/a/b"]);
}

#[test]
fn missing_paths_get_placeholders_until_dropped() {
    let (_temp, base) = dirs(&["w"]);
    let policy = Policy {
        writable: vec![base.join("w")],
        read_only: vec![base.join("w/.c/s.json"), base.join("w/.c/t.json"), base.join("w/o.json")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(lines(&mounts, &base)[4..], ["--ro-bind /dev/null w/o.json", "--ro-bind w/.c w/.c"]);
    assert!(base.join("w/.c").is_dir());
    drop(mounts);
    assert_eq!(std::fs::read_dir(base.join("w")).unwrap().count(), 0);
}

#[test]
fn symlinks_inside_writable_directories_are_recorded() {
    let (_temp, base) = dirs(&["w", "real"]);
    std::os::unix::fs::symlink("../real", base.join("w/link")).unwrap();
    let policy = Policy {
        writable: vec![base.join("w")],
        read_only: vec![base.join("real/f")],
        links: vec![(base.join("w/link"), PathBuf::from("../real")), (base.join("elsewhere"), PathBuf::from("x"))],
        ..Default::default()
    };
    assert_eq!(Mounts::build(&policy).unwrap().links, [(base.join("w/link"), Some(PathBuf::from("../real")))]);
}

/// 可寫範圍途中：已存在的目錄固定住，不存在的位置與一般檔案登記為不得是連結。
#[test]
fn paths_to_writable_roots_cannot_become_links() {
    let (_temp, base) = dirs(&["w/a/late"]);
    std::fs::write(base.join("w/file"), "").unwrap();
    let policy = Policy {
        writable: vec![base.join("w")],
        roots: vec![base.join("w"), base.join("w/a/late"), base.join("w/x/y"), base.join("w/file"), base.join("outside")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(lines(&mounts, &base)[3..], ["--bind w w", "--bind w/a w/a", "--bind w/a/late w/a/late"]);
    assert_eq!(mounts.links, ["w/x/y", "w/x", "w/file"].map(|p| (base.join(p), None)));
}

/// 其他命令在不得是連結的位置放上連結：不掛載，但照樣登記；沒有登記過的連結由呼叫端重新判斷。
#[test]
fn a_registered_position_replaced_by_a_symlink_is_only_recorded() {
    let (_temp, base) = dirs(&["w", "real"]);
    let link = base.join("w/link");
    std::os::unix::fs::symlink("../real", &link).unwrap();
    let policy = Policy { writable: vec![base.join("w")], roots: vec![link.clone()], ..Default::default() };
    assert_eq!(Mounts::build(&policy).err().unwrap().kind(), ErrorKind::Interrupted);
    let mounts = Mounts::build(&Policy { shared: vec![link.clone()], ..policy }).unwrap();
    assert_eq!(lines(&mounts, &base)[3..], ["--bind w w"]);
    assert!(mounts.links.contains(&(link, None)), "{:?}", mounts.links);
}
