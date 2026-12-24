//! D-256 測試的隔離環境（REQ-328「測試安全」）。
//!
//! **會執行 `rm` 的案例只能經由 [`isolated`]**，不得自行組 `bwrap` 參數，也不得在隔離外執行。
//!
//! [`isolated`] 在 `bwrap` 內重新執行同一個測試：
//! - 根目錄是空的暫存檔案系統，只唯讀掛入 `/usr`、`/etc` 與測試用的執行檔，**看不到真實的家目錄**；
//! - 可寫的只有 [`HOME`]、`/tmp`、`/rec`，都在記憶體中，結束後消失；沒有網路；
//! - 真正的 `rm`、`rmdir` 換成只記錄引數的替身。
//!
//! 測試內容執行之前先做 [`verify`]；任何一項不成立就中止，不會改在隔離外執行。

pub mod cases;
pub mod in_sandbox;

use std::ffi::OsString;
use std::io::{ErrorKind, Write};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// 測試的家目錄都建在這裡；不在 `/tmp` 下，`/tmp/*` 才不會包含家目錄。
pub const HOME: &str = "/home/u";
const RECORDS: &str = "/rec";
/// 隔離內可寫的掛載。
const WRITABLE: [&str; 3] = [HOME, "/tmp", RECORDS];
const INSIDE: &str = "D256_INSIDE";
const STUB_MARK: &str = "STUB-ONLY-RECORDS";
/// 真正的 `rm` 在隔離內的位置；只用於刪除一般檔案的案例。
pub const REAL_RM_DIR: &str = "/real";

const STUB: &str = "#!/bin/sh\n\
# 替身：只記錄引數，不刪除任何檔案\n\
printf '%s\\0' \"${0##*/}\" \"$@\" > /rec/$(/usr/bin/date +%s%N)-$$\n\
echo STUB-ONLY-RECORDS\n";

/// 根目錄下另外建立的目錄；已由主機掛入的略過。
const DIRS: [&str; 40] = [
    "/bin", "/boot", "/home", "/lib", "/lib32", "/lib64", "/libx32", "/media/u", "/mnt/c", "/nix", "/opt", "/root", "/run", "/sbin", "/snap", "/srv",
    "/sys", "/var/log", "/Applications", "/Library", "/System/Volumes", "/Users", "/Volumes/USB", "/private/etc", "/private/tmp", "/private/var",
    "/data", "/work", "/app", "/src", "/build", "/workspace", "/Network", "/cores", "/lost+found", "/data/bin", "/work/etc", "/srv/x", "/opt/x",
    "/var/lib",
];

/// 故意拿掉一項保護，驗證 [`verify`] 會中止。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Weaken {
    Nothing,
    /// 根目錄可寫。
    WritableRoot,
    /// `/usr` 可寫。
    WritableUsr,
    /// `rm` 不是替身。
    RealRm,
    /// `rmdir` 不是替身。
    RealRmdir,
}

fn unavailable() -> Option<String> {
    let probe = ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--unshare-pid", "--unshare-net", "true"];
    match Command::new("bwrap").args(probe).output() {
        Ok(out) if out.status.success() => None,
        Ok(out) => Some(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => Some(format!("bwrap 無法使用：{e}")),
    }
}

/// 沒有 `bwrap` 時印出原因並回 `true`；設 `OMMD_TEST_REQUIRE_BWRAP` 時改為失敗。
pub fn skipped(test: &str) -> bool {
    let Some(reason) = unavailable() else { return false };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    // 直接寫 stderr：`eprintln!` 會被測試框架攔下
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：{reason}");
    true
}

/// 在隔離內執行 `body`。`test` 是這個測試的完整名稱。
pub fn isolated(test: &str, body: impl FnOnce()) {
    if std::env::var_os(INSIDE).is_some() {
        verify().unwrap_or_else(|reason| panic!("中止，沒有執行測試內容：{reason}"));
        return body();
    }
    if skipped(test) {
        return;
    }
    let out = launch(test, Weaken::Nothing);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("1 passed"), "隔離內：\n{text}");
    print!("{text}");
}

