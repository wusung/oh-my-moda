use super::*;

#[test]
fn lookup_does_not_follow_links() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    std::fs::create_dir_all(base.join("a/b")).unwrap();
    std::os::unix::fs::symlink("a", base.join("link")).unwrap();
    let meta = base.join("a/b").metadata().unwrap();
    let found = lookup(&base.join("a/b")).unwrap().unwrap();
    assert_eq!((found.identity, found.is_dir), ((meta.dev(), meta.ino()), true));
    for path in ["link", "link/b", "link/none"] {
        assert_eq!(lookup(&base.join(path)).unwrap_err().kind(), ErrorKind::Interrupted, "{path}");
    }
    for path in ["none", "a/none/b"] {
        assert_eq!(lookup(&base.join(path)).unwrap(), None, "{path}");
        assert_eq!(open_real(&base.join(path)).unwrap_err().kind(), ErrorKind::Interrupted, "{path}");
    }
}

#[test]
fn mount_points_are_listed_by_id() {
    let text = b"36 35 98:0 /mnt1 /a\\040b rw,noatime master:1 - ext3 /dev/root rw\n37 36 0:5 / /c ro - tmpfs tmpfs rw\n";
    assert_eq!(mount_points(text), HashMap::from([(36, b"/a b".to_vec()), (37, b"/c".to_vec())]));
}

#[test]
fn mount_points_are_unescaped() {
    assert_eq!(unescape(br"/a\040b\134c\012"), b"/a b\\c\n");
    assert_eq!(unescape("/專案\\".as_bytes()), "/專案\\".as_bytes());
}
