use super::*;
use std::io::Cursor;

/// 記憶體中的檔案；`fail_after` 為 `Some(n)` 時，下一次寫入只寫 n 個位元組就失敗一次。
struct Faulty {
    data: Cursor<Vec<u8>>,
    fail_after: Option<usize>,
    writes: Vec<Vec<u8>>,
}

impl Write for Faulty {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if let Some(n) = self.fail_after.take() {
            self.data.write_all(&buf[..n])?;
            return Err(io::Error::other("injected"));
        }
        self.writes.push(buf.to_vec());
        self.data.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for Faulty {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.data.seek(pos)
    }
}

impl Content for Faulty {
    fn truncate(&mut self, len: u64) -> io::Result<()> {
        self.data.get_mut().resize(len as usize, 0);
        Ok(())
    }
}

fn faulty(data: &[u8], fail_after: Option<usize>) -> Faulty {
    Faulty { data: Cursor::new(data.to_vec()), fail_after, writes: Vec::new() }
}

#[test]
fn a_failed_write_restores_the_old_content() {
    for (old, new) in [(&b"{\"old\":1}"[..], &b"{\"new\":\"longer\"}"[..]), (b"{\"old\":\"longer\"}", b"{}")] {
        let mut file = faulty(old, Some(2));
        assert!(replace_content(&mut file, old, new).is_err());
        assert_eq!(file.data.get_ref(), old);
    }
}

#[test]
fn shorter_content_is_padded_in_one_write() {
    let mut file = faulty(b"{\"a\":12345}", None);
    replace_content(&mut file, b"{\"a\":12345}", b"{}").unwrap();
    assert_eq!(file.writes, vec![b"{}\n\n\n\n\n\n\n\n\n".to_vec()]);
    assert_eq!(file.data.get_ref(), b"{}");
}

#[test]
fn a_missing_file_is_left_to_the_caller() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!overwrite(&dir.path().join("none"), b"{}", None).unwrap());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn keeps_the_inode_mode_and_link() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "old content").unwrap();
    fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();
    let link = dir.path().join("link");
    symlink(&file, &link).unwrap();
    let inode = fs::metadata(&file).unwrap().ino();

    for (path, new) in [(&file, "new"), (&link, "a much longer new content")] {
        assert!(overwrite(path, new.as_bytes(), None).unwrap());
        assert_eq!(fs::read_to_string(&file).unwrap(), new);
        let meta = fs::metadata(&file).unwrap();
        assert_eq!((meta.ino(), meta.permissions().mode() & 0o777), (inode, 0o644));
    }
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert!(overwrite(&file, b"", mode(0o600)).unwrap());
    assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
}

#[cfg(unix)]
#[test]
fn refuses_what_is_not_a_regular_file() {
    let dir = tempfile::tempdir().unwrap();
    assert!(overwrite(dir.path(), b"{}", None).is_err());
}

#[test]
fn another_writer_holding_the_file_is_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "old").unwrap();
    let held = File::open(&file).unwrap();
    held.lock().unwrap();
    let error = overwrite_within(&file, b"new", None, Duration::from_millis(50)).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::TimedOut);
    assert_eq!(fs::read(&file).unwrap(), b"old");
    drop(held);
    assert!(overwrite(&file, b"new", None).unwrap());
}

/// 沙箱佔位在命令執行期間持有共享鎖：寫入照常進行。
#[cfg(target_os = "linux")]
#[test]
fn d375_a_placeholder_holder_does_not_block_writing() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "{}").unwrap();
    let inode = fs::metadata(&file).unwrap().ino();
    let held = File::open(&file).unwrap();
    held.lock_shared().unwrap();
    assert!(overwrite_within(&file, b"new", None, Duration::from_secs(1)).unwrap());
    assert_eq!((fs::read(&file).unwrap(), fs::metadata(&file).unwrap().ino()), (b"new".to_vec(), inode));
}

/// 另一個寫入者持有整個檔案的記錄鎖：等到逾時，不寫入。
#[cfg(target_os = "linux")]
#[test]
fn d375_another_writers_record_lock_is_waited_for() {
    use std::os::fd::AsRawFd;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "old").unwrap();
    let held = OpenOptions::new().read(true).write(true).open(&file).unwrap();
    // SAFETY: 全零是合法的 `flock`；fd 在呼叫期間有效。
    let mut record: libc::flock = unsafe { std::mem::zeroed() };
    record.l_type = libc::F_WRLCK as _;
    assert_eq!(unsafe { libc::fcntl(held.as_raw_fd(), libc::F_OFD_SETLK, &record) }, 0);
    let error = overwrite_within(&file, b"new", None, Duration::from_millis(50)).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::TimedOut);
    assert_eq!(fs::read(&file).unwrap(), b"old");
    drop(held);
    assert!(overwrite(&file, b"new", None).unwrap());
}

#[test]
fn d375_concurrent_writers_leave_one_whole_content() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "old").unwrap();
    let contents: Vec<Vec<u8>> = (0..8u8).map(|n| vec![b'a' + n; 4096 * (usize::from(n) + 1)]).collect();
    std::thread::scope(|scope| {
        for content in &contents {
            scope.spawn(|| (0..20).for_each(|_| assert!(overwrite(&file, content, None).unwrap())));
        }
    });
    assert!(contents.contains(&fs::read(&file).unwrap()));
}

/// 等鎖期間檔案被刪除：回 `false`，不寫到已刪除的檔。
#[cfg(unix)]
#[test]
fn d375_a_file_removed_while_waiting_is_not_written() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "old").unwrap();
    let mut held = File::open(&file).unwrap();
    held.lock().unwrap();
    let written = std::thread::scope(|scope| {
        let writer = scope.spawn(|| overwrite(&file, b"new", None));
        std::thread::sleep(Duration::from_millis(200));
        fs::remove_file(&file).unwrap();
        held.unlock().unwrap();
        writer.join().unwrap()
    });
    assert!(!written.unwrap());
    let mut left = String::new();
    held.read_to_string(&mut left).unwrap();
    assert_eq!(left, "old");
    assert!(!file.exists());
}
