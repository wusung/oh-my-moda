//! 以 `rm` 執行時的主程式：檢查引數，然後拒絕，或換成真正的 `rm`（FR-328-01、07、11）。
//!
//! 不載入設定、不連線、不寫檔，也不執行 `rm` 以外的程式。

use std::ffi::{CString, OsStr, OsString};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::judge::{judge, Files, Hit, Kind, Node};
use super::location;

/// 安裝後以這個唯一的引數確認能執行；真正的 `rm` 不認得它。
pub const CHECK: &str = "--ommd-rm-guard-check";
pub const CHECK_OK: &str = "ommd-rm-guard";

/// 訊息中顯示的路徑長度上限（字元）。
const SHOWN: usize = 200;

pub fn run() -> ! {
    let args: Vec<OsString> = std::env::args_os().collect();
    let targets = args.get(1..).unwrap_or_default();
    if targets.len() == 1 && targets[0] == CHECK {
        let written = writeln!(io::stdout(), "{CHECK_OK}");
        std::process::exit(i32::from(written.is_err()));
    }
    let program = location::own_program();
    // 命令可能改掉或移除 `HOME`，所以優先由程式的位置得出
    let home = program.as_deref().and_then(location::home_of).map(Path::to_path_buf);
    let home = home.or_else(|| std::env::var_os("HOME").map(PathBuf::from).filter(|h| h.is_absolute()));
    if let Some(hit) = judge(targets, home.as_ref().map(|h| h.as_os_str()), &System) {
        let _ = io::stderr().write_all(message(&hit).as_bytes());
        std::process::exit(1);
    }
    let (text, code) = exec_real(&args, program.as_deref());
    let _ = writeln!(io::stderr(), "rm: {text}");
    std::process::exit(code)
}

/// 直接查詢檔案系統。
struct System;

fn node(meta: io::Result<std::fs::Metadata>) -> Option<Node> {
    let meta = meta.ok()?;
    Some(Node { id: (meta.dev(), meta.ino()), is_dir: meta.is_dir(), is_link: meta.is_symlink() })
}

impl Files for System {
    fn lstat(&self, path: &OsStr) -> Option<Node> {
        node(std::fs::symlink_metadata(path))
    }

    fn stat(&self, path: &OsStr) -> Option<Node> {
        node(std::fs::metadata(path))
    }

    fn list(&self, path: &OsStr) -> Option<Vec<OsString>> {
        std::fs::read_dir(path).ok()?.map(|entry| entry.map(|e| e.file_name()).ok()).collect()
    }
}

fn message(hit: &Hit) -> String {
    let what = match hit.kind {
        Kind::Root => "the root directory",
        Kind::Home => "the home directory",
        Kind::HomeParent => "a parent of the home directory",
        Kind::HomeContents => "all visible or all hidden items in the home directory",
        Kind::System => "a system directory",
    };
    format!(
        "rm: refused by ommd: this would delete {what}: '{}'\n\
         Only this rm was refused, and it deleted nothing, including its other targets.\n\
         Do not delete it another way. If you meant a different path, check what the path expands to, \
         then run rm separately with the full path. Otherwise, tell the user.\n",
        shown(&hit.target)
    )
}

/// 控制字元與看不見的字元轉義，過長時截斷。
fn shown(path: &OsStr) -> String {
    let text = path.to_string_lossy();
    let mut out = String::new();
    for c in text.chars().take(SHOWN) {
        match c {
            '\'' | '"' => out.push(c),
            c => out.extend(c.escape_debug()),
        }
    }
    if text.chars().nth(SHOWN).is_some() {
        out.push('…');
    }
    out
}

/// 換成真正的 `rm`；成功時不會返回，失敗時回訊息與結束碼。
fn exec_real(args: &[OsString], own: Option<&Path>) -> (String, i32) {
    // SAFETY: Rust 啟動時忽略 SIGPIPE；還原成預設，真正的 `rm` 才與直接執行時相同。
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    let mut failed = None;
    for program in candidates(std::env::var_os("PATH").as_deref(), own) {
        let error = exec(&program, args);
        if !matches!(error.raw_os_error(), Some(libc::ENOENT | libc::ENOTDIR)) {
            failed.get_or_insert_with(|| format!("cannot run {}: {error}", shown(program.as_os_str())));
        }
    }
    match failed {
        Some(text) => (text, 126),
        None => ("command not found".to_string(), 127),
    }
}

/// 依序嘗試的 `rm`：`PATH` 中自己最後一次出現的位置之後，再來是系統的 `rm`。
///
/// 只往後找，所以兩個攔截程式（例如 ommd 中再執行 ommd）會依序各檢查一次，不會互相執行。
fn candidates(path: Option<&OsStr>, own: Option<&Path>) -> Vec<PathBuf> {
    let dirs: Vec<PathBuf> = path.map(|path| std::env::split_paths(path).collect()).unwrap_or_default();
    let own_dir = own.and_then(Path::parent);
    let own_id = node(std::fs::metadata("/proc/self/exe")).or_else(|| node(std::fs::metadata(own?))).map(|n| n.id);
    // 空的一段代表目前目錄
    let program = |dir: &PathBuf| if dir.as_os_str().is_empty() { Path::new(".").join(location::PROGRAM) } else { dir.join(location::PROGRAM) };
    let is_own = |dir: &PathBuf| {
        Some(dir.as_path()) == own_dir || (own_id.is_some() && node(std::fs::metadata(program(dir))).map(|n| n.id) == own_id)
    };
    let after = dirs.iter().rposition(is_own).map_or(0, |i| i + 1);
    let system = ["/usr/bin/rm", "/bin/rm"].map(PathBuf::from);
    dirs[after..].iter().map(program).chain(system).collect()
}

/// 環境、目前目錄、標準輸入輸出與訊號遮罩都不變。
fn exec(program: &Path, args: &[OsString]) -> io::Error {
    let text = |s: &OsStr| CString::new(s.as_bytes()).unwrap_or_default(); // 引數與 `PATH` 都不含 NUL
    let path = text(program.as_os_str());
    // 以完整路徑執行攔截程式時，不把它的路徑傳下去
    let first = args.first().filter(|name| !name.as_bytes().contains(&b'/')).map_or_else(|| path.clone(), |name| text(name));
    let rest: Vec<CString> = args.iter().skip(1).map(|arg| text(arg)).collect();
    let run = |program: &CString, args: &[&CString]| {
        let mut argv: Vec<*const libc::c_char> = args.iter().map(|arg| arg.as_ptr()).collect();
        argv.push(std::ptr::null());
        // SAFETY: 指標都指向以 NUL 結尾的字串，陣列以空指標結尾。
        unsafe { libc::execv(program.as_ptr(), argv.as_ptr()) };
        io::Error::last_os_error()
    };
    let error = run(&path, &std::iter::once(&first).chain(&rest).collect::<Vec<_>>());
    if error.raw_os_error() != Some(libc::ENOEXEC) {
        return error;
    }
    // 沒有 `#!` 的腳本：照 shell 的做法以 `sh` 執行
    run(&c"/bin/sh".to_owned(), &[&c"sh".to_owned(), &path].into_iter().chain(&rest).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests;
