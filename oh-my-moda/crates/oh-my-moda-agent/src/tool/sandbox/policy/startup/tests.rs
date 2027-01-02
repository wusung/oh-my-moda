use super::Mark;
use super::{protected, startup_files};
use std::path::{Path, PathBuf};

fn home() -> PathBuf {
    PathBuf::from("/home/user")
}

fn identity() -> impl FnMut(&Path) -> anyhow::Result<PathBuf> {
    |p| Ok(p.to_path_buf())
}

/// D-431：九個啟動檔字母序、各帶正確的佔位種類。
#[test]
fn startup_files_are_nine_in_alphabetical_order() {
    let files = startup_files(&home());
    assert_eq!(files.len(), 9);
    let rel: Vec<String> = files
        .iter()
        .map(|(p, _)| p.strip_prefix(&home()).unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        rel,
        vec![
            ".bash_login",
            ".bash_profile",
            ".bashrc",
            ".config/fish/config.fish",
            ".profile",
            ".zlogin",
            ".zprofile",
            ".zshenv",
            ".zshrc",
        ]
    );
    assert_eq!(files[0].1, Mark::BashLogin);
    assert_eq!(files[1].1, Mark::BashProfile);
    assert_eq!(files[2].1, Mark::GitComment);
    assert_eq!(files[3].1, Mark::GitComment);
    assert_eq!(files[8].1, Mark::GitComment);
}

/// 家目錄可寫時，九個檔都加入 protected_ro 與 marks（不論是否存在）。
#[test]
fn writable_home_protects_all_startup_files() {
    let home = home();
    let writable = [home.clone()];
    let mut resolve = identity();
    let (paths, marks, _released) = protected(Some(&home), &home, &writable, &[], &[], &mut resolve).unwrap();
    assert_eq!(paths.len(), 9);
    assert_eq!(marks.len(), 9);
    assert!(paths.iter().all(|p| p.starts_with(&home)));
    assert_eq!(marks.iter().find(|(p, _)| p.ends_with(".bash_profile")).unwrap().1, Mark::BashProfile);
    assert_eq!(marks.iter().find(|(p, _)| p.ends_with(".bashrc")).unwrap().1, Mark::GitComment);
}

/// 信任來源明列該檔，且解析後路徑位於 listed.open 內：從 protected_ro 移除，mark 仍登記。
#[test]
fn trusted_allow_write_releases_the_listed_file() {
    let home = home();
    let writable = [home.clone()];
    let trusted = ["~/.bashrc".to_string()];
    let listed_open = [home.clone()];
    let mut resolve = identity();
    let (paths, marks, _released) = protected(Some(&home), &home, &writable, &trusted, &listed_open, &mut resolve).unwrap();
    assert!(!paths.iter().any(|p| p.ends_with(".bashrc")), "明列的啟動檔應從 protected_ro 移除");
    assert!(paths.iter().any(|p| p.ends_with(".zshrc")), "未明列的啟動檔仍受保護");
    assert_eq!(marks.len(), 9, "marks 照常登記");
    assert_eq!(
        marks.iter().find(|(p, _)| p.ends_with(".bashrc")).unwrap().1,
        Mark::GitComment
    );
}

/// 只明列上層目錄 `~/` 不算明列該檔：仍受保護。
#[test]
fn trusted_directory_does_not_release_startup_file() {
    let home = home();
    let writable = [home.clone()];
    let trusted = ["~/".to_string()]; // normalize_path 後為 home，不等於 home/.bashrc
    let listed_open = [home.clone()];
    let mut resolve = identity();
    let (paths, _marks, _released) = protected(Some(&home), &home, &writable, &trusted, &listed_open, &mut resolve).unwrap();
    assert!(paths.iter().any(|p| p.ends_with(".bashrc")), "目錄涵蓋不得放行啟動檔");
}

/// 信任來源明列但 listed.open 不含該路徑（經過符號連結者）：不放行。
#[test]
fn trusted_without_listed_open_does_not_release() {
    let home = home();
    let writable = [home.clone()];
    let trusted = ["~/.bashrc".to_string()];
    let mut resolve = identity();
    let (paths, _marks, _released) = protected(Some(&home), &home, &writable, &trusted, &[], &mut resolve).unwrap();
    assert!(paths.iter().any(|p| p.ends_with(".bashrc")));
}

/// 家目錄不可寫：不保護，不佔位。
#[test]
fn unwritable_home_protects_nothing() {
    let home = home();
    let mut resolve = identity();
    let (paths, marks, _released) = protected(Some(&home), &home, &[], &[], &[], &mut resolve).unwrap();
    assert!(paths.is_empty() && marks.is_empty());
}

/// 沒有 HOME：不保護。
#[test]
fn no_home_protects_nothing() {
    let mut resolve = identity();
    let (paths, marks, _released) = protected(None, Path::new("/"), &[], &[], &[], &mut resolve).unwrap();
    assert!(paths.is_empty() && marks.is_empty());
}
