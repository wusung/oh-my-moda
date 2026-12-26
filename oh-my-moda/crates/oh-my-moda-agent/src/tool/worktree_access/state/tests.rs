use super::*;

fn state(name: &str) -> WorktreeState {
    let at = |rel: &str| PathBuf::from("/r").join(rel);
    let branch = Some(name.to_string());
    WorktreeState { common_dir: at(".git"), worktree: at(name), original_dir: at(""), entry: Entry::Created, branch, base: None }
}

fn with_state(name: &str) -> Session {
    Session { state: Some(state(name)), ..Session::new() }
}

#[test]
fn each_session_has_its_own_state() {
    let home = tempfile::tempdir().unwrap();
    let dir = dir_in(home.path());
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    let mut session = Session::new();
    assert_eq!(session.bind(Some(a), Some(&dir)), None);
    session.state = Some(state("wa"));
    assert_eq!(session.save(Some(&dir)), None);

    session.bind(Some(b), Some(&dir));
    assert_eq!(session.state, None, "新會話不繼承");
    session.clear(Some(&dir));
    session.bind(Some(a), Some(&dir));
    assert_eq!(session.state, Some(state("wa")), "回到原會話");
    session.clear(Some(&dir));
    assert!(!file_in(&dir, a).exists());
}

/// 執行中以行程內的狀態為準：重新綁定同一個會話不讀檔。
#[test]
fn rebinding_the_same_session_keeps_the_state_in_memory() {
    let home = tempfile::tempdir().unwrap();
    let (dir, id) = (dir_in(home.path()), Uuid::new_v4());
    let mut session = Session::new();
    session.bind(Some(id), Some(&dir));
    session.state = Some(state("mine"));
    store(&dir, id, &state("planted")).unwrap();
    session.bind(Some(id), Some(&dir));
    assert_eq!(session.state, Some(state("mine")));
}

/// `--worktree` 在綁定會話之前進入；第一次綁定時歸給該會話，之後的會話不繼承。
#[test]
fn state_from_startup_goes_to_the_first_session() {
    let home = tempfile::tempdir().unwrap();
    let (dir, id) = (dir_in(home.path()), Uuid::new_v4());
    store(&dir, id, &state("before")).unwrap();
    let mut session = with_state("flag");
    session.bind(Some(id), Some(&dir));
    assert_eq!(load(&file_in(&dir, id)), Some(state("flag")));
    session.bind(Some(Uuid::new_v4()), Some(&dir));
    assert_eq!(session.state, None);

    let mut session = with_state("flag");
    assert_eq!(session.bind(None, Some(&dir)), None, "不保存會話時不警告");
    assert_eq!(session.state, Some(state("flag")));
    session.bind(None, Some(&dir));
    assert_eq!(session.state, None, "不保存的會話沒有自己的狀態檔");
}

/// `/clear`：來源是行程內的狀態，以新 id 另寫一份；舊檔不讀也不改。
#[test]
fn carrying_copies_the_state_in_memory_to_the_new_session() {
    let home = tempfile::tempdir().unwrap();
    let dir = dir_in(home.path());
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    let mut session = with_state("mine");
    session.bind(Some(a), Some(&dir));
    store(&dir, a, &state("planted")).unwrap();

    assert_eq!(session.carry(Some(b), Some(&dir)), None);
    assert_eq!(session.state, Some(state("mine")));
    assert_eq!(load(&file_in(&dir, b)), Some(state("mine")));
    session.clear(Some(&dir));
    assert!(!file_in(&dir, b).exists());
    assert_eq!(load(&file_in(&dir, a)), Some(state("planted")));
}

#[test]
fn carrying_writes_nothing_without_a_state_or_an_id() {
    let home = tempfile::tempdir().unwrap();
    let dir = dir_in(home.path());
    let mut session = Session::new();
    assert_eq!(session.carry(Some(Uuid::new_v4()), Some(&dir)), None);
    assert_eq!(session.state, None);

    let mut session = with_state("w");
    assert_eq!(session.carry(None, Some(&dir)), None);
    assert_eq!(session.state, Some(state("w")));
    assert!(!dir.exists());
}

#[test]
fn missing_home_only_warns() {
    let mut session = with_state("w");
    assert!(session.bind(Some(Uuid::new_v4()), None).unwrap().contains("HOME is not set"));
    assert_eq!(session.state, Some(state("w")));
}

/// D-249 之前的狀態檔沒有 `branch`、`base`，仍要能離開。
#[test]
fn files_without_the_newer_fields_are_read() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("s.json");
    let text = r#"{"common_dir":"/r/.git","worktree":"/r/w","original_dir":"/r/","entry":"created"}"#;
    fs::write(&path, text).unwrap();
    assert_eq!(load(&path), Some(WorktreeState { branch: None, ..state("w") }));
}

#[test]
fn special_files_are_not_read() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("s.json");
    let name = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
    // SAFETY: 路徑以 NUL 結尾。
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    assert_eq!(load(&path), None);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(load(&path), None);
}
