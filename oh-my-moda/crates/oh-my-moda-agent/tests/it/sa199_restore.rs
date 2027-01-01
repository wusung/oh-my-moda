//! SA-199（REQ-199）：還原檔案與對話。只在暫存目錄內寫入、刪除。

use oh_my_moda_agent::checkpoint::{Checkpoints, MAX_FILE, Restored, Skip, copy_to};
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder, read_active_history};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use uuid::Uuid;

struct Dirs {
    _base: tempfile::TempDir,
    root: PathBuf,
}

impl Dirs {
    fn new() -> Self {
        let base = tempfile::tempdir().unwrap();
        let root = base.path().canonicalize().unwrap();
        fs::create_dir_all(root.join("work/sub")).unwrap();
        fs::create_dir_all(root.join("elsewhere")).unwrap();
        Self { _base: base, root }
    }

    fn at(&self, rel: &str) -> PathBuf {
        let path = self.root.join(rel);
        assert!(path.starts_with(&self.root) && !rel.contains(".."));
        path
    }

    fn file(&self, rel: &str, text: &str) -> PathBuf {
        let path = self.at(rel);
        fs::write(&path, text).unwrap();
        path
    }

    /// 開一個檢查點，追蹤 `paths`，回傳它的 id。
    fn tracked(&self, paths: &[&Path]) -> (Checkpoints, Uuid) {
        let mut points = Checkpoints::open(self.at("sessions/s1/checkpoints"));
        let id = Uuid::new_v4();
        points.begin(id).unwrap();
        for path in paths {
            points.before_edit(path).unwrap();
        }
        (points, id)
    }
}

