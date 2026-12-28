use super::super::access::Access;
use super::super::{MAX_MENTIONS, Places};
use super::{BLOCKED, Collected, Limits, collect};
use oh_my_moda_config::settings::PermissionsSettings;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// `a.txt`、`sec.txt`、指向 `sec.txt` 的 `link`，以及空目錄 `sub`。
fn project() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "plain body").unwrap();
    fs::write(dir.path().join("sec.txt"), "hidden body").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("sec.txt"), dir.path().join("link")).unwrap();
    dir
}

/// 規則以 `//` 開頭表示絕對路徑，不受會話起始目錄影響。
fn rule(dir: &Path, name: &str) -> String {
    format!("Read(/{}/{name})", dir.display())
}

fn run(dir: &Path, permissions: &PermissionsSettings, text: &str) -> Collected {
    let places = Places { cwd: dir, home: None };
    collect(text, &places, &Access::new(permissions, &places, None), &Limits { file: 1000, total: 1000 }).unwrap()
}

#[test]
fn stops_when_the_total_is_exceeded() {
    let dir = project();
    let permissions = PermissionsSettings::default();
    let places = Places { cwd: dir.path(), home: None };
    let access = Access::new(&permissions, &places, None);
    let error = collect("@a.txt @sec.txt", &places, &access, &Limits { file: 1000, total: 1 }).unwrap_err().to_string();
    assert!(error.starts_with("Prompt is too long: the first 1 files"), "{error}");
}

#[test]
fn denied_files_are_not_read() {
    let dir = project();
    let deny = vec![rule(dir.path(), "sec.txt"), rule(dir.path(), "gone.txt")];
    let permissions = PermissionsSettings { deny, ..Default::default() };
    let found = run(dir.path(), &permissions, "@a.txt @sec.txt @./sec.txt @sub/../sec.txt @link @gone.txt @none.txt");
    assert_eq!(found.attached.len(), 1);
    assert!(found.attached[0].contains("plain body"));
    let blocked: Vec<_> = found.skipped.iter().filter(|(_, reason)| reason == BLOCKED).collect();
    // 被擋的檔案不論存在與否，原因都相同；沒有規則的 `none.txt` 是另一種原因。
    assert_eq!((blocked.len(), found.skipped.len()), (4, 5), "{found:?}");
    assert!(found.skipped[4].0.ends_with("none.txt") && found.skipped[4].1 != BLOCKED);
}

#[test]
fn ask_rules_do_not_attach() {
    let dir = project();
    let permissions = PermissionsSettings { ask: vec![rule(dir.path(), "a.txt")], ..Default::default() };
    let found = run(dir.path(), &permissions, "@a.txt");
    assert!(found.attached.is_empty() && found.skipped[0].1 == BLOCKED, "{found:?}");
}

#[test]
fn a_directory_hides_denied_names() {
    let dir = project();
    let permissions = PermissionsSettings { deny: vec![rule(dir.path(), "sec.txt")], ..Default::default() };
    let found = run(dir.path(), &permissions, "@./");
    let names: Vec<_> = found.attached[0].lines().skip(1).collect();
    assert_eq!(names, ["a.txt", "sub/"]);
}

#[test]
fn the_same_file_is_attached_once() {
    let dir = project();
    let found = run(dir.path(), &PermissionsSettings::default(), "@a.txt @sub/../a.txt @a.txt#L1");
    assert_eq!((found.attached.len(), found.skipped.len()), (2, 0));
}

#[test]
fn missing_files_count_towards_the_limit() {
    let dir = project();
    let missing: String = (0..MAX_MENTIONS).map(|n| format!("@none{n} ")).collect();
    let found = run(dir.path(), &PermissionsSettings::default(), &format!("{missing} @a.txt"));
    assert_eq!((found.attached.len(), found.skipped.len(), found.total), (0, 100, 101));
}
