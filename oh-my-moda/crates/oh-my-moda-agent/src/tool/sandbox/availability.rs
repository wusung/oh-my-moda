//! 沙箱是否可用（FR-073-05、08、11）：實際執行一次 `bwrap … true`，整個行程只做一次。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// 不可用時的警告開頭（AC-073-08）。
pub const UNAVAILABLE_NOTICE: &str =
    "ommd: warning: sandbox unavailable — ommd has NO sandbox and NO path isolation — Bash 命令將在沒有沙箱的情況下執行";

/// 建立命名空間的參數；檢查與實際執行共用，兩者才會一致。
pub(super) const NAMESPACES: [&str; 4] = ["--unshare-user", "--unshare-pid", "--die-with-parent", "--new-session"];
/// 沙箱內不得再建立使用者命名空間（FR-073-11）；bubblewrap 0.8.0 起支援。
pub(super) const DISABLE_USERNS: &str = "--disable-userns";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
    Full(PathBuf),
    /// 檔案可以隔離，但不能禁止命令再建立使用者命名空間。
    NestedUserns(PathBuf),
    /// 內容為原因。
    Unavailable(String),
}

impl Availability {
    /// 可用的 `bwrap`。
    pub fn bwrap(&self) -> Option<&Self> {
        (!matches!(self, Self::Unavailable(_))).then_some(self)
    }

    pub(super) fn problem(&self) -> Option<String> {
        match self {
            Self::Full(_) => None,
            Self::NestedUserns(path) => Some(format!(
                "{} 不支援 {DISABLE_USERNS}，無法禁止沙箱內的命令再建立使用者命名空間（需要 bubblewrap 0.8.0 以上）",
                path.display()
            )),
            Self::Unavailable(reason) => Some(reason.clone()),
        }
    }

    /// 啟動時的警告。
    pub fn warning(&self) -> Option<String> {
        let problem = self.problem()?;
        Some(match self {
            Self::Unavailable(_) => format!("{UNAVAILABLE_NOTICE}：{problem}"),
            _ => format!("ommd: warning: sandbox：檔案仍會隔離，但 {problem}"),
        })
    }
}

/// 本行程的檢查結果。
pub fn get() -> &'static Availability {
    static CHECKED: OnceLock<Availability> = OnceLock::new();
    CHECKED.get_or_init(probe)
}

/// 缺少的程式；不執行任何東西，供沙箱未啟用時提示。
pub fn missing_program() -> Option<Availability> {
    ["bwrap", "socat"].into_iter().find(|name| find_program(name).is_none()).map(|name| missing(name))
}

fn missing(name: &str) -> Availability {
    Availability::Unavailable(format!("找不到 {name}（需要 bubblewrap 與 socat）"))
}

fn probe() -> Availability {
    if !cfg!(target_os = "linux") {
        return Availability::Unavailable("這個平台尚未支援".to_string());
    }
    let Some(bwrap) = find_program("bwrap") else { return missing("bwrap") };
    if find_program("socat").is_none() {
        return missing("socat");
    }
    if try_run(&bwrap, &[DISABLE_USERNS]).is_ok() {
        return Availability::Full(bwrap);
    }
    match try_run(&bwrap, &[]) {
        Ok(()) => Availability::NestedUserns(bwrap),
        Err(reason) => Availability::Unavailable(format!("{} 無法建立沙箱：{reason}", bwrap.display())),
    }
}

fn try_run(bwrap: &Path, extra: &[&str]) -> Result<(), String> {
    let out = oh_my_moda_config::env::subprocess::sensitive_command(bwrap)
        .args(["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc"])
        .args(NAMESPACES)
        .args(extra)
        .arg("true")
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    Err(stderr.lines().next().map_or_else(|| out.status.to_string(), str::to_string))
}

/// PATH 中的執行檔；略過相對路徑，否則工作目錄內的檔案會被當成 `bwrap`。
fn find_program(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).filter(|d| d.is_absolute()).map(|d| d.join(name)).find(|p| is_executable(p))
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else { return false };
    #[cfg(unix)]
    let executable = std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0;
    #[cfg(not(unix))]
    let executable = true;
    meta.is_file() && executable
}