fn restore(points: &Checkpoints, id: Uuid) -> Restored {
    points.restore(&points.plan(id).unwrap()).unwrap()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// T2、T3、T29：內容與權限回到當時；當時不存在的刪除；被刪掉的（含上層目錄）重建。
#[test]
fn files_return_to_the_checkpoint() {
    let dirs = Dirs::new();
    let (edited, new, gone, perm) =
        (dirs.file("work/edited", "before"), dirs.at("work/new"), dirs.file("work/sub/gone", "kept"), dirs.file("work/perm", "same"));
    set_mode(&edited, 0o640);
    set_mode(&perm, 0o755);
    let (points, id) = dirs.tracked(&[&edited, &new, &gone, &perm]);
    fs::write(&edited, "after").unwrap();
    set_mode(&edited, 0o600);
    fs::write(&new, "created").unwrap();
    fs::remove_dir_all(dirs.at("work/sub")).unwrap();
    set_mode(&perm, 0o600);
    assert_eq!(points.changed_between(id).unwrap().len(), 4);
    let done = restore(&points, id);
    assert_eq!((done.written, done.skipped.len(), done.failed.len()), (4, 0, 0), "{done:?}");
    assert_eq!((read(&edited), mode(&edited)), ("before".into(), 0o640));
    assert!(!new.exists());
    assert_eq!((read(&gone), mode(&perm)), ("kept".into(), 0o755));
    assert!(points.plan(id).unwrap().changes.is_empty(), "還原後沒有差異");
}

/// 較早的檢查點：之後才第一次編輯的檔案回到第一版。T14：沒有追蹤的檔案不動。
#[test]
fn later_tracked_files_use_their_first_version_and_others_stay() {
    let dirs = Dirs::new();
    let (late, shell) = (dirs.file("work/late", "original"), dirs.file("work/shell", "one"));
    let (mut points, id) = dirs.tracked(&[]);
    points.begin(Uuid::new_v4()).unwrap();
    points.before_edit(&late).unwrap();
    fs::write(&late, "changed").unwrap();
    fs::write(&shell, "two").unwrap();
    restore(&points, id);
    assert_eq!((read(&late), read(&shell)), ("original".into(), "two".into()));
}

/// T12、T13：目標或上層目錄換成連結、硬連結 → 略過並列出；其他檔案照常還原。
#[test]
fn links_are_never_written_through() {
    let dirs = Dirs::new();
    let (link, hard, inside, plain) = (
        dirs.file("work/link", "a"),
        dirs.file("work/hard", "b"),
        dirs.file("work/sub/inside", "c"),
        dirs.file("work/plain", "d"),
    );
    let (points, id) = dirs.tracked(&[&link, &hard, &inside, &plain]);
    let target = dirs.file("elsewhere/target", "victim");
    let other = dirs.file("elsewhere/inside", "victim");
    fs::remove_file(&link).unwrap();
    symlink(&target, &link).unwrap();
    fs::write(&hard, "changed").unwrap();
    fs::hard_link(&hard, dirs.at("elsewhere/hard")).unwrap();
    fs::remove_dir_all(dirs.at("work/sub")).unwrap();
    symlink(dirs.at("elsewhere"), dirs.at("work/sub")).unwrap();
    fs::write(&plain, "changed").unwrap();
    let done = restore(&points, id);
    assert_eq!(done.written, 1, "{done:?}");
    assert_eq!(done.skipped.len(), 3, "{done:?}");
    assert!(done.skipped.contains(&(hard.clone(), Skip::HardLink)) && done.skipped.contains(&(inside, Skip::Symlink)));
    assert_eq!((read(&target), read(&other), read(&hard), read(&plain)), ("victim".into(), "victim".into(), "changed".into(), "d".into()));
}

/// T30：檢查之後才換掉上層目錄，寫入仍落在原本的目錄。
#[test]
fn a_parent_swapped_after_the_check_does_not_redirect_the_write() {
    for swap in [true, false] {
        let dirs = Dirs::new();
        let file = dirs.file("work/sub/f", "before");
        let (points, id) = dirs.tracked(&[&file]);
        fs::write(&file, "after").unwrap();
        let plan = points.plan(id).unwrap();
        points
            .restore_with(&plan, |_| {
                if swap {
                    fs::rename(dirs.at("work/sub"), dirs.at("work/moved")).unwrap();
                    symlink(dirs.at("elsewhere"), dirs.at("work/sub")).unwrap();
                }
            })
            .unwrap();
        assert!(!dirs.at("elsewhere/f").exists(), "swap={swap}");
        assert_eq!(read(&dirs.at(if swap { "work/moved/f" } else { "work/sub/f" })), "before");
    }
}

/// T28：之後改成唯讀的檔案與唯讀目錄內的檔案不還原。
#[test]
fn read_only_files_are_left_alone() {
    // root 不受權限位元限制。
    if unsafe { libc::getuid() } == 0 {
        return;
    }
    let dirs = Dirs::new();
    let (locked, inside, plain) = (dirs.file("work/locked", "a"), dirs.file("work/sub/inside", "b"), dirs.file("work/plain", "c"));
    let (points, id) = dirs.tracked(&[&locked, &inside, &plain]);
    for file in [&locked, &inside, &plain] {
        fs::write(file, "changed").unwrap();
    }
    set_mode(&locked, 0o444);
    set_mode(&dirs.at("work/sub"), 0o555);
    let done = restore(&points, id);
    set_mode(&dirs.at("work/sub"), 0o755);
    assert_eq!((done.written, done.failed.len()), (1, 2), "{done:?}");
    assert_eq!((read(&locked), read(&inside), read(&plain)), ("changed".into(), "changed".into(), "c".into()));
}

/// T15：少一份快照 → 全部不還原。T32：`copy_to` 之後不依賴原目錄。
#[test]
fn a_missing_backup_restores_nothing_and_copies_are_independent() {
    let dirs = Dirs::new();
    let (a, b) = (dirs.file("work/a", "one"), dirs.file("work/b", "two"));
    let (points, id) = dirs.tracked(&[&a, &b]);
    fs::write(&a, "changed").unwrap();
    fs::write(&b, "changed").unwrap();
    copy_to(&dirs.at("sessions/s1/checkpoints"), &dirs.at("sessions/s2/checkpoints")).unwrap();
    let store = dirs.at("sessions/s1/checkpoints");
    let blob = fs::read_dir(&store).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().len() == 64).unwrap();
    fs::remove_file(blob).unwrap();
    let error = points.restore(&points.plan(id).unwrap()).unwrap_err();
    assert_eq!(error.missing, 1);
    assert_eq!((read(&a), read(&b)), ("changed".into(), "changed".into()));
    let copy = Checkpoints::open(dirs.at("sessions/s2/checkpoints"));
    assert_eq!(restore(&copy, id).written, 2);
    assert_eq!((read(&a), read(&b)), ("one".into(), "two".into()));
}

