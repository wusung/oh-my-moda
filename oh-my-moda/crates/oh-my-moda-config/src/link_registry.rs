//! 沙箱命令執行期間，相關符號連結的預期目標（REQ-073 FR-073-23）。
//!
//! 沙箱擋不住命令換掉可寫目錄內的連結。執行前先把連結與預期目標寫進登記檔（寫入端在 agent 的
//! `tool::sandbox::registry`）；載入設定或解析可寫範圍時，途中若有已登記的連結就用登記的目標，
//! 不看現在的連結。沒有登記檔時等同直接開啟。
//!
//! 讀取一律「解析成不含連結的路徑 → 開啟 → 再解析一次」，兩次不同就重來：
//! 登記一定早於連結被換掉，所以查完登記才被換掉的情況也會發現。

use crate::permission::resolve::{is_absent, walk, Unresolved, Walk};
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

mod record;
pub use record::{Link, Record, Run};

/// 登記檔的檔名。
pub const FILE_NAME: &str = "links.json";

/// 兩次解析結果不同時，重讀的次數上限。
const ATTEMPTS: usize = 100;

/// 已登記的連結不能使用時代替的路徑；不可能存在。
const BLOCKED: &str = "/dev/null/ommd-blocked-link";

/// 登記所在的家目錄，不看 `$HOME`（D-287）。寫入端與讀取端都經由此函式。
/// 正式建置：本 OS 使用者的 passwd 家目錄。`test-registry-root` 功能（僅測試建置）且設定
/// `OMMD_TEST_REGISTRY_ROOT` 時，改用該目錄，使測試不觸碰真實家目錄。
pub fn registry_home() -> Option<PathBuf> {
    test_root().or_else(passwd_home)
}

#[cfg(feature = "test-registry-root")]
fn test_root() -> Option<PathBuf> {
    std::env::var_os("OMMD_TEST_REGISTRY_ROOT").map(PathBuf::from).filter(|p| p.is_absolute())
}

#[cfg(not(feature = "test-registry-root"))]
fn test_root() -> Option<PathBuf> {
    None
}

