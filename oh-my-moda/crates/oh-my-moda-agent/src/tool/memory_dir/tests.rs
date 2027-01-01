use super::*;

#[test]
fn project_key_for_encodes_ascii_path() {
    assert_eq!(
        project_key_for(Path::new("/home/ubuntu/Workspace/oh-my-moda")),
        "-home-ubuntu-Workspace-oh-my-moda"
    );
}

#[test]
fn project_key_for_encodes_dots_underscores_spaces() {
    assert_eq!(
        project_key_for(Path::new("/tmp/a.b_c/d e")),
        "-tmp-a-b-c-d-e"
    );
}

#[test]
fn project_key_for_root() {
    assert_eq!(project_key_for(Path::new("/")), "-");
}

#[test]
fn project_key_for_non_ascii() {
    // `/中文/路徑`：6 個字元皆為非 ascii 英數的單一 UTF-16 代碼單元 → 6 個 `-`
    assert_eq!(project_key_for(Path::new("/中文/路徑")), "------");
}

#[test]
fn project_key_for_long_key_gets_hash() {
    // 全非英數：前 200 個 UTF-16 代碼單元都換成 `-`，再加 `-` 與 base36 尾碼。
    let long = "/".repeat(301);
    let key = project_key_for(Path::new(&long));
    assert!(key.len() > 200);
    let prefix = &key[..200];
    assert!(prefix.chars().all(|c| c == '-'), "prefix: {prefix}");
    assert_eq!(key.as_bytes()[200], b'-', "第 201 字元應為 -");
    let tail = &key[201..];
    assert!(!tail.is_empty(), "應有 base36 尾碼");
    assert!(tail.chars().all(|c| c.is_ascii_alphanumeric()), "尾碼應為 base36：{tail}");
}

#[test]
fn project_key_for_long_key_under_200_unchanged() {
    let path = "/home/ubuntu/Workspace/oh-my-moda";
    let key = project_key_for(Path::new(path));
    assert_eq!(key.len(), path.len());
    assert!(!key.contains("base36"));
}

#[test]
fn to_base36_zero() {
    assert_eq!(to_base36(0), "0");
}

#[test]
fn to_base36_known() {
    assert_eq!(to_base36(35), "z");
    assert_eq!(to_base36(36), "10");
}

#[test]
fn symlink_outside_returns_false_for_regular_file() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("regular.md");
    std::fs::File::create(&file).unwrap().write_all(b"hello").unwrap();
    assert!(!symlink_outside(&file, dir.path()));
}

#[test]
fn create_dir_700_makes_new_dir_700() {
    let dir = tempfile::tempdir().unwrap();
    let new_dir = dir.path().join("new").join("nested");
    create_dir_700(&new_dir).unwrap();
    assert!(new_dir.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&new_dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}