/// T21：超過上限的檔案列為略過，其他照常。
#[test]
fn large_files_are_reported_as_skipped() {
    let dirs = Dirs::new();
    let (large, small) = (dirs.file("work/large", ""), dirs.file("work/small", "one"));
    fs::File::options().write(true).open(&large).unwrap().set_len(MAX_FILE + 1).unwrap();
    let (points, id) = dirs.tracked(&[&large, &small]);
    fs::write(&small, "two").unwrap();
    let done = restore(&points, id);
    assert_eq!((done.written, done.skipped), (1, vec![(large, Skip::TooLarge)]));
}

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User { text: text.into() }
}

fn assistant(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant { text: text.into(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() }
}

fn texts(entries: &[HistoryEntry]) -> Vec<String> {
    entries
        .iter()
        .map(|e| match e {
            HistoryEntry::User { text } | HistoryEntry::Injected { text } | HistoryEntry::Assistant { text, .. } => text.clone(),
            HistoryEntry::ToolResult { tool_call_id, .. } => format!("result {tool_call_id}"),
        })
        .collect()
}

fn resume(log: &Path, store: &Path) -> HistoryRecorder {
    let active = read_active_history(log).unwrap();
    let history = HistoryRecorder::open(log.to_path_buf(), active.entries).with_checkpoints(store.to_path_buf());
    history.restore_compaction(active.compaction);
    history.restore_marks(active.marks);
    history
}

fn turn(history: &HistoryRecorder, prompt: &str, reply: &str) {
    history.mark_checkpoint(prompt, prompt);
    history.record(user(prompt));
    history.record(assistant(reply));
}

/// T7、T9：壓縮後還原到壓縮前 → 原文、沒有摘要；重新讀取相同。還原到壓縮後 → 有摘要。
#[test]
fn rewinding_the_conversation_survives_resume_and_compaction() {
    let dirs = Dirs::new();
    let (log, store) = (dirs.at("sessions/s1.messages.jsonl"), dirs.at("sessions/s1/checkpoints"));
    let history = HistoryRecorder::open(log.clone(), Vec::new()).with_checkpoints(store.clone());
    turn(&history, "first", "1");
    turn(&history, "second", "2");
    history.commit_compaction("SUMMARY".into(), serde_json::json!({"type": "system", "subtype": "compact_boundary"}), 0).unwrap();
    turn(&history, "third", "3");
    turn(&history, "fourth", "4");

    let history = resume(&log, &store);
    let prompts = history.prompts();
    assert_eq!(prompts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), ["first", "second", "third", "fourth"]);
    assert!(prompts.iter().all(|p| p.checkpoint.is_some() && !p.mid_turn));
    history.rewind(&prompts[3]).unwrap();
    assert_eq!(texts(&history.snapshot()), ["SUMMARY", "third", "3"]);
    assert_eq!(texts(&resume(&log, &store).snapshot()), ["SUMMARY", "third", "3"]);
    history.rewind(&history.prompts()[1]).unwrap();
    assert_eq!(texts(&history.snapshot()), ["first", "1"]);
    let resumed = resume(&log, &store);
    assert_eq!(texts(&resumed.snapshot()), ["first", "1"]);
    assert_eq!(resumed.prompts().len(), 1);
}

/// T8：缺少工具結果的會話，恢復、還原、再恢復的內容相同。沒有檢查點時仍可還原對話。
#[test]
fn a_session_without_checkpoints_and_with_missing_results_rewinds_consistently() {
    let dirs = Dirs::new();
    let log = dirs.at("sessions/s1.messages.jsonl");
    let history = HistoryRecorder::open(log.clone(), Vec::new());
    history.record(user("first"));
    let call = oh_my_moda_agent::history::HistoryToolCall { id: "c1".into(), name: "bash".into(), arguments: serde_json::json!({}) };
    history.record(HistoryEntry::Assistant { text: "run".into(), usage: None, tool_calls: vec![call], thinking: Vec::new() });
    history.record(user("second"));
    history.record(assistant("2"));
    let resumed = resume(&log, &dirs.at("sessions/s1/checkpoints"));
    let prompts = resumed.prompts();
    assert_eq!((prompts.len(), prompts[1].checkpoint), (2, None));
    resumed.rewind(&prompts[1]).unwrap();
    let before = texts(&resumed.snapshot());
    assert_eq!(before, ["first", "run", "result c1"]);
    assert_eq!(texts(&resume(&log, &dirs.at("sessions/s1/checkpoints")).snapshot()), before);
}
