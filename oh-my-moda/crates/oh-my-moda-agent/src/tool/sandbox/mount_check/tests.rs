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

/// 兩種取得掛載編號的方法都與核心在 `fdinfo` 回報的相同（D-187）。
#[test]
fn mount_ids_match_the_kernel() {
    let temp = tempfile::tempdir().unwrap();
    for path in [Path::new("/"), Path::new("/dev/null"), temp.path()] {
        let file = open_real(&path.canonicalize().unwrap()).unwrap();
        let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", file.as_raw_fd())).unwrap();
        let expected: u64 = info.lines().find_map(|line| line.strip_prefix("mnt_id:")?.trim().parse().ok()).unwrap();
        if let Some(id) = mount_by_statx(&file).unwrap() {
            assert_eq!(id, expected, "{}", path.display());
        }
        match mount_by_handle(&file) {
            Ok(id) => assert_eq!(id, expected, "{}", path.display()),
            Err(e) => assert_eq!(e.raw_os_error(), Some(libc::EOPNOTSUPP), "{}", path.display()),
        }
    }
}

/// D-257：已結束的子行程，pidfd 可讀，has_exited 應回 true。
#[test]
fn has_exited_true_for_finished_process() {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let pid = child.id() as i64;
    let pidfd = open_pidfd(pid).unwrap().unwrap();
    child.wait().unwrap();
    assert!(has_exited(pidfd.as_raw_fd(), 100), "已結束的行程 pidfd 應可讀");
}

/// D-257：正在運行的子行程，短 timeout 內 has_exited 應回 false。
#[test]
fn has_exited_false_for_running_process_short_timeout() {
    let mut child = std::process::Command::new("sleep").arg("10").spawn().unwrap();
    let pid = child.id() as i64;
    let pidfd = open_pidfd(pid).unwrap().unwrap();
    assert!(!has_exited(pidfd.as_raw_fd(), 50), "運行中的行程短 timeout 內不應視為已結束");
    child.kill().unwrap();
    child.wait().unwrap();
}
