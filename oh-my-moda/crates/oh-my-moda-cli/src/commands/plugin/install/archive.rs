//! D-276：從 `.zip`（網址或本機檔案）安裝外掛。
//!
//! 流程：取得 zip → 解壓縮到外掛根目錄下的暫存目錄 → `plugin::discover` 驗證 →
//! 換入 `~/.ommd/plugins/archive/<來源雜湊>/<名稱>` → 寫入安裝紀錄。原檔之後可以刪除。
//! 同一來源重裝時取代舊版，不同來源各有自己的目錄。
//!
//! 失敗一律以 `Err` 回傳到 [`Archive::install`] 才結束程序：`process::exit` 不執行 `Drop`，
//! 提早呼叫會留下暫存目錄與下載檔。

use super::super::state::load_registry;
use super::git_install::{plugins_root, swap_into_place, Placed};
use super::Fetched;
use oh_my_moda_agent::plugin::{discover, display_url, download_plugin_url, extract_zip_into};
use oh_my_moda_config::printable::printable;
use reqwest::Url;
use sha2::{Digest, Sha256};
use std::path::{Component, Path, PathBuf};

/// 錯誤代碼的前段。
const CODE: &str = "PLG_INSTALL_ARCHIVE";
/// 安裝根目錄下放 `.zip` 來源外掛的子目錄。
const ARCHIVE_DIR: &str = "archive";
/// 名稱過濾後為空時的替代值。
const FALLBACK_NAME: &str = "plugin";
const MAX_NAME: usize = 64;

/// `.zip` 外掛的來源。
#[derive(Debug, PartialEq)]
pub(super) enum Archive {
    Url(String),
    File(String),
}

impl Archive {
    /// http(s) 網址或既有的本機 `.zip` 檔；其他來源回 `None`。
    pub fn parse(spec: &str) -> Option<Self> {
        let path = Path::new(spec);
        if is_url(spec) {
            Some(Self::Url(spec.to_string()))
        } else if path.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
            Some(Self::File(spec.to_string()))
        } else {
            None
        }
    }

    /// 安裝並執行外掛宣告的 install 命令；失敗時印錯誤並以結束碼 1 結束（暫存已清除，既有版本不變）。
    pub async fn install(&self, json: bool) -> Fetched {
        let (path, placed) = self.fetch_and_place(json).await.unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
        let mut fetched = Fetched::install(path.to_string_lossy().into_owned(), &placed.skills).await;
        fetched.placed = Some(placed);
        fetched
    }

    /// 取得、驗證並換入；回傳外掛目錄與可還原的換版結果。
    async fn fetch_and_place(&self, json: bool) -> Result<(PathBuf, Placed), String> {
        // 安裝紀錄損壞時先停下，否則寫入時會蓋掉其他外掛的紀錄。
        load_registry().map_err(|e| format!("Error: PLG_INSTALL_REGISTRY_READ 讀取外掛註冊失敗：{}", printable(&e.to_string())))?;
        let shown = self.shown();
        match self {
            Self::Url(url) => {
                let error = |e: String| format!("Error: PLG_INSTALL_DOWNLOAD 下載外掛失敗 {}：{}", printable(&shown), printable(&e));
                // `download` 釋放時刪除下載檔，必須保留到解壓縮完成。
                let download = download_plugin_url(url).await.map_err(|e| error(e.to_string()))?;
                let parsed = Url::parse(url).map_err(|e| error(e.to_string()))?;
                let invalid = |e: &str| format!("Error: PLG_INSTALL_VALIDATE_DOWNLOAD validate 下載的外掛失敗：{}", printable(e));
                let placed = place(download.path(), &shown, &url_dir(&parsed), &invalid)?;
                if !json {
                    println!("✓ 已從 URL 下載並驗證外掛：{} ({} 個元件)", printable(&shown), placed.1.skills.len());
                }
                Ok(placed)
            }
            Self::File(file) => {
                let invalid = |e: &str| format!("Error: PLG_INSTALL_VALIDATE_PATH 驗證外掛失敗 {}：{}", printable(file), printable(e));
                let absolute = Path::new(file).canonicalize().map_err(|e| invalid(&e.to_string()))?;
                let placed = place(&absolute, file, &file_dir(&absolute), &invalid)?;
                if !json {
                    println!("✓ 已驗證本地外掛：{} ({} 個元件)", printable(file), placed.1.skills.len());
                }
                Ok(placed)
            }
        }
    }

    /// 訊息中的來源；網址不含帳密與查詢字串。
    fn shown(&self) -> String {
        match self {
            Self::Url(url) => Url::parse(url).map_or_else(|_| "（無法解析的網址）".to_string(), |u| display_url(&u)),
            Self::File(file) => file.clone(),
        }
    }
}

pub(super) fn is_url(spec: &str) -> bool {
    spec.starts_with("http://") || spec.starts_with("https://")
}

