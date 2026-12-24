use super::*;

#[test]
fn identity_does_not_follow_links() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    std::fs::create_dir_all(base.join("a/b")).unwrap();
    std::os::unix::fs::symlink("a", base.join("link")).unwrap();
    let meta = base.join("a/b").metadata().unwrap();
    assert_eq!(identity(&base.join("a/b")).unwrap(), (meta.dev(), meta.ino()));
    for path in ["link", "link/b", "none", "a/none/b"] {
        assert_eq!(identity(&base.join(path)).unwrap_err().kind(), ErrorKind::Interrupted, "{path}");
    }
}

#[test]
fn mount_points_are_unescaped() {
    assert_eq!(unescape(br"/a\040b\134c\012"), b"/a b\\c\n");
    assert_eq!(unescape("/專案\\".as_bytes()), "/專案\\".as_bytes());
}
