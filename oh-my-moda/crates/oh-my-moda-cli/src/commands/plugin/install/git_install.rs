//! SA-134 / REQ-125：從 git 位址安裝外掛（FR-125-02～04、NFR-125-02/03）。
//!
//! 流程：`git clone --depth 1` 到外掛根目錄下的暫存目錄 → `plugin::discover` 驗證 SKILL.md →
//! 原子搬入 `~/.ommd/plugins/git/<host>/<owner>/<repo>`。任何失敗都在回傳前清掉暫存，
//! 既有安裝與註冊不受影響（不留半安裝）。

use super::git_source::GitSource;
use super::Fetched;
use oh_my_moda_agent::skills::SkillDefinition;
use oh_my_moda_config::printable::printable;
use std::path::{Path, PathBuf};

/// 錯誤代碼的前段；`.zip` 安裝（[`super::archive`]）共用換版程式，使用自己的前段。
const CODE: &str = "PLG_INSTALL_GIT";
/// 安裝根目錄下放 git 來源外掛的子目錄。
const GIT_DIR: &str = "git";
/// 暫存目錄下放舊版的子目錄。
const PREVIOUS: &str = "previous";

/// 已搬入安裝目錄的外掛；舊版保留在暫存目錄，隨本值一起刪除。
pub(in crate::commands::plugin) struct Placed {
    pub dest: PathBuf,
    pub(super) skills: Vec<SkillDefinition>,
    pub(super) staging: tempfile::TempDir,
    /// 錯誤代碼的前段。
    pub(super) code: &'static str,
}

impl Placed {
    /// 被換下的舊版目錄；首次安裝時不存在。
    pub fn previous(&self) -> PathBuf {
        self.staging.path().join(PREVIOUS)
    }

    /// 撤回換版：移走新版並放回舊版。
    ///
    /// 取得 `self` 的所有權：返回時（成功或失敗）`staging` 即被丟棄並刪除，所以呼叫端之後可以直接
    /// `process::exit`，不會留下暫存目錄（測試 `unwritable_registry_rolls_back`）。
    pub fn roll_back(self) -> Result<(), String> {
        let error = |e| format!("Error: {}_ROLLBACK 無法還原 {}：{e}", self.code, self.dest.display());
        std::fs::rename(&self.dest, self.staging.path().join("rejected")).map_err(error)?;
        if self.previous().exists() {
            std::fs::rename(self.previous(), &self.dest).map_err(error)?;
        }
        Ok(())
    }

    /// 執行外掛宣告的 install 命令；回傳失敗的命令。
    pub async fn failed_install_commands(&self) -> Vec<String> {
        super::run_each_install_command(&self.skills).await.1
    }
}

/// clone、驗證並搬入安裝目錄。失敗時回傳錯誤訊息（暫存已清除）。
fn fetch_and_place(src: &GitSource) -> Result<Placed, String> {
    let root = plugins_root(CODE)?;
    let staging = tempfile::Builder::new()
        .prefix(".staging-")
        .tempdir_in(&root)
        .map_err(|e| format!("Error: PLG_INSTALL_GIT_STAGING 無法建立暫存目錄：{e}"))?;
    let checkout = staging.path().join("checkout");
    clone(&src.clone_url, &checkout)?;
    let skills = match oh_my_moda_agent::plugin::discover(&checkout) {
        Ok((skills, _)) => skills,
        Err(e) => {
            return Err(format!(
                "Error: PLG_INSTALL_GIT_MANIFEST '{}' 不是有效外掛（缺少 SKILL.md manifest）：{}",
                src.address,
                printable(&e.to_string())
            ))
        }
    };
    let dest = root.join(GIT_DIR).join(&src.host).join(&src.owner).join(&src.repo);
    swap_into_place(CODE, &checkout, &dest, staging.path())?;
    // 搬入後 skill 路徑改指最終目錄，供 install 命令與當前會話載入使用。
    let skills = oh_my_moda_agent::plugin::discover(&dest)
        .map(|(s, _)| s)
        .unwrap_or(skills);
    Ok(Placed { dest, skills, staging, code: CODE })
}

/// 外掛安裝根目錄（與 registry.json 同層：`~/.ommd/plugins`）。
pub(super) fn plugins_root(code: &str) -> Result<PathBuf, String> {
    let reg = super::super::state::registry_path()
        .map_err(|e| format!("Error: {code}_ROOT 無法取得外掛安裝目錄：{e}"))?;
    reg.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("Error: {code}_ROOT 無法取得外掛安裝目錄"))
}

/// `git clone --depth 1`；停用互動式認證提示，避免在非互動情境卡住。
fn clone(url: &str, dest: &Path) -> Result<(), String> {
    let out = oh_my_moda_config::env::subprocess::sensitive_command("git")
        .args(["-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null", "clone", "--depth", "1", "--quiet", "--", url])
        .arg(dest)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("Error: PLG_INSTALL_GIT_CLONE 無法執行 git：{e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let shown: Vec<String> = stderr.trim().lines().map(printable).collect();
    Err(format!(
        "Error: PLG_INSTALL_GIT_CLONE 無法取得 {url}（位址不存在、無權限或網路不可達）：{}",
        shown.join("\n")
    ))
}

/// 以 rename 將新版換入 `dest`；既有版本先移入暫存（隨暫存一起刪除），換入失敗時還原。
pub(super) fn swap_into_place(code: &str, new: &Path, dest: &Path, staging: &Path) -> Result<(), String> {
    let parent = dest.parent().ok_or_else(|| format!("Error: {code}_PLACE 安裝路徑不合法"))?;
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("Error: {code}_PLACE 無法建立 {}：{e}", parent.display()))?;
    let old = staging.join(PREVIOUS);
    let had_old = dest.exists();
    if had_old {
        std::fs::rename(dest, &old)
            .map_err(|e| format!("Error: {code}_PLACE 無法移開既有版本：{e}"))?;
    }
    if let Err(e) = std::fs::rename(new, dest) {
        if had_old {
            let _ = std::fs::rename(&old, dest);
        }
        return Err(format!("Error: {code}_PLACE 無法搬入 {}：{e}", dest.display()));
    }
    Ok(())
}

/// 從 git 位址安裝並執行外掛宣告的 install 命令（語意與本機路徑／URL 安裝相同）；
/// 失敗時印錯誤並以退出碼 1 結束。
pub(super) async fn install_from_git(src: &GitSource, json: bool) -> Fetched {
    let placed = place_from_git(src, json).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    Fetched::install(placed.dest.to_string_lossy().into_owned(), &placed.skills).await
}

/// 顯示來源（FR-125-04）後取得、驗證並換版，不執行 install 命令。
/// 失敗時回傳錯誤訊息（暫存已清除，既有版本不變）。
pub(in crate::commands::plugin) fn place_from_git(src: &GitSource, json: bool) -> Result<Placed, String> {
    if json {
        eprintln!("從 git 位址安裝外掛：{}", src.address);
    } else {
        println!("從 git 位址安裝外掛：{}", src.address);
    }
    let placed = fetch_and_place(src)?;
    if !json {
        println!("✓ 已從 git 取得並驗證外掛：{} ({} 個元件)", src.address, placed.skills.len());
    }
    Ok(placed)
}
