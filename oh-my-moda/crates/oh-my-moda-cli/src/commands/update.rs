//! `ommd update` / `ommd upgrade` — 客戶端自我更新（REQ-072）。
//!
//! 查詢發佈端「latest」端點，與目前版本比較；有新版且為原生安裝時
//! 下載、SHA-256 驗證、原子替換現行執行檔，並保留 `.prev` 備份；
//! 套件管理器安裝時輸出套件管理器更新指令而不自行改寫檔案。任何失敗
//! 都保持「完整換新或完整保留舊」，不留損毀安裝。

use crate::*;
use serde::Deserialize;
use sha2::Digest;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::{Duration, Instant};

/// 下載與版本查詢請求的逾時（秒；NFR-072-03 建議 10 秒）。
const DOWNLOAD_TIMEOUT_SECS: u64 = 10;

/// 舊版執行檔備份副檔名。
const PREV_BACKUP_SUFFIX: &str = ".prev";

/// 發佈端 `latest` 端點回傳的版本資訊。
#[derive(Debug, Deserialize)]
struct LatestRelease {
    version: String,
    url: String,
    sha256: String,
}

/// 目前 `ommd` 的安裝方式。
#[derive(Debug)]
enum InstallMethod {
    /// 原生（直接下載的二進位檔）：ommd 可自行更新。
    Native,
    /// 套件管理器安裝：應交由套件管理器更新，並提示對應指令。
    PackageManager { hint: String },
}

/// 更新流程錯誤。
#[derive(Debug)]
enum UpdateError {
    Http(String),
    Io(io::Error),
    ChecksumMismatch { expected: String, actual: String },
    VersionParse(String),
}

impl fmt::Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UpdateError::Http(msg) => write!(f, "網路錯誤：{msg}"),
            UpdateError::Io(e) => write!(f, "IO 錯誤：{e}"),
            UpdateError::ChecksumMismatch { expected, actual } => write!(
                f,
                "SHA-256 校驗不符（預期 {expected}，實際 {actual}）"
            ),
            UpdateError::VersionParse(msg) => write!(f, "版本解析錯誤：{msg}"),
        }
    }
}

impl From<io::Error> for UpdateError {
    fn from(e: io::Error) -> Self {
        UpdateError::Io(e)
    }
}

impl From<reqwest::Error> for UpdateError {
    fn from(e: reqwest::Error) -> Self {
        UpdateError::Http(e.to_string())
    }
}

/// `ommd update` / `ommd upgrade` 進入點（別名）。
pub(crate) async fn run() {
    match detect_install_method() {
        InstallMethod::PackageManager { hint } => {
            println!("{hint}");
            return;
        }
        InstallMethod::Native => {}
    }

    let current = ommd_version().to_string();

    let latest = match fetch_latest().await {
        Ok(latest) => latest,
        Err(e) => {
            eprintln!("ommd update: 無法查詢最新版本：{e}");
            process::exit(1);
        }
    };

    if !version_lt(&current, &latest.version) {
        println!("ommd 已是最新版本 ({current})，不做任何修改。");
        return;
    }

    if let Err(e) = apply_update(&latest).await {
        eprintln!("ommd update: 更新失敗：{e}；現行安裝未變更。");
        process::exit(1);
    }

    println!("ommd 已更新 {current} → {}。", latest.version);
}

/// 偵測安裝方式。環境變數 `OMMD_UPDATE_PACKAGE_MANAGER` 可覆寫為套件
/// 管理器（測試與部署標記）；否則從執行檔路徑推斷。
fn detect_install_method() -> InstallMethod {
    if let Ok(pm) = std::env::var("OMMD_UPDATE_PACKAGE_MANAGER") {
        if !pm.is_empty() {
            return InstallMethod::PackageManager {
                hint: format!(
                    "ommd 是經由 {pm} 安裝，請改用 `{pm} update ommd`（或該套件管理器對應的更新指令）更新，不要由 ommd 自行改寫二進位檔。"
                ),
            };
        }
    }

    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("ommd"));

    // Homebrew：exe 位於 `brew --prefix` 下。
    if let Ok(output) = process::Command::new("brew").arg("--prefix").output() {
        if output.status.success() {
            let prefix = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !prefix.is_empty() && exe.starts_with(&prefix) {
                return InstallMethod::PackageManager {
                    hint: "ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。".to_string(),
                };
            }
        }
    }

    // 系統套件管理器（apt/dpkg 等）常見路徑。
    for prefix in ["/usr/", "/bin/", "/sbin/", "/opt/"] {
        if exe.starts_with(prefix) {
            return InstallMethod::PackageManager {
                hint: "ommd 是經由系統套件管理器安裝，請改用對應的套件管理器更新指令（如 `sudo apt upgrade ommd`）更新。".to_string(),
            };
        }
    }

    // Homebrew 替代路徑。
    if let Ok(home) = std::env::var("HOME") {
        let homebrew = PathBuf::from(home).join(".homebrew");
        if exe.starts_with(&homebrew) {
            return InstallMethod::PackageManager {
                hint: "ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。".to_string(),
            };
        }
    }

    InstallMethod::Native
}

/// 發佈端「latest」端點 URL（可透過 `OMMD_UPDATE_ENDPOINT` 覆寫，以利測試）。
fn update_endpoint() -> String {
    std::env::var("OMMD_UPDATE_ENDPOINT")
        .unwrap_or_else(|_| "https://api.oh-my-moda.dev/v1/latest".to_string())
}