/// 網址安裝的登錄名稱：一般網址照原樣。登錄名稱會出現在 `list`、會話警告與資料目錄名稱，
/// 所以去掉帳密；有查詢字串時換成來源雜湊，仍能分辨不同來源。
pub(super) fn url_name(spec: &str) -> String {
    let Ok(url) = Url::parse(spec) else { return spec.to_string() };
    if url.query().is_some() {
        format!("{}#{}", display_url(&url), url_hash(&url))
    } else if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
        display_url(&url)
    } else {
        spec.to_string()
    }
}

/// 外掛目錄相對於 `archive/` 的位置：`<來源雜湊>/<名稱>`。
struct SourceDir {
    hash: String,
    name: String,
}

fn url_dir(url: &Url) -> SourceDir {
    let last = url.path_segments().and_then(|mut s| s.next_back()).unwrap_or_default();
    SourceDir { hash: url_hash(url), name: dir_name(last) }
}

fn file_dir(absolute: &Path) -> SourceDir {
    let last = absolute.file_name().unwrap_or_default().to_string_lossy();
    SourceDir { hash: short_hash(b"file:", absolute.as_os_str().as_encoded_bytes()), name: dir_name(&last) }
}

/// 帳密與片段不影響下載的內容，不列入；查詢字串可能指定不同檔案，要列入。
fn url_hash(url: &Url) -> String {
    let query = url.query().map(|q| format!("?{q}")).unwrap_or_default();
    short_hash(b"url:", format!("{}{query}", display_url(url)).as_bytes())
}

fn short_hash(kind: &[u8], source: &[u8]) -> String {
    let digest = Sha256::new().chain_update(kind).chain_update(source).finalize();
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// 檔名去掉副檔名，只留英數、`-`、`_`、`.`，並去掉頭尾的 `.` 與 `-`；沒有剩下時用 [`FALLBACK_NAME`]。
/// 結果不會是空字串、`.` 或 `..`，也不含路徑分隔符。
fn dir_name(file: &str) -> String {
    let stem = Path::new(file).file_stem().unwrap_or_default().to_string_lossy();
    let safe = |c: char| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' };
    let cleaned: String = stem.chars().map(safe).take(MAX_NAME).collect();
    match cleaned.trim_matches(['.', '-']) {
        "" => FALLBACK_NAME.to_string(),
        name => name.to_string(),
    }
}

/// 解壓縮、驗證並換入。`shown` 取代錯誤訊息中的暫存路徑。
fn place(zip: &Path, shown: &str, dir: &SourceDir, invalid: &dyn Fn(&str) -> String) -> Result<(PathBuf, Placed), String> {
    let staging_error = |e: std::io::Error| format!("Error: {CODE}_STAGING 無法建立暫存目錄：{e}");
    let root = plugins_root(CODE)?.canonicalize().map_err(staging_error)?;
    // 與安裝位置在同一個檔案系統，才能以改名換入。
    let staging = tempfile::Builder::new().prefix(".staging-").tempdir_in(&root).map_err(staging_error)?;
    let new = staging.path().join("new");
    let unpacked = new.join(&dir.name);
    std::fs::create_dir_all(&unpacked).map_err(staging_error)?;
    let rejected = |e: anyhow::Error, path: &Path| {
        let text = e.to_string().replace(&*path.to_string_lossy(), shown);
        invalid(&text.replace(&*zip.to_string_lossy(), shown))
    };
    let check = |path: &Path| discover(path).map(|(skills, _)| skills).map_err(|e| rejected(e, path));
    extract_zip_into(zip, &unpacked).map_err(|e| rejected(e, &unpacked))?;
    check(&unpacked)?;

    let dest = root.join(ARCHIVE_DIR).join(&dir.hash);
    ensure_inside(&root, &dest)?;
    swap_into_place(CODE, &new, &dest, staging.path())?;
    let plugin = dest.join(&dir.name);
    let mut placed = Placed { dest, skills: Vec::new(), staging, code: CODE };
    // 技能的路徑要指向安裝位置，所以再讀一次；讀不到就還原舊版。
    match check(&plugin) {
        Ok(skills) => placed.skills = skills,
        Err(error) => {
            return Err(match placed.roll_back() {
                Ok(()) => error,
                Err(rollback) => format!("{error}\n{rollback}"),
            })
        }
    }
    Ok((plugin, placed))
}

/// 安裝位置須在 `root/archive/` 之下（`root` 已解析符號連結），`archive` 本身也不能是符號連結。
fn ensure_inside(root: &Path, dest: &Path) -> Result<(), String> {
    let base = root.join(ARCHIVE_DIR);
    let below = dest.strip_prefix(&base).is_ok_and(|rest| {
        rest.components().next().is_some() && rest.components().all(|c| matches!(c, Component::Normal(_)))
    });
    if below && !base.is_symlink() {
        return Ok(());
    }
    Err(format!("Error: {CODE}_PLACE 安裝位置不在外掛目錄內：{}", dest.display()))
}

#[cfg(test)]
mod tests;
