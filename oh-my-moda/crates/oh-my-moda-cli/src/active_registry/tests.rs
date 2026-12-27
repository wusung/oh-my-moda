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

fn paths(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(PathBuf::from).collect()
}

#[test]
fn register_in_writes_one_row_per_path_and_creates_dir() {
    let base = tempfile::tempdir().unwrap();
    let dir = base.path().join("nested/active");
    let path = register_in(&dir, 4242, 9, &paths(&["/tmp/wt", "/tmp/ommd"])).unwrap();
    assert_eq!(path, dir.join("4242"));
    assert_eq!(fs::read(&path).unwrap(), b"9\t/tmp/wt\n9\t/tmp/ommd\n");
}

#[test]
fn prune_stale_removes_dead_and_reused_pids_only() {
    let base = tempfile::tempdir().unwrap();
    let me = std::process::id();
    let start = parse_stat_start(&fs::read_to_string("/proc/self/stat").unwrap()).unwrap();
    let file = register_in(base.path(), me, start, &paths(&["/tmp/live"])).unwrap();
    let dead = register_in(base.path(), 2_000_000_000, 5, &paths(&["/tmp/dead"])).unwrap();
    prune_stale(base.path());
    assert!(file.exists() && !dead.exists());
    // 行程仍在、內容無法解析：保留，清理腳本才會失敗關閉。
    fs::write(&file, b"unparseable\n").unwrap();
    prune_stale(base.path());
    assert!(file.exists());
    register_in(base.path(), me, start + 1, &paths(&["/tmp/reused"])).unwrap();
    prune_stale(base.path());
    assert!(!file.exists());
}

#[test]
fn entered_directories_are_added_once_and_never_removed() {
    let base = tempfile::tempdir().unwrap();
    let start = paths(&["/repo", "/bin/ommd"]);
    let file = register_in(base.path(), 4343, 77, &start).unwrap();
    let mut r = Registration { file: file.clone(), pid_start: 77, paths: start };
    for dir in ["/repo/wt", "/repo", "/repo/wt"] {
        r.add(Path::new(dir)).unwrap();
    }
    assert_eq!(fs::read(&file).unwrap(), b"77\t/repo\n77\t/bin/ommd\n77\t/repo/wt\n");
}

#[test]
fn missing_dirs_lists_only_absent_levels_deepest_first() {
    let base = tempfile::tempdir().unwrap();
    let existing = base.path().join("state");
    fs::create_dir(&existing).unwrap();
    let target = existing.join("oh-my-moda/active");
    assert_eq!(missing_dirs(&target), vec![target.clone(), existing.join("oh-my-moda")]);
    assert!(missing_dirs(&existing).is_empty());
}

#[test]
fn created_dirs_are_removed_only_when_empty() {
    let base = tempfile::tempdir().unwrap();
    let outer = base.path().join("oh-my-moda");
    let active = outer.join("active");
    let created = missing_dirs(&active);
    register_in(&active, 4444, 1, &paths(&["/a"])).unwrap();
    // 登記檔仍在：目錄不得刪除。
    remove_created_dirs(&created);
    assert!(active.exists());
    fs::remove_file(active.join("4444")).unwrap();
    remove_created_dirs(&created);
    assert!(!active.exists() && !outer.exists());
}

/// 兩「行程」共用同一登記根目錄（模擬 l11 兩平行會話）：一邊以不同 pid 重複註冊並刪除自己的 pid 檔，
/// 另一邊重複刪除兩行程可能共同建立的空登記目錄。所有 register_in 必須成功，且結束時不得殘留任何 pid 檔。
/// 這涵蓋 D-301 重試未明確防護的路徑：另一行程在 `missing_dirs` 計算與 `remove_created_dirs` 執行之間，
/// 並行建立或刪除共用的登記目錄。
#[test]
fn concurrent_enroll_and_exit_cleanup_share_root_without_stale_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("home/.local/state/oh-my-moda/active");
    let created = missing_dirs(&root);
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        let failed = s.spawn(|| {
            let mut failed = Vec::new();
            for i in 0..2000 {
                let pid = 1000 + i as u32;
                if let Err(e) =
                    register_in(&root, pid, i as u64 + 1, &[PathBuf::from("/x")])
                {
                    failed.push((pid, e));
                }
                // 模擬行程結束：unlink_entry 刪自己的登記檔。
                let _ = fs::remove_file(root.join(format!("{pid}")));
            }
            failed
        });
        let cleaner = s.spawn(|| {
            while !stop.load(Ordering::Relaxed) {
                remove_created_dirs(&created);
                std::thread::sleep(std::time::Duration::from_micros(20));
            }
        });
        let failed = failed.join().unwrap();
        stop.store(true, Ordering::Relaxed);
        cleaner.join().unwrap();
        assert!(
            failed.is_empty(),
            "{} register_in 失敗於並行目錄清理，第一個：{:?}",
            failed.len(),
            failed.first()
        );
    });
    // 各行程已刪除自己的 pid 檔；另一行程刪除目錄會連同檔案一起移除：不得殘留登記檔。
    let remaining: Vec<_> = fs::read_dir(&root)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .collect();
    assert!(remaining.is_empty(), "殘留登記檔：{remaining:?}");
}

#[test]
fn failed_update_is_reported() {
    let base = tempfile::tempdir().unwrap();
    // 登記檔的位置被目錄佔住：寫入失敗。
    let mut r = Registration { file: base.path().to_path_buf(), pid_start: 8, paths: paths(&["/a"]) };
    assert!(r.add(Path::new("/b")).is_err());
}

/// 背景會話啟動時，父行程正在刪除它建立的空登記目錄（由深到淺），背景行程同時登記：每次都要登記成功。
/// 刪除可能落在 `create_dir_all` 的中間，讓「建目錄」本身回報 `AlreadyExists`（先看到目錄存在，確認時已被刪）或 `NotFound`。
#[test]
fn registering_survives_concurrent_removal_of_the_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("home/.local/state/oh-my-moda/active");
    let created = missing_dirs(&dir);
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            while !stop.load(Ordering::Relaxed) {
                remove_created_dirs(&created);
                std::thread::sleep(std::time::Duration::from_micros(50));
            }
        });
        let failed: Vec<_> = (0..3000)
            .filter_map(|_| {
                let result = register_in(&dir, 1, 1, &[PathBuf::from("/x")]);
                let _ = fs::remove_file(dir.join("1"));
                result.err()
            })
            .collect();
        stop.store(true, Ordering::Relaxed);
        assert!(failed.is_empty(), "{} of 3000 failed, first: {:?}", failed.len(), failed.first());
    });
}
