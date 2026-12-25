//! 攔截程式的位置：`<家目錄>/.ommd/rm-guard/<id>/rm`（FR-328-12）。

use std::ffi::OsStr;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

pub const PROGRAM: &str = "rm";
const LAYERS: [&str; 2] = [".ommd", "rm-guard"];

/// 放各版本攔截程式的目錄。
pub fn directory(home: &Path) -> PathBuf {
    LAYERS.iter().fold(home.to_path_buf(), |dir, layer| dir.join(layer))
}

/// 由攔截程式的路徑得出家目錄；不是這個形狀時回 `None`。
pub fn home_of(program: &Path) -> Option<&Path> {
    let home = program.ancestors().nth(4)?;
    let dir = program.parent()?.parent()?;
    (program.file_name()? == PROGRAM && dir == directory(home)).then_some(home)
}

/// 目前執行檔的路徑。檔案已被取代或刪除時，核心會在後面加上 ` (deleted)`。
pub fn own_program() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.into_os_string().into_vec();
    let path = path.strip_suffix(b" (deleted)").map(<[u8]>::to_vec).unwrap_or(path);
    Some(PathBuf::from(std::ffi::OsString::from_vec(path)))
}

/// 這個行程是以 `rm` 執行的攔截程式，不是 `ommd`。讀不到執行檔的路徑時看 `argv[0]`。
pub fn is_guard() -> bool {
    let name = |path: &OsStr| Path::new(OsStr::from_bytes(path.as_bytes())).file_name() == Some(OsStr::new(PROGRAM));
    match own_program() {
        Some(program) => name(program.as_os_str()),
        None => std::env::args_os().next().is_some_and(|arg| name(&arg)),
    }
}
