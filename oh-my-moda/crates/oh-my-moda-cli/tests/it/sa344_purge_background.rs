//! SA-344（REQ-069 FR-069-15、AC-069-14～16）：`ommd purge` 刪除已結束的背景工作階段。
//!
//! purge 會刪除使用者資料：環境清空，HOME 與所有資料目錄都在暫存目錄。
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const DEFAULT_DIR: &str = "home/.moda/background-sessions";

struct Sandbox {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    /// 背景工作階段目錄（相對於 `root`）；非預設時以環境變數指定。
    dir: &'static str,
}

impl Sandbox {
    fn new(dir: &'static str) -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-sa344-").tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        for sub in [DEFAULT_DIR, dir, "app/sub", "app-2"] {
            fs::create_dir_all(root.join(sub)).unwrap();
        }
        fs::write(root.join("managed.json"), "{}").unwrap();
        Self { _tmp: tmp, root, dir }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    fn file(&self, n: u32, ext: &str) -> PathBuf {
        self.path(self.dir).join(format!("{}.{ext}", uuid(n)))
    }

    /// 寫入一筆已結束的工作與輸出檔；`extra` 蓋掉紀錄的欄位。
    fn seed(&self, n: u32, cwd: &str, extra: Value) {
        let mut record = json!({
            "id": uuid(n), "short_id": uuid(n)[..8], "name": null, "status": "stopped", "created_unix": 1,
            "cwd": self.path(cwd), "agent_type": "default", "argv": [format!("PROMPT-{n}")],
            "log_path": self.file(n, "log"),
        });
        record.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        fs::write(self.file(n, "json"), record.to_string()).unwrap();
        fs::write(self.file(n, "log"), format!("OUTPUT-{n}")).unwrap();
    }

    fn has(&self, n: u32) -> bool {
        let found = ["json", "log"].map(|ext| self.file(n, ext).symlink_metadata().is_ok());
        assert_eq!(found[0], found[1], "紀錄與輸出應一起保留或刪除：{n}");
        found[0]
    }

    /// 執行 purge，不檢查結束碼，回傳原始輸出。
    fn run(&self, args: &[&str]) -> std::process::Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(&self.root)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", self.path("home"))
            .env("OMMD_SESSIONS_DIR", self.path("home/.moda/sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_TMPDIR", "/dev/null")
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("LC_ALL", "C.UTF-8")
            .arg("purge")
            .args(args);
        if self.dir != DEFAULT_DIR {
            cmd.env("OMMD_BACKGROUND_SESSIONS_DIR", self.path(self.dir));
        }
        cmd.stdin(std::process::Stdio::null()).output().unwrap()
    }

    /// 執行 purge 並要求成功，回傳 stdout。
    fn purge(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?}：{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }
}