/// 本 OS 使用者的 passwd 家目錄（`getpwuid_r(geteuid())`）。
#[cfg(unix)]
fn passwd_home() -> Option<PathBuf> {
    use std::ffi::{CStr, OsStr};
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: geteuid 沒有前提條件，也不會失敗。
    let uid = unsafe { libc::geteuid() };
    let mut buf = vec![0u8; 16384];
    loop {
        // SAFETY: pw、buf、out 在呼叫期間有效；成功時 pw.pw_dir 指向 buf 內以 NUL 結尾的字串。
        let mut pw: libc::passwd = unsafe { std::mem::zeroed() };
        let mut out: *mut libc::passwd = std::ptr::null_mut();
        let rc = unsafe { libc::getpwuid_r(uid, &mut pw, buf.as_mut_ptr().cast(), buf.len(), &mut out) };
        if rc == libc::ERANGE && buf.len() < 1 << 20 {
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        if rc != 0 || out.is_null() || pw.pw_dir.is_null() {
            return None;
        }
        // SAFETY: 同上，成功時 pw_dir 有效。
        let dir = unsafe { CStr::from_ptr(pw.pw_dir) };
        let path = PathBuf::from(OsStr::from_bytes(dir.to_bytes()));
        return path.is_absolute().then_some(path);
    }
}

#[cfg(not(unix))]
fn passwd_home() -> Option<PathBuf> {
    dirs::home_dir() // 這些平台沒有沙箱，不會有登記
}

/// 登記目錄：`home` 下的 `.local/state/ommd/sandbox`。與信任清單不同，不看 `XDG_STATE_HOME`：每個會話都必須讀到同一份。
pub fn dir(home: &Path) -> PathBuf {
    home.join(".local").join("state").join("ommd").join("sandbox")
}

/// 連結的預期目標；`None` 代表該位置不得是連結。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Expected(BTreeMap<PathBuf, Option<PathBuf>>);

impl Expected {
    pub fn new(record: &Record) -> Self {
        Self(record.links.iter().map(|(path, link)| (path.clone(), link.target.clone())).collect())
    }

    /// 解析 `path`，途中已登記的連結用登記的目標。
    pub fn walk(&self, path: &Path, cwd: &Path) -> Result<Walk, Unresolved> {
        walk(path, cwd, &self.0)
    }

    /// `path` 登記為連結，即使現在不是。
    pub fn is_link(&self, path: &Path) -> bool {
        matches!(self.0.get(path), Some(Some(_)))
    }

    /// `path` 已登記（預期目標或不得是連結）。
    pub fn contains(&self, path: &Path) -> bool {
        self.0.contains_key(path)
    }
}

/// 讀取 `dir` 的登記檔；不存在時為空。
pub fn load(dir: &Path) -> io::Result<Record> {
    let path = dir.join(FILE_NAME);
    let content = match read_private(&path) {
        Err(e) if is_absent(&e) => return Ok(Record::default()),
        other => other?,
    };
    Record::parse(&content).map_err(|e| damaged(&path, &e))
}

fn damaged(path: &Path, reason: &str) -> io::Error {
    let text = format!("沙箱的符號連結登記檔 {} 無法使用：{reason}。請確認專案內的符號連結正確後，刪除此檔再重試", path.display());
    io::Error::new(ErrorKind::InvalidData, text)
}

/// 只接受自己擁有、別人不能寫的一般檔案。
#[cfg(unix)]
fn read_private(path: &Path) -> io::Result<Vec<u8>> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let mut file = match std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path) {
        Err(e) if e.raw_os_error() == Some(libc::ELOOP) => return Err(damaged(path, "它是符號連結")),
        other => other?,
    };
    let meta = file.metadata()?;
    // SAFETY: geteuid 沒有前提條件，也不會失敗。
    if !meta.is_file() || meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o022 != 0 {
        return Err(damaged(path, "擁有者或權限不正確"));
    }
    let mut content = Vec::new();
    file.read_to_end(&mut content)?;
    Ok(content)
}

#[cfg(not(unix))]
fn read_private(_: &Path) -> io::Result<Vec<u8>> {
    Err(ErrorKind::NotFound.into()) // 這些平台沒有沙箱，不會有登記
}

/// 讓 `home` 的登記目錄可以到達：沙箱命令改不了登記，但可寫範圍涵蓋家目錄時，能拿掉
/// `~/.local` 等上層目錄的權限，使其他會話讀不到登記。只替自己擁有的目錄補回擁有者的權限。
#[cfg(unix)]
pub fn make_reachable(home: &Path) {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let dir = dir(home);
    let blocked = || dir.join(FILE_NAME).symlink_metadata().is_err_and(|e| e.kind() == ErrorKind::PermissionDenied);
    if !blocked() {
        return;
    }
    let mut chain: Vec<&Path> = dir.ancestors().take_while(|p| p.starts_with(home)).collect();
    chain.reverse();
    for path in chain {
        let Ok(meta) = path.metadata() else { return };
        // SAFETY: geteuid 沒有前提條件，也不會失敗。
        if meta.uid() == unsafe { libc::geteuid() } && meta.mode() & 0o700 != 0o700 {
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(meta.mode() & 0o7777 | 0o700));
        }
    }
}

#[cfg(not(unix))]
pub fn make_reachable(_: &Path) {}

/// 讀取登記；沒有權限時補回權限再讀，沙箱命令可能同時一再拿掉，所以重試。
fn load_reachable(home: &Path) -> io::Result<Record> {
    let dir = dir(home);
    let mut result = load(&dir);
    for _ in 0..ATTEMPTS {
        if !matches!(&result, Err(e) if e.kind() == ErrorKind::PermissionDenied) {
            break;
        }
        make_reachable(home);
        result = load(&dir);
    }
    result
}

