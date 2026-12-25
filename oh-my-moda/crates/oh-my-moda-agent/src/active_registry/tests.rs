use super::*;

#[test]
fn pid_start_is_field_22_after_comm() {
    // comm 可含空白與括號；以最後一個 `)` 切開。
    let stat = "123 (my (weird) prog) S 1 123 123 0 -1 4194560 1 0 0 0 0 0 0 0 20 0 1 0 987654 1000 1 ";
    assert_eq!(read_pid_start(stat).unwrap(), "987654");
}

#[test]
fn malformed_stat_is_rejected() {
    assert!(read_pid_start("no parens here").is_err());
    assert!(read_pid_start("1 (x) S 1").is_err());
}

#[test]
fn newline_in_path_is_rejected_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let reg = Registration { file: dir.path().join("1"), pid_start: "1".into(), exe: PathBuf::from("/bin/x") };
    assert!(write(&reg, Path::new("/a\nb")).is_err());
    assert!(!reg.file.exists());
}
