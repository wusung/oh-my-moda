//! D-276：從 zip（網址或本機路徑）安裝外掛，先解到 ommd 管理的安裝目錄再登記。
//!
//! 流程：取得 zip（網址則下載）→ 解到與安裝根同一檔案系統的暫存目錄 →
//! `discover` 驗證 SKILL.md → 重名搬入
//! `~/.ommd/plugins/url/<host>/<stem>`（網址）或 `~/.ommd/plugins/local/<stem>`（本機）
//! → 登記安裝路徑，供新會話載入。下載、驗證失敗時以退出碼 1 結束，不留下
//! 安裝紀錄與暫存檔（TempDir Drop 清除）。
//!
//! 安裝目錄位置與命名比照 `git_install`（`~/.ommd/plugins/<kind>/…`）。

use super::Fetched;
use super::super::state::registry_path;
use oh_my_moda_agent::plugin::{download_plugin_url, extract_zip_into};
use oh_my_moda_config::printable::printable;
use reqwest::Url;
use std::fs;
use std::path::{Path, PathBuf};

/// 安裝根目錄（`~/.ommd/plugins`，與 registry.json 同層）。
fn plugins_root() -> Result<PathBuf, String> {
    let reg = registry_path()
        .map_err(|e| format!("Error: PLG_INSTALL_ARCHIVE_ROOT 無法取得外掛安裝目錄：{e}"))?;
    reg.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "Error: PLG_INSTALL_ARCHIVE_ROOT 無法取得外掛安裝目錄".to_string())
}

/// `plugin install <url>.zip` / `<path>.zip`：先解到受管理安裝目錄再登記。
pub(super) async fn install_from_archive(plugin: &str, is_url: bool, json: bool) -> Fetched {
    if is_url {
        if !json {
            println!("從網址下載並安裝外掛：{}", printable(plugin));
        }
    } else {
        if !json {
            println!("從本機 zip 安裝外掛：{}", printable(plugin));
        }
    }

    let root = match plugins_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    // 1. 取得 zip 檔：網址則下載；本機則直接使用。
    let zip_path = if is_url {
        match download_plugin_url(plugin).await {
            Ok(tmp) => tmp.path().to_path_buf(),
            Err(e) => {
                eprintln!(
                    "Error: PLG_INSTALL_ARCHIVE_DOWNLOAD 下載外掛失敗 {}：{}",
                    printable(plugin),
                    printable(&e.to_string())
                );
                std::process::exit(1);
            }
        }
    } else {
        PathBuf::from(plugin)
    };

    // 2. 解到與安裝根同一檔案系統的暫存目錄（利於後續 atomic rename）。
    let staging = match tempfile::Builder::new()
        .prefix(".staging-")
        .tempdir_in(&root)
    {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error: PLG_INSTALL_ARCHIVE_STAGING 無法建立暫存目錄：{e}");
            std::process::exit(1);
        }
    };
    let checkout = staging.path().join("checkout");
    if let Err(e) = fs::create_dir_all(&checkout) {
        eprintln!("Error: PLG_INSTALL_ARCHIVE_STAGING 無法建立 checkout 目錄：{e}");
        std::process::exit(1);
    }

    if let Err(e) = extract_zip_into(&zip_path, &checkout) {
        eprintln!("{e}");
        std::process::exit(1);
    }

    // 3. 驗證外掛內容（SKILL.md、hook）。失敗即結束，不寫 registry。
    let skills = match oh_my_moda_agent::plugin::discover(&checkout) {
        Ok((s, _tempdir)) => s,
        Err(e) => {
            eprintln!(
                "Error: PLG_INSTALL_ARCHIVE_VALIDATE 驗證外掛失敗：{}",
                printable(&e.to_string())
            );
            std::process::exit(1);
        }
    };

    // 4. 搬入最終安裝目錄。
    let stem = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("plugin");
    let (subdir, extra) = if is_url {
        let host = Url::parse(plugin)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_string()))
            .unwrap_or_else(|| "url".to_string());
        (URL_DIR.to_string(), host)
    } else {
        (LOCAL_DIR.to_string(), String::new())
    };
    let dest = root.join(&subdir).join(&extra).join(stem);

    if let Err(e) = swap_into_place(&checkout, &dest, staging.path()) {
        eprintln!("{e}");
        std::process::exit(1);
    }

    // 5. 於最終目錄重新驗證，取得對應最終路徑的技能。
    let skills = match oh_my_moda_agent::plugin::discover(&dest) {
        Ok((s, _)) => s,
        Err(_) => skills,
    };

    Fetched::install(dest.to_string_lossy().into_owned(), &skills).await
}

/// 以 rename 將新版搬入 `dest`；既有版本先移入暫存（隨暫存一起刪除），搬入失敗時還原。
fn swap_into_place(new: &Path, dest: &Path, staging: &Path) -> Result<(), String> {
    let parent = dest.parent().ok_or("Error: PLG_INSTALL_ARCHIVE_PLACE 安裝路徑不合法")?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("Error: PLG_INSTALL_ARCHIVE_PLACE 無法建立 {}：{e}", parent.display()))?;
    let old = staging.join("previous");
    let had_old = dest.exists();
    if had_old {
        fs::rename(dest, &old)
            .map_err(|e| format!("Error: PLG_INSTALL_ARCHIVE_PLACE 無法移開既有版本：{e}"))?;
    }
    if let Err(e) = fs::rename(new, dest) {
        if had_old {
            let _ = fs::rename(&old, dest);
        }
        return Err(format!("Error: PLG_INSTALL_ARCHIVE_PLACE 無法搬入 {}：{e}", dest.display()));
    }
    Ok(())
}

/// 安裝根目錄下放網址來源 zip 外掛的子目錄。
const URL_DIR: &str = "url";
/// 安裝根目錄下放本機 zip 來源外掛的子目錄。
const LOCAL_DIR: &str = "local";
