use super::*;

fn chosen(path: Option<&Path>) -> Chosen {
    Chosen { path: path.map(Path::to_path_buf), warning: None }
}

#[test]
fn system_file_wins_and_env_is_reported_as_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let (system, other) = (dir.path().join("managed-settings.json"), dir.path().join("mine.json"));
    // 內容損毀也算存在：回傳系統檔，交給讀取端 fail-closed。
    for content in ["{}", "{bad", ""] {
        std::fs::write(&system, content).unwrap();
        let got = choose(&system, Some(other.clone()));
        assert_eq!(got.path.as_deref(), Some(system.as_path()), "{content:?}");
        let warning = got.warning.expect("應警告");
        assert!(warning.contains(ENV_VAR) && warning.contains(&system.display().to_string()), "{warning}");
    }
    assert_eq!(choose(&system, None), chosen(Some(&system)));
    assert_eq!(choose(&system, Some(system.clone())), chosen(Some(&system)), "指向同一檔不必警告");
}

#[test]
fn env_used_only_when_system_file_absent() {
    let dir = tempfile::tempdir().unwrap();
    let (system, other) = (dir.path().join("etc/managed-settings.json"), dir.path().join("mine.json"));
    assert_eq!(choose(&system, Some(other.clone())), chosen(Some(&other)));
    assert_eq!(choose(&system, None), chosen(None));
}

/// `Path::exists()` 對斷掉的符號連結回 false；不得因此改用環境變數。
#[cfg(unix)]
#[test]
fn dangling_symlink_counts_as_present() {
    let dir = tempfile::tempdir().unwrap();
    let system = dir.path().join("managed-settings.json");
    std::os::unix::fs::symlink(dir.path().join("gone"), &system).unwrap();
    assert!(!is_absent(&system));
    assert_eq!(choose(&system, Some(dir.path().join("mine.json"))).path, Some(system));
}
