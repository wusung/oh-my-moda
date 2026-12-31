//! SA-199（REQ-199）：檔案檢查點的建立。只在暫存目錄內寫檔。

use oh_my_moda_agent::checkpoint::{Checkpoints, MAX_FILE, MAX_POINTS, Skip, Version};
use oh_my_moda_agent::history::HistoryRecorder;
use oh_my_moda_agent::tool::output_limit::store::remove_session_results;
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
        fs::create_dir_all(root.join("work")).unwrap();
        Self { _base: base, root }
    }

    fn snapshots(&self) -> PathBuf {
        self.root.join("sessions/s1/checkpoints")
    }

    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.root.join("work").join(name);
        assert!(path.starts_with(&self.root));
        fs::write(&path, text).unwrap();
        path
    }

    fn started(&self) -> Checkpoints {
        let mut points = Checkpoints::open(self.snapshots());
        points.begin(Uuid::new_v4()).unwrap();
        points
    }
}

fn hash_of(version: &Version) -> &str {
    let Version::File { hash, .. } = version else { panic!("{version:?}") };
    hash
}

fn blobs(dir: &Path) -> usize {
    fs::read_dir(dir).unwrap().filter(|e| e.as_ref().unwrap().file_name().len() == 64).count()
}

/// 沒有 `begin` 過（`-p`）不建立任何東西；`begin` 之後才記錄。
#[test]
fn nothing_is_written_before_the_first_checkpoint() {
    let dirs = Dirs::new();
    let path = dirs.file("a.txt", "one");
    let mut points = Checkpoints::open(dirs.snapshots());
    points.before_edit(&path).unwrap();
    assert!(!dirs.root.join("sessions").exists());
    points.begin(Uuid::new_v4()).unwrap();
    points.before_edit(&path).unwrap();
    assert_eq!(points.manifest().first.len(), 1);
    assert_eq!(points.manifest().points[0].files, points.manifest().first);
}

/// 第一版不被之後的編輯蓋掉；內容改變後的檢查點存新版，相同內容只存一份。
#[test]
fn each_checkpoint_keeps_the_version_of_its_time() {
    let dirs = Dirs::new();
    let (a, b, new) = (dirs.file("a.txt", "one"), dirs.file("b.txt", "one"), dirs.root.join("work/sub/new.txt"));
    let mut points = dirs.started();
    for path in [&a, &b, &new] {
        points.before_edit(path).unwrap();
    }
    assert_eq!(blobs(&dirs.snapshots()), 1, "相同內容只存一份");
    assert_eq!(points.manifest().first[&new], Version::Absent { parent: dirs.root.join("work/sub") });
    fs::write(&a, "two!").unwrap();
    points.before_edit(&a).unwrap();
    assert_eq!(blobs(&dirs.snapshots()), 1, "檔案已在追蹤中時不做事");
    points.begin(Uuid::new_v4()).unwrap();
    let manifest = points.manifest();
    assert_ne!(hash_of(&manifest.points[1].files[&a]), hash_of(&manifest.first[&a]));
    assert_eq!(manifest.points[1].files[&b], manifest.first[&b]);
    assert_eq!(Checkpoints::open(dirs.snapshots()).manifest(), manifest, "重開後相同");
}

#[test]
fn links_hard_links_and_large_files_are_not_copied() {
    let dirs = Dirs::new();
    let target = dirs.file("target", "secret");
    let link = dirs.root.join("work/link");
    symlink(&target, &link).unwrap();
    let (hard, other) = (dirs.file("hard", "x"), dirs.root.join("work/other"));
    fs::hard_link(&hard, &other).unwrap();
    let large = dirs.file("large", "");
    fs::File::options().write(true).open(&large).unwrap().set_len(MAX_FILE + 1).unwrap();
    let mut points = dirs.started();
    for path in [&link, &hard, &large] {
        points.before_edit(path).unwrap();
    }
    let first = &points.manifest().first;
    assert_eq!(first[&link], Version::Skipped(Skip::Symlink));
    assert_eq!(first[&hard], Version::Skipped(Skip::HardLink));
    assert_eq!(first[&large], Version::Skipped(Skip::TooLarge));
    assert_eq!(blobs(&dirs.snapshots()), 0);
}

/// 同長度改寫後把修改時間設回原值（`cp -p`、`touch -r`），下一個檢查點仍記到新內容。
#[test]
fn restoring_the_mtime_does_not_hide_a_change() {
    let dirs = Dirs::new();
    let path = dirs.file("a.txt", "one");
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let mut points = dirs.started();
    points.before_edit(&path).unwrap();
    // 核心的時間戳精度只到數毫秒。
    std::thread::sleep(std::time::Duration::from_millis(50));
    fs::write(&path, "two").unwrap();
    fs::File::options().write(true).open(&path).unwrap().set_modified(modified).unwrap();
    points.begin(Uuid::new_v4()).unwrap();
    let manifest = points.manifest();
    assert_ne!(hash_of(&manifest.points[1].files[&path]), hash_of(&manifest.first[&path]));
}