/// 目前的登記。讀不到時警告一次並視為沒有登記；沙箱命令則會拒絕執行。
fn current() -> Expected {
    static WARNED: AtomicBool = AtomicBool::new(false);
    let Some(home) = registry_home() else { return Expected::default() };
    match load_reachable(&home) {
        Ok(record) => Expected::new(&record),
        Err(e) => {
            if !WARNED.swap(true, Ordering::SeqCst) {
                eprintln!("ommd: warning: {e}");
                crate::terminal_output::note();
            }
            Expected::default()
        }
    }
}

#[derive(Debug, PartialEq)]
enum Place {
    /// 不含連結的實際路徑；`registered` 代表途中有已登記的連結。
    Real { path: PathBuf, registered: bool },
    /// 已登記為「不得是連結」的位置現在是連結。
    Blocked,
    /// 交給作業系統解析：連結迴圈、無法讀取的目錄，以及 `/dev/fd/N` 這類特殊檔案。
    Direct,
}

fn place(path: &Path) -> Place {
    if !cfg!(unix) {
        return Place::Direct;
    }
    let Ok(cwd) = std::env::current_dir() else { return Place::Direct };
    if ["/dev", "/proc"].iter().any(|special| cwd.join(path).starts_with(special)) {
        return Place::Direct;
    }
    let expected = current();
    match expected.walk(path, &cwd) {
        Ok(walk) => Place::Real { path: walk.path, registered: walk.registered },
        Err(_) if expected.0.is_empty() => Place::Direct,
        Err(_) => Place::Blocked,
    }
}

/// 以實際路徑執行 `open`；期間連結有變動就重來。
fn stable<T>(path: &Path, open: impl Fn(&Path) -> io::Result<T>) -> io::Result<T> {
    let mut now = place(path);
    for _ in 0..ATTEMPTS {
        let result = open(match &now {
            Place::Real { path, .. } => path,
            Place::Blocked => Path::new(BLOCKED),
            Place::Direct => return open(path),
        });
        let after = place(path);
        let same = match (&now, &after) {
            (Place::Real { path: a, .. }, Place::Real { path: b, .. }) => a == b,
            (a, b) => a == b,
        };
        if same {
            return result;
        }
        now = after;
    }
    Err(io::Error::new(ErrorKind::ResourceBusy, "途中的符號連結持續變動"))
}

/// 同 [`std::fs::read`]，但不經過被沙箱命令換掉的連結。
pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    stable(path, |p| std::fs::read(p))
}

/// 同 [`std::fs::read_to_string`]，但不經過被沙箱命令換掉的連結。
pub fn read_to_string(path: &Path) -> io::Result<String> {
    if let Some(snapshot) = crate::managed_policy::snapshot_text(path) {
        return Ok(snapshot.to_string()); // D-414：managed 檔讀啟動時的快照
    }
    stable(path, |p| std::fs::read_to_string(p))
}

/// 同 [`Path::canonicalize`]，但不經過被沙箱命令換掉的連結。
pub fn canonicalize(path: &Path) -> io::Result<PathBuf> {
    stable(path, |p| p.canonicalize())
}

/// `path` 途中有已登記的連結時，換成實際路徑；其他情況原樣傳回。
pub fn locate(path: &Path) -> PathBuf {
    match place(path) {
        Place::Real { path, registered: true } => path,
        Place::Blocked => PathBuf::from(BLOCKED),
        _ => path.to_path_buf(),
    }
}

/// 同 [`Path::exists`]，但不經過被沙箱命令換掉的連結。
pub fn exists(path: &Path) -> bool {
    crate::managed_policy::snapshot_text(path).is_some() || locate(path).exists()
}

/// 解析 `path`；不存在的部分照字面接上。無法解析時回 `None`。
pub fn resolve(path: &Path) -> Option<PathBuf> {
    let real = |p: &Path| (p != Path::new(BLOCKED)).then(|| p.to_path_buf()).ok_or_else(|| ErrorKind::NotFound.into());
    match place(path) {
        Place::Direct => crate::permission::resolve::resolve_path(path, Path::new("")),
        _ => stable(path, real).ok(),
    }
}

#[cfg(all(test, unix))]
mod tests;
