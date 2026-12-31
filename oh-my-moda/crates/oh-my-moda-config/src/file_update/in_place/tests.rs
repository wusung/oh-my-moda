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
