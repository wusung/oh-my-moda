use super::*;

#[test]
fn parse_stat_start_reads_field_22_after_comm() {
    // comm 含空白與括號：(a b) c)；第 22 欄 starttime＝12345
    let stat = "42 (a b) c) S 1 42 42 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 12345 0 0";
    assert_eq!(parse_stat_start(stat), Some(12345));
}

#[test]
fn parse_stat_start_rejects_short_or_bad_input() {
    assert_eq!(parse_stat_start("42 (x) S 1"), None);
    assert_eq!(parse_stat_start("no parens here"), None);
}

#[test]
fn format_entry_is_two_rows_cwd_then_exe() {
    let got = format_entry(777, Path::new("/home/u/wt/x"), Path::new("/tmp/ommd-sb/ommd"));
    assert_eq!(got, b"777\t/home/u/wt/x\n777\t/tmp/ommd-sb/ommd\n");
}

#[test]
fn register_in_writes_pid_file_and_creates_dir() {
    let base = std::env::temp_dir().join(format!("ommd-active-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let dir = base.join("nested/active");
    let path = register_in(&dir, 4242, 9, Path::new("/tmp/wt"), Path::new("/tmp/ommd")).unwrap();
    assert_eq!(path, dir.join("4242"));
    assert_eq!(fs::read(&path).unwrap(), b"9\t/tmp/wt\n9\t/tmp/ommd\n");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn prune_stale_removes_dead_pid_and_keeps_live_self() {
    let base = std::env::temp_dir().join(format!("ommd-prune-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let me = std::process::id();
    let start = parse_stat_start(&fs::read_to_string("/proc/self/stat").unwrap()).unwrap();
    register_in(&base, me, start, Path::new("/tmp/live"), Path::new("/tmp/live/ommd")).unwrap();
    register_in(&base, 2_000_000_000, 5, Path::new("/tmp/dead"), Path::new("/tmp/dead/ommd")).unwrap();
    prune_stale(&base);
    assert!(base.join(me.to_string()).exists());
    assert!(!base.join("2000000000").exists());
    let _ = fs::remove_dir_all(&base);
}