/// 向發佈端查詢最新可用版本（NFR-072-03：10 秒逾時）。
async fn fetch_latest() -> Result<LatestRelease, UpdateError> {
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .build()
        .map_err(UpdateError::from)?;

    let resp = client
        .get(&update_endpoint())
        .send()
        .await
        .map_err(UpdateError::from)?;

    let status = resp.status();
    let latest: LatestRelease = resp.json().await.map_err(UpdateError::from)?;

    if !status.is_success() {
        return Err(UpdateError::Http(format!("發佈端回應 {status}")));
    }
    Ok(latest)
}

/// 簡易語義化版本比較：`a < b` 回傳 true。各段以數字比較，缺段視為 0。
fn version_lt(a: &str, b: &str) -> bool {
    let mut pa = a.split('.').filter_map(|s| s.trim().parse::<u64>().ok());
    let mut pb = b.split('.').filter_map(|s| s.trim().parse::<u64>().ok());
    loop {
        match (pa.next(), pb.next()) {
            (Some(x), Some(y)) => {
                if x < y {
                    return true;
                }
                if x > y {
                    return false;
                }
            }
            (Some(_), None) => return false,
            (None, Some(_)) => return true,
            (None, None) => return false,
        }
    }
}

/// 執行更新：下載、SHA-256 驗證、原子替換並保留 `.prev` 備份。
async fn apply_update(latest: &LatestRelease) -> Result<(), UpdateError> {
    let exe = std::env::current_exe().map_err(UpdateError::from)?;
    let exe_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let file_name = exe.file_name().unwrap().to_string_lossy().to_string();
    let prev_path = exe_dir.join(format!("{file_name}{PREV_BACKUP_SUFFIX}"));

    // 下載到同目錄暫存檔（確保 rename 於同一檔案系統，具備原子性）。
    let temp_path = exe_dir.join(format!(".ommd-update-{}.tmp", process::id()));
    download_to_file(&latest.url, &temp_path).await?;

    // 驗證失敗時刪除暫存檔，絕不碰觸現行執行檔（NFR-072-01、FR-072-05）。
    verify_sha256(&temp_path, &latest.sha256).map_err(|e| {
        let _ = fs::remove_file(&temp_path);
        e
    })?;

    // 原子替換：現行 → .prev 備份，暫存 → 現行。
    atomic_replace_with_backup(&exe, &temp_path, &prev_path)?;

    Ok(())
}

/// 將 URL 內容下載至指定檔案（10 秒逾時），並在下載時顯示進度（NFR-105-01）。
async fn download_to_file(url: &str, dest: &Path) -> Result<(), UpdateError> {
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .build()
        .map_err(UpdateError::from)?;

    let mut resp = client.get(url).send().await.map_err(UpdateError::from)?;
    if !resp.status().is_success() {
        return Err(UpdateError::Http(format!("下載失敗：{}", resp.status())));
    }

    let total = resp.content_length();
    let mut file = fs::File::create(dest).map_err(UpdateError::from)?;
    let mut downloaded: u64 = 0;
    let mut last_report = Instant::now();
    const REPORT_INTERVAL: Duration = Duration::from_millis(500);

    while let Some(chunk) = resp.chunk().await.map_err(UpdateError::from)? {
        file.write_all(&chunk).map_err(UpdateError::from)?;
        downloaded += chunk.len() as u64;

        // 節流報告進度：每 500 ms 印一次，避免刷頻過快干擾終端。
        if last_report.elapsed() >= REPORT_INTERVAL {
            match total {
                Some(total_size) => {
                    let pct = downloaded * 100 / total_size.max(1);
                    eprintln!("\rommd update 下載中：{downloaded}/{total_size} bytes ({pct}%)");
                }
                None => eprintln!("\rommd update 下載中：{downloaded} bytes"),
            }
            last_report = Instant::now();
        }
    }
    file.sync_all().map_err(UpdateError::from)?;
    eprintln!(); // 結束進度列，換行
    Ok(())
}

/// 驗證檔案的 SHA-256 雜湊值（NFR-072-01）。
fn verify_sha256(path: &Path, expected: &str) -> Result<(), UpdateError> {
    let data = fs::read(path).map_err(UpdateError::from)?;
    let mut hasher = sha2::Sha256::new();
    hasher.update(&data);
    let actual = format!("{:x}", hasher.finalize());
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(UpdateError::ChecksumMismatch {
            expected: expected.to_string(),
            actual,
        })
    }
}

/// 原子替換：現行執行檔更名為 `.prev` 備份，暫存檔更名為現行執行檔。
/// 中途失敗時盡量保留現行執行檔（NFR-072-02、FR-072-05）。
fn atomic_replace_with_backup(exe: &Path, temp: &Path, prev: &Path) -> Result<(), UpdateError> {
    // 將現行執行檔更名為 .prev 備份（既有 .prev 會被覆寫，只保留一組）。
    if let Err(e) = fs::rename(exe, prev) {
        // rename 失敗（例如權限不足）：不碰觸現行檔，回報錯誤。
        return Err(UpdateError::Io(e));
    }

    // 將暫存檔更名為現行執行檔。若此步驟失敗，現行檔已在 .prev，嘗試還原。
    if let Err(e) = fs::rename(temp, exe) {
        let _ = fs::rename(prev, exe);
        return Err(UpdateError::Io(e));
    }

    // fsync 父目錄，使更名持久化。
    if let Some(dir) = exe.parent() {
        if let Ok(f) = fs::File::open(dir) {
            let _ = f.sync_all();
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests;
