use super::*;

/// D-375：原地寫入，inode 不變。
#[cfg(unix)]
#[test]
fn save_keeps_the_inode() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("n.ipynb");
    fs::write(&path, "a longer old content").unwrap();
    let inode = fs::metadata(&path).unwrap().ino();
    save(&path, "new").unwrap();
    assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
}