/// T10：超過上限時刪最舊的檢查點與沒人引用的快照；第一版仍在。
#[test]
fn old_checkpoints_and_their_snapshots_are_removed() {
    let dirs = Dirs::new();
    let path = dirs.file("a.txt", "0");
    let mut points = dirs.started();
    points.before_edit(&path).unwrap();
    for n in 1..MAX_POINTS {
        fs::write(&path, n.to_string()).unwrap();
        points.begin(Uuid::new_v4()).unwrap();
    }
    assert_eq!((points.manifest().points.len(), blobs(&dirs.snapshots())), (MAX_POINTS, MAX_POINTS));
    let second = hash_of(&points.manifest().points[1].files[&path]).to_string();
    for n in MAX_POINTS..MAX_POINTS + 2 {
        fs::write(&path, n.to_string()).unwrap();
        points.begin(Uuid::new_v4()).unwrap();
    }
    assert_eq!(points.manifest().points.len(), MAX_POINTS);
    assert!(!dirs.snapshots().join(second).exists(), "被刪檢查點獨佔的快照");
    assert!(dirs.snapshots().join(hash_of(&points.manifest().first[&path])).exists());
}

/// T20：目錄 0700、檔案 0600。
#[test]
fn snapshots_are_private() {
    let dirs = Dirs::new();
    let path = dirs.file("a.txt", "one");
    dirs.started().before_edit(&path).unwrap();
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(&dirs.root.join("sessions/s1")), mode(&dirs.snapshots())), (0o700, 0o700));
    let mut points = dirs.started();
    points.before_edit(&path).unwrap();
    for entry in fs::read_dir(dirs.snapshots()).unwrap() {
        assert_eq!(mode(&entry.unwrap().path()), 0o600);
    }
}

/// T31：相對路徑、`..`、不合格的雜湊 → 整份當成沒有快照。
#[test]
fn an_invalid_manifest_is_ignored() {
    let dirs = Dirs::new();
    let path = dirs.file("a.txt", "one");
    let mut points = dirs.started();
    points.before_edit(&path).unwrap();
    let file = dirs.snapshots().join("manifest.json");
    let good = fs::read_to_string(&file).unwrap();
    assert!(!Checkpoints::open(dirs.snapshots()).manifest().first.is_empty());
    let (name, hash) = (path.to_str().unwrap(), hash_of(&points.manifest().first[&path]).to_string());
    for bad in [good.replace(name, "a.txt"), good.replace(name, &format!("{name}/../b")), good.replace(&hash, "../../x")] {
        fs::write(&file, &bad).unwrap();
        assert!(Checkpoints::open(dirs.snapshots()).manifest().first.is_empty(), "{bad}");
    }
}

/// 快照目錄是連結時不寫入。
#[test]
fn a_linked_snapshot_directory_is_refused() {
    let dirs = Dirs::new();
    fs::create_dir_all(dirs.root.join("sessions/s1")).unwrap();
    fs::create_dir_all(dirs.root.join("elsewhere")).unwrap();
    symlink(dirs.root.join("elsewhere"), dirs.snapshots()).unwrap();
    assert!(Checkpoints::open(dirs.snapshots()).begin(Uuid::new_v4()).is_err());
    assert_eq!(fs::read_dir(dirs.root.join("elsewhere")).unwrap().count(), 0);
}

/// 紀錄器寫 `checkpoint` 行；不保存的會話不啟用。
#[test]
fn the_recorder_writes_a_checkpoint_line() {
    let dirs = Dirs::new();
    let log = dirs.root.join("sessions/s1.messages.jsonl");
    let history = HistoryRecorder::open(log.clone(), Vec::new()).with_checkpoints(dirs.snapshots());
    history.mark_checkpoint("go", "go");
    history.mark_checkpoint("@a.txt", "expanded");
    let lines: Vec<serde_json::Value> = fs::read_to_string(&log).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.iter().filter(|l| l["type"] == "checkpoint").count(), 2);
    assert_eq!((lines[0].get("prompt"), &lines[1]["prompt"]), (None, &serde_json::json!("@a.txt")));
    assert_eq!(Checkpoints::open(dirs.snapshots()).manifest().points.len(), 2);
    HistoryRecorder::in_memory().with_checkpoints(dirs.root.join("sessions/s2/checkpoints")).mark_checkpoint("go", "go");
    assert!(!dirs.root.join("sessions/s2").exists());
}

/// T11：清理會話時一併刪除快照；不是 ommd 建立的檔案留下。
#[test]
fn session_cleanup_removes_snapshots_only() {
    let dirs = Dirs::new();
    let path = dirs.file("a.txt", "one");
    dirs.started().before_edit(&path).unwrap();
    let sessions = dirs.root.join("sessions");
    assert!(remove_session_results(&sessions, "s1").unwrap());
    assert!(!sessions.join("s1").exists());
    dirs.started().before_edit(&path).unwrap();
    fs::write(dirs.snapshots().join("mine"), "keep").unwrap();
    remove_session_results(&sessions, "s1").unwrap();
    let left: Vec<_> = fs::read_dir(dirs.snapshots()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, ["mine"]);
}