fn uuid(n: u32) -> String {
    format!("{n:08x}-0000-4000-8000-000000000000")
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// `/proc/<pid>/stat` 的 starttime（第 22 欄）。
fn start_ticks(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    stat[stat.rfind(')').unwrap() + 1..].split_whitespace().nth(19).unwrap().parse().unwrap()
}

/// AC-069-14：含子目錄，不含名稱相近的專案；預覽不刪除。預設目錄與環境變數指定的目錄都測。
#[test]
fn ac_069_14_deletes_finished_sessions_of_the_project() {
    for dir in [DEFAULT_DIR, "elsewhere"] {
        let sb = Sandbox::new(dir);
        for (n, cwd) in [(1, "app"), (2, "app/sub"), (3, "app-2")] {
            sb.seed(n, cwd, json!({}));
        }
        let decoy = sb.path(DEFAULT_DIR).join(format!("{}.log", uuid(9)));
        fs::write(&decoy, "x").unwrap();
        let app = sb.path("app");

        let plan = sb.purge(&[text(&app), "--dry-run"]);
        for (n, listed) in [(1, true), (2, true), (3, false)] {
            assert_eq!(plan.contains(text(&sb.file(n, "json"))), listed, "{n}：{plan}");
            assert_eq!(plan.contains(text(&sb.file(n, "log"))), listed, "{n}：{plan}");
            assert!(sb.has(n));
        }

        sb.purge(&[text(&app), "-y"]);
        assert_eq!([1, 2, 3].map(|n| sb.has(n)), [false, false, true], "{dir}");
        assert_eq!(fs::read_to_string(sb.file(3, "log")).unwrap(), "OUTPUT-3");
        assert!(decoy.exists(), "沒有紀錄檔的輸出、以及另一個目錄都不受影響");
    }
}

/// AC-069-15：執行中的工作保留並提示 `ommd stop`；行程結束後可以刪除。
#[test]
fn ac_069_15_running_sessions_are_kept() {
    let sb = Sandbox::new(DEFAULT_DIR);
    let mut child = Command::new("sleep").arg("600").spawn().unwrap();
    let pid = child.id();
    sb.seed(1, "app", json!({"status": "running", "pid": pid, "pid_start": start_ticks(pid)}));
    sb.seed(2, "app", json!({"status": "running"})); // 剛啟動，還沒有 pid
    sb.seed(3, "app", json!({"status": "running", "pid": pid, "pid_start": 1})); // pid 已由其他行程使用
    let app = sb.path("app");
    let first = sb.purge(&[text(&app), "-y"]);
    let all = sb.purge(&["--all", "-y"]);
    let alive = child.try_wait().unwrap().is_none();
    child.kill().unwrap();
    child.wait().unwrap();

    assert!(alive, "purge 不得停止行程");
    for out in [&first, &all] {
        for n in [1, 2] {
            assert!(out.contains(&format!("ommd stop {}", &uuid(n)[..8])), "{out}");
        }
    }
    assert_eq!([1, 2, 3].map(|n| sb.has(n)), [true, true, false]);

    let last = sb.purge(&[text(&app), "-y"]);
    assert_eq!([1, 2].map(|n| sb.has(n)), [false, true], "{last}");
}

/// AC-069-16：只刪目錄內的檔案，不跟隨連結，也不採用紀錄中的路徑。
#[test]
fn ac_069_16_files_outside_the_directory_are_untouched() {
    let sb = Sandbox::new(DEFAULT_DIR);
    let (recorded, linked) = (sb.path("recorded.log"), sb.path("linked.log"));
    fs::write(&recorded, "R").unwrap();
    fs::write(&linked, "L").unwrap();
    sb.seed(1, "app", json!({"log_path": recorded}));
    sb.seed(2, "app", json!({}));
    fs::remove_file(sb.file(2, "log")).unwrap();
    std::os::unix::fs::symlink(&linked, sb.file(2, "log")).unwrap();

    let out = sb.purge(&[text(&sb.path("app")), "-y"]);
    assert_eq!([1, 2].map(|n| sb.has(n)), [false, false]);
    assert_eq!(fs::read_to_string(&recorded).unwrap() + &fs::read_to_string(&linked).unwrap(), "RL");
    assert!(out.contains(text(&recorded)), "{out}");
    assert!(!out.contains(text(&linked)), "{out}");
}

/// AC-069-16：無法判定專案的保留並列出數量，只有 `--all` 刪除；其他檔案一律不動。
#[test]
fn ac_069_16_unknown_projects_need_all() {
    let sb = Sandbox::new(DEFAULT_DIR);
    sb.seed(1, "app", json!({"cwd": null}));
    sb.seed(2, "app", json!({}));
    fs::write(sb.file(2, "json"), "{ bad").unwrap();
    fs::write(sb.file(3, "log"), "orphan").unwrap();
    let notes = sb.path(DEFAULT_DIR).join("notes.txt");
    fs::write(&notes, "mine").unwrap();

    // 沒有可刪除的項目（3 筆都無法判定歸屬）→ 結束碼 1，仍列出保留的背景工作（SA-069）。
    let out = sb.run(&[text(&sb.path("app")), "-y"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let shown = [&out.stdout, &out.stderr]
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .concat();
    assert!(shown.contains("Kept 3 background session(s)"), "{out:?}");
    assert!(sb.has(1) && sb.has(2) && sb.file(3, "log").exists());

    sb.purge(&["--all", "-y"]);
    assert!(!sb.has(1) && !sb.has(2) && !sb.file(3, "log").exists());
    assert_eq!(fs::read_to_string(&notes).unwrap(), "mine");
}
