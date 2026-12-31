use super::*;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::process::Command;

struct Fixture {
    dir: tempfile::TempDir,
    exe: PathBuf,
    prev: PathBuf,
    new: PathBuf,
}

fn write_script(path: &Path, text: &str, mode: u32) {
    let _ = fs::remove_file(path); // 前一輪可能是唯讀，不能直接覆寫
    fs::write(path, format!("#!/bin/sh\necho {text}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let (exe, prev, new) = (dir.path().join("ommd"), dir.path().join("ommd.prev"), dir.path().join("new.bin"));
    write_script(&exe, "old", 0o755);
    write_script(&new, "new", 0o644);
    Fixture { dir, exe, prev, new }
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// 直接執行檔案並回傳輸出。其他測試執行緒 fork 時可能短暫持有寫入 fd（ETXTBSY），重試即可。
fn run(path: &Path) -> String {
    for _ in 0..100 {
        match Command::new(path).output() {
            Ok(out) => return String::from_utf8_lossy(&out.stdout).trim().to_string(),
            Err(e) if e.kind() == io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => panic!("{}：{e}", path.display()),
        }
    }
    panic!("{} 持續忙碌", path.display());
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn replaces_and_keeps_runnable_backup() {
    let f = fixture();
    prepare_new_binary(&f.exe, &f.new).unwrap();
    atomic_replace_with_backup(&f.exe, &f.new, &f.prev).unwrap();
    assert_eq!((run(&f.exe).as_str(), run(&f.prev).as_str()), ("new", "old"));
    assert_eq!(names(f.dir.path()), ["ommd", "ommd.prev"]);
}

/// 中斷時點：備份完成、替換前。現行檔仍是原本的檔案且可執行。
#[test]
fn interrupted_after_backup_leaves_current_runnable() {
    let f = fixture();
    let inode = fs::metadata(&f.exe).unwrap().ino();
    backup_current(&f.exe, &f.prev).unwrap();
    assert_eq!(fs::metadata(&f.exe).unwrap().ino(), inode, "備份不得移動現行檔");
    assert_eq!((run(&f.exe).as_str(), run(&f.prev).as_str()), ("old", "old"));
    assert_eq!(mode(&f.prev), 0o755);
}

/// 中斷時點：備份失敗（`.prev` 是非空目錄）。不替換、不留暫存檔。
#[test]
fn backup_failure_does_not_replace() {
    let f = fixture();
    fs::create_dir(&f.prev).unwrap();
    fs::write(f.prev.join("keep"), b"x").unwrap();
    atomic_replace_with_backup(&f.exe, &f.new, &f.prev).unwrap_err();
    assert_eq!(run(&f.exe), "old");
    assert_eq!(names(f.dir.path()), ["new.bin", "ommd", "ommd.prev"]);
}

/// 替換期間反覆檢查：現行檔的路徑從未消失。
#[test]
fn current_path_exists_at_every_moment() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let f = fixture();
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        let watcher = s.spawn(|| {
            let mut missing = 0;
            while !done.load(Ordering::Relaxed) {
                missing += u32::from(!f.exe.exists());
            }
            missing
        });
        for _ in 0..200 {
            write_script(&f.new, "new", 0o755);
            atomic_replace_with_backup(&f.exe, &f.new, &f.prev).unwrap();
        }
        done.store(true, Ordering::Relaxed);
        assert_eq!(watcher.join().unwrap(), 0, "現行檔曾經不存在");
    });
}

#[test]
fn new_binary_inherits_mode_and_becomes_executable() {
    let f = fixture();
    for (current, expected) in [(0o755, 0o755), (0o700, 0o700), (0o555, 0o555), (0o644, 0o755), (0o600, 0o700)] {
        write_script(&f.new, "new", 0o644);
        fs::set_permissions(&f.exe, fs::Permissions::from_mode(current)).unwrap();
        prepare_new_binary(&f.exe, &f.new).unwrap();
        assert_eq!(mode(&f.new), expected, "現行檔 {current:o}");
    }
}

#[test]
fn permission_failure_is_reported() {
    let f = fixture();
    prepare_new_binary(&f.exe, &f.dir.path().join("missing")).unwrap_err();
}

/// D-143：更新開始時清除 PID 已不存在的舊暫存檔，不動本身 PID 與非本格式的檔案。
#[test]
fn clear_stale_temps_removes_dead_pid() {
    let f = fixture();
    let dead = f.dir.path().join(".ommd-update-999999.new.tmp");
    fs::write(&dead, b"stale").unwrap();
    clear_stale_temps(f.dir.path());
    assert!(!dead.exists(), "PID 不存在的舊暫存檔應被清除");
    assert_eq!(names(f.dir.path()), ["new.bin", "ommd"], "不得動到其他檔案");
}

/// 自己的 PID 應保留，不誤刪正在進行的本次更新。
#[test]
fn clear_stale_temps_keeps_own_pid() {
    let f = fixture();
    let own = f.dir.path().join(format!(".ommd-update-{}.new.tmp", std::process::id()));
    fs::write(&own, b"mine").unwrap();
    clear_stale_temps(f.dir.path());
    assert!(own.exists(), "本身 PID 的暫存檔不應被清除");
}

/// 非 `.new.tmp` 結尾的同類前綴檔不應動到。
#[test]
fn clear_stale_temps_keeps_prev_and_other_files() {
    let f = fixture();
    let prev = f.dir.path().join(".ommd-update-999999.prev.tmp");
    let other = f.dir.path().join("random.txt");
    fs::write(&prev, b"x").unwrap();
    fs::write(&other, b"y").unwrap();
    clear_stale_temps(f.dir.path());
    assert!(prev.exists(), ".prev 暫存檔不屬於新檔格式，不動");
    assert!(other.exists(), "非暫存檔不動");
}

/// 檔名解析失敗（非數字 PID）的檔案不動。
#[test]
fn clear_stale_temps_ignores_malformed_name() {
    let f = fixture();
    let bad = f.dir.path().join(".ommd-update-abc.new.tmp");
    fs::write(&bad, b"x").unwrap();
    clear_stale_temps(f.dir.path());
    assert!(bad.exists(), "無法解析 PID 的檔名不動");
}

/// 別的行程仍在執行時保留它的暫存檔；同一個行程結束後才清除。
#[test]
fn clear_stale_temps_keeps_other_live_pid() {
    let f = fixture();
    let mut child = Command::new("sleep").arg("60").spawn().unwrap();
    let temp = f.dir.path().join(format!(".ommd-update-{}.new.tmp", child.id()));
    fs::write(&temp, b"other").unwrap();
    clear_stale_temps(f.dir.path());
    let kept = temp.exists();
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(kept, "執行中的另一個更新的暫存檔不得刪除");
    clear_stale_temps(f.dir.path());
    assert!(!temp.exists(), "行程結束後應清除");
}

/// 無法對應到行程的 PID（0、超出範圍）視為無法確定，不刪。
#[test]
fn clear_stale_temps_keeps_unverifiable_pid() {
    let f = fixture();
    let temps = [0, u32::MAX].map(|pid| f.dir.path().join(format!(".ommd-update-{pid}.new.tmp")));
    temps.iter().for_each(|temp| fs::write(temp, b"x").unwrap());
    clear_stale_temps(f.dir.path());
    assert!(temps.iter().all(|temp| temp.exists()));
}

/// 目錄讀不到時略過，不中止更新。
#[test]
fn clear_stale_temps_ignores_unreadable_directory() {
    let f = fixture();
    clear_stale_temps(&f.dir.path().join("missing"));
}
