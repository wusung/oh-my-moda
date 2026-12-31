use super::*;
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use tempfile::TempDir;

const AGENT_FILE: &str = "agent-00000000-0000-4000-8000-000000000000.jsonl";

const ID: &str = "s1";

fn save(results: &ToolResults) -> io::Result<PathBuf> {
    results.save("bash", |f| f.write_all(b"\xffdata"))
}

fn setup() -> (TempDir, ToolResults) {
    let tmp = tempfile::tempdir().unwrap();
    let results = ToolResults::for_session(&tmp.path().join("sessions"), ID);
    (tmp, results)
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn saved_files_are_private_and_unique() {
    let (tmp, results) = setup();
    let (a, b) = (save(&results).unwrap(), save(&results).unwrap());
    assert_ne!(a, b);
    assert_eq!(a.parent().unwrap(), tmp.path().join("sessions/s1/tool-results"));
    assert_eq!(fs::read(&a).unwrap(), b"\xffdata");
    let dir = a.parent().unwrap();
    assert_eq!((mode(&a), mode(dir), mode(dir.parent().unwrap())), (0o600, 0o700, 0o700));
    // 既有目錄過寬時收緊。
    fs::set_permissions(dir, fs::Permissions::from_mode(0o755)).unwrap();
    save(&results).unwrap();
    assert_eq!(mode(dir), 0o700);
}

#[test]
fn failed_write_leaves_no_file() {
    let (_tmp, results) = setup();
    let path = save(&results).unwrap();
    assert!(results.save("bash", |f| f.write_all(b"x").and(Err(io::Error::other("full")))).is_err());
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn never_writes_through_links() {
    for link in ["sessions/s1", "sessions/s1/tool-results"] {
        let (tmp, results) = setup();
        let (link, out) = (tmp.path().join(link), tmp.path().join("out"));
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        fs::create_dir(&out).unwrap();
        symlink(&out, &link).unwrap();
        assert!(save(&results).is_err());
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);
    }
}

#[test]
fn only_own_regular_files_are_contained() {
    let (tmp, results) = setup();
    let path = save(&results).unwrap();
    let dir = path.parent().unwrap();
    let other = ToolResults::for_session(&tmp.path().join("sessions"), "s2");
    let theirs = save(&other).unwrap();
    fs::write(tmp.path().join("secret"), "x").unwrap();
    symlink(tmp.path().join("secret"), dir.join("link")).unwrap();
    symlink(&path, tmp.path().join("in")).unwrap();
    let cwd = tmp.path();
    assert!(results.contains_file(&path, cwd));
    assert!(results.contains_file(Path::new("in"), cwd), "從外部連入自己的存檔");
    let dotdot = dir.join("../../s2/tool-results").join(theirs.file_name().unwrap());
    for outside in [theirs.clone(), dotdot, dir.join("link"), dir.to_path_buf(), dir.join("missing")] {
        assert!(!results.contains_file(&outside, cwd), "{}", outside.display());
    }
}

/// 自己的目錄被換成連到別處的連結：不豁免。
#[test]
fn replaced_directories_are_not_contained() {
    for replaced in ["s1", "s1/tool-results"] {
        let (tmp, results) = setup();
        let path = save(&results).unwrap();
        let sessions = tmp.path().join("sessions");
        fs::rename(sessions.join(replaced), tmp.path().join("moved")).unwrap();
        symlink(tmp.path().join("moved"), sessions.join(replaced)).unwrap();
        assert!(path.is_file() && !results.contains_file(&path, tmp.path()), "{replaced}");
    }
}

#[test]
fn private_results_are_removed_on_drop() {
    let results = ToolResults::private();
    let path = save(&results).unwrap();
    let dir = results.session_dir();
    assert!(path.starts_with(&dir) && mode(&dir) == 0o700);
    drop(results);
    assert!(!dir.exists());
}

#[test]
fn removal_keeps_unknown_content() {
    let (tmp, results) = setup();
    let sessions = tmp.path().join("sessions");
    let path = save(&results).unwrap();
    assert!(remove_session_results(&sessions, ID).unwrap());
    assert!(!sessions.join(ID).exists());
    assert!(!remove_session_results(&sessions, ID).unwrap());

    save(&results).unwrap();
    let dir = path.parent().unwrap();
    fs::write(tmp.path().join("secret"), "x").unwrap();
    let link = dir.join(path.file_name().unwrap());
    symlink(tmp.path().join("secret"), &link).unwrap();
    for unknown in ["notes.txt", "bash-1.txt", "../mine.txt"] {
        fs::write(dir.join(unknown), "x").unwrap();
    }
    assert!(remove_session_results(&sessions, ID).unwrap());
    let mut left: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    let mut expected = vec![link.file_name().unwrap().to_str().unwrap(), "notes.txt", "bash-1.txt"];
    expected.sort();
    assert_eq!(left, expected);
    assert!(tmp.path().join("secret").exists() && sessions.join("s1/mine.txt").exists());
}

#[test]
fn removal_does_not_leave_the_sessions_directory() {
    let (tmp, results) = setup();
    let path = save(&results).unwrap();
    let sessions = tmp.path().join("sessions");
    for id in ["", ".", "..", "../sessions/s1", "s1/", "s1/."] {
        assert!(!remove_session_results(&sessions, id).unwrap(), "{id:?}");
    }
    symlink(sessions.join(ID), sessions.join("s2")).unwrap();
    assert!(!remove_session_results(&sessions, "s2").unwrap());
    assert!(path.exists());
}

/// 只有 `subagents` 有資料：刪除 subagents 檔與目錄，`<id>` 空了也移除。
#[test]
fn removal_removes_subagents_only() {
    let (tmp, results) = setup();
    let sessions = tmp.path().join("sessions");
    let subagents = sessions.join(ID).join(SUBAGENTS_DIR_NAME);
    fs::create_dir_all(&subagents).unwrap();
    fs::write(subagents.join(AGENT_FILE), "x").unwrap();
    assert!(remove_session_results(&sessions, ID).unwrap());
    assert!(!subagents.exists());
    assert!(!sessions.join(ID).exists());
}

/// 兩個目錄都有資料：兩者都清，`<id>` 空了也移除。
#[test]
fn removal_removes_both_dirs() {
    let (tmp, results) = setup();
    let sessions = tmp.path().join("sessions");
    let id_dir = sessions.join(ID);
    let path = save(&results).unwrap();
    let subagents = id_dir.join(SUBAGENTS_DIR_NAME);
    fs::create_dir_all(&subagents).unwrap();
    fs::write(subagents.join(AGENT_FILE), "x").unwrap();
    assert!(remove_session_results(&sessions, ID).unwrap());
    assert!(!path.exists());
    assert!(!subagents.exists());
    assert!(!id_dir.exists());
}

/// `subagents` 內有他人檔與自己檔：自己檔刪，他人檔保留，目錄不空所以不移除；`tool-results` 仍清掉。
#[test]
fn removal_keeps_unknown_in_subagents() {
    let (tmp, results) = setup();
    let sessions = tmp.path().join("sessions");
    let id_dir = sessions.join(ID);
    let path = save(&results).unwrap();
    let subagents = id_dir.join(SUBAGENTS_DIR_NAME);
    fs::create_dir_all(&subagents).unwrap();
    fs::write(subagents.join("notes.jsonl"), "mine").unwrap();
    fs::write(subagents.join(AGENT_FILE), "x").unwrap();
    assert!(remove_session_results(&sessions, ID).unwrap());
    assert!(!path.exists());
    assert!(subagents.join("notes.jsonl").exists());
    assert!(!subagents.join(AGENT_FILE).exists());
    // subagents 目錄因 notes.jsonl 而不空，不移除；但 <id> 空了（tool-results 已空、subagents 不空）→ 不移除 <id>
    assert!(id_dir.exists());
}

/// `subagents` 是符號連結：不進入，也不刪除。
#[test]
fn removal_skips_subagents_symlink() {
    let (tmp, results) = setup();
    let sessions = tmp.path().join("sessions");
    let id_dir = sessions.join(ID);
    let path = save(&results).unwrap();
    let target = tmp.path().join("target");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join(AGENT_FILE), "x").unwrap();
    symlink(&target, id_dir.join(SUBAGENTS_DIR_NAME)).unwrap();
    assert!(remove_session_results(&sessions, ID).unwrap());
    assert!(!path.exists());
    assert_eq!(fs::read(target.join(AGENT_FILE)).unwrap(), b"x");
}