/// 在 `bwrap` 內執行同一個測試執行檔中的 `test`。
pub fn launch(test: &str, weaken: Weaken) -> Output {
    let files = tempfile::tempdir().unwrap();
    let stub = files.path().join("stub");
    std::fs::write(&stub, STUB).unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let test_program = std::env::current_exe().unwrap();

    let mut cmd = Command::new("bwrap");
    cmd.args(["--tmpfs", "/", if weaken == Weaken::WritableUsr { "--bind" } else { "--ro-bind" }, "/usr", "/usr", "--ro-bind", "/etc", "/etc"]);
    for name in ["/bin", "/sbin", "/lib", "/lib32", "/lib64", "/libx32"] {
        match std::fs::read_link(name) {
            Ok(target) => cmd.arg("--symlink").arg(target).arg(name),
            Err(_) if Path::new(name).is_dir() => cmd.args(["--ro-bind", name, name]),
            Err(_) => &mut cmd,
        };
    }
    for dir in DIRS.iter().filter(|d| Path::new(d).parent() != Some(Path::new("/")) || !["/bin", "/sbin", "/lib", "/lib32", "/lib64", "/libx32"].contains(d) || !Path::new(d).exists()) {
        cmd.args(["--dir", dir]);
    }
    cmd.args(["--dev", "/dev", "--proc", "/proc"]);
    for dir in WRITABLE {
        cmd.args(["--tmpfs", dir]);
    }
    for program in [test_program.as_path(), Path::new(env!("CARGO_BIN_EXE_ommd"))] {
        cmd.arg("--ro-bind").args([program, program]);
    }
    for (name, real) in [("rm", weaken == Weaken::RealRm), ("rmdir", weaken == Weaken::RealRmdir)] {
        let original = Path::new("/usr/bin").join(name).canonicalize().unwrap();
        if name == "rm" {
            cmd.arg("--ro-bind").arg(&original).arg(Path::new(REAL_RM_DIR).join("rm"));
        }
        if !real {
            // `/bin` 不是連結的系統另有一份
            let other = Path::new("/bin").join(name).canonicalize().unwrap();
            for path in [&original, &other] {
                cmd.arg("--ro-bind").args([&stub, path]);
            }
        }
    }
    if weaken != Weaken::WritableRoot {
        cmd.args(["--remount-ro", "/"]);
    }
    cmd.args(["--unshare-user", "--unshare-pid", "--unshare-net", "--unshare-ipc", "--die-with-parent", "--new-session", "--clearenv"]);
    for (name, value) in [("PATH", "/usr/bin:/bin"), ("HOME", HOME), ("TMPDIR", HOME), ("LC_ALL", "C.UTF-8"), (INSIDE, "1")] {
        cmd.args(["--setenv", name, value]);
    }
    cmd.args(["--chdir", HOME, "--"]).arg(&test_program).args(["--exact", test, "--nocapture", "--include-ignored", "--test-threads=1"]);
    cmd.output().unwrap()
}

/// 執行測試內容之前的確認：除了列出的位置都不能寫，而且 `rm`、`rmdir` 是替身。
fn verify() -> Result<(), String> {
    let mounts = std::fs::read_to_string("/proc/self/mountinfo").map_err(|e| format!("讀不到掛載表：{e}"))?;
    for line in mounts.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        let (point, options) = (fields[4], fields[5]);
        let allowed = WRITABLE.contains(&point) || ["/dev", "/proc"].iter().any(|p| Path::new(point).starts_with(p));
        if !allowed && !options.split(',').any(|o| o == "ro") {
            return Err(format!("檔案系統可寫：{point}"));
        }
    }
    for dir in ["/", "/usr", "/usr/bin", "/etc", "/home"] {
        match std::fs::File::create(Path::new(dir).join(".d256-write-check")) {
            Err(e) if e.kind() == ErrorKind::ReadOnlyFilesystem => {}
            Err(e) => return Err(format!("無法確認 {dir} 是唯讀：{e}")),
            Ok(_) => return Err(format!("檔案系統可寫：{dir}")),
        }
    }
    for program in ["/usr/bin/rm", "/bin/rm", "/usr/bin/rmdir", "/bin/rmdir"] {
        // 真正的 `rm` 不認得這個選項，不會刪除任何檔案
        let out = Command::new(program).arg("--d256-stub-check").output().map_err(|e| format!("{program}：{e}"))?;
        if !out.status.success() || String::from_utf8_lossy(&out.stdout).trim() != STUB_MARK {
            return Err(format!("替身沒有生效：{program}"));
        }
    }
    if take_records().len() != 4 {
        return Err("替身沒有記錄引數".to_string());
    }
    Ok(())
}

/// 取出並清除替身的紀錄；每筆是程式名稱與引數。
pub fn take_records() -> Vec<Vec<OsString>> {
    assert!(std::env::var_os(INSIDE).is_some(), "只能在隔離內使用");
    take_from(Path::new(RECORDS))
}

/// 取出並清除 `dir` 中的紀錄；目錄不存在時沒有紀錄。
fn take_from(dir: &Path) -> Vec<Vec<OsString>> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    files.sort();
    let take = |path: &PathBuf| {
        let text = std::fs::read(path).unwrap();
        std::fs::remove_file(path).unwrap();
        let text = text.strip_suffix(b"\0").unwrap_or(&text).to_vec();
        text.split(|b| *b == 0).map(|arg| OsString::from_vec(arg.to_vec())).collect()
    };
    files.iter().map(take).collect()
}
