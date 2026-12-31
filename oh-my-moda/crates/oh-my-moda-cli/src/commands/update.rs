//! `ommd update` / `ommd upgrade` — 客戶端自我更新（REQ-072 第一階段）。
//!
//! 查詢 `OMMD_UPDATE_ENDPOINT` 指定的發佈端，與目前版本比較；有新版且為原生安裝時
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

mod replace;
pub(crate) mod version;

use replace::{TempFile, atomic_replace_with_backup, clear_stale_temps, clear_current_temp, install_sigint_handler, prepare_new_binary, set_current_temp};
use version::version_lt;

/// 舊版執行檔備份副檔名。
const PREV_BACKUP_SUFFIX: &str = ".prev";

/// 沒有設定發佈端時，請使用者手動下載的頁面。
const RELEASES_URL: &str = "https://github.com/wusung/oh-my-moda/releases";

/// 網路逾時（FR-072-09）。下載不設總時間上限，只限制連線與持續無資料的時間。
struct Timeouts {
    /// 版本查詢的總時間。
    query: Duration,
    /// 下載的連線時間。
    connect: Duration,
    /// 下載持續沒有收到資料的時間。
    idle: Duration,
}

const TIMEOUTS: Timeouts = Timeouts {
    query: Duration::from_secs(10),
    connect: Duration::from_secs(10),
    idle: Duration::from_secs(30),
};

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

/// 更新流程的成功結果。
#[derive(Debug, PartialEq)]
enum Outcome {
    UpToDate,
    Updated { version: String },
    /// 新版高於組織允許的上限，不更新（REQ-340 FR-340-04）。
    AboveMaximum { version: String, maximum: String },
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
    /// reqwest 的訊息不含底層原因（逾時、連線被拒等），逐層附上。
    fn from(e: reqwest::Error) -> Self {
        let mut msg = e.to_string();
        let mut source = std::error::Error::source(&e);
        while let Some(cause) = source {
            msg.push_str(&format!("：{cause}"));
            source = cause.source();
        }
        UpdateError::Http(msg)
    }
}

/// `ommd update` / `ommd upgrade` 進入點（別名）。
pub(crate) async fn run() {
    install_sigint_handler();

    if let InstallMethod::PackageManager { hint } = detect_install_method() {
        println!("{hint}");
        return;
    }

    let current = ommd_version();
    let Some(endpoint) = update_endpoint() else {
        eprintln!("ommd update: 此版本不提供自動更新（目前版本 {current}）。請到 {RELEASES_URL} 下載新版。");
        process::exit(1);
    };

    let result = match std::env::current_exe() {
        Ok(exe) => update_exe(&exe, current, &endpoint, &TIMEOUTS).await,
        Err(e) => Err(e.into()),
    };
    match result {
        Ok(Outcome::UpToDate) => println!("ommd 已是最新版本 ({current})，不做任何修改。"),
        Ok(Outcome::Updated { version }) => println!("ommd 已更新 {current} → {version}。"),
        Ok(Outcome::AboveMaximum { version, maximum }) => {
            println!("最新版本 {version} 高於組織允許的最高版本 {maximum}，不更新（目前版本 {current}）。");
        }
        Err(e) => {
            eprintln!("ommd update: 更新失敗：{e}；現行安裝未變更。");
            process::exit(1);
        }
    }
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
    if let Ok(output) = oh_my_moda_config::env::subprocess::sensitive_command("brew").arg("--prefix").output() {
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

/// 發佈端「latest」端點（`OMMD_UPDATE_ENDPOINT`）；未設或為空時沒有預設值（FR-072-06）。
fn update_endpoint() -> Option<String> {
    std::env::var("OMMD_UPDATE_ENDPOINT").ok().filter(|v| !v.trim().is_empty())
}

/// 查詢、比較版本，有新版時更新 `exe`。任何錯誤都不改動 `exe`。
async fn update_exe(exe: &Path, current: &str, endpoint: &str, timeouts: &Timeouts) -> Result<Outcome, UpdateError> {
    let latest = fetch_latest(endpoint, timeouts).await?;
    if !version_lt(current, &latest.version).map_err(UpdateError::VersionParse)? {
        return Ok(Outcome::UpToDate);
    }
    if let Some(maximum) = crate::setup::version_gate::maximum() {
        if version_lt(&maximum, &latest.version).map_err(UpdateError::VersionParse)? {
            return Ok(Outcome::AboveMaximum { version: latest.version, maximum });
        }
    }
    apply_update(exe, &latest, timeouts).await?;
    Ok(Outcome::Updated { version: latest.version })
}

/// 向發佈端查詢最新可用版本。
async fn fetch_latest(endpoint: &str, timeouts: &Timeouts) -> Result<LatestRelease, UpdateError> {
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(timeouts.query)
        .build()
        .map_err(UpdateError::from)?;

    let resp = client.get(endpoint).send().await.map_err(UpdateError::from)?;
    if !resp.status().is_success() {
        return Err(UpdateError::Http(format!("發佈端回應 {}", resp.status())));
    }
    resp.json().await.map_err(UpdateError::from)
}

/// 執行更新：下載、SHA-256 驗證、設定權限、原子替換並保留 `.prev` 備份。
async fn apply_update(exe: &Path, latest: &LatestRelease, timeouts: &Timeouts) -> Result<(), UpdateError> {
    let dir = exe.parent().unwrap_or(Path::new("."));
    // 更新開始時清除同目錄中 PID 已不存在的舊暫存檔；不動正在執行的另一個更新。
    clear_stale_temps(dir)?;

    let mut prev = exe.as_os_str().to_owned();
    prev.push(PREV_BACKUP_SUFFIX);

    // 暫存檔與執行檔同目錄（同一檔案系統，rename 才具原子性）；失敗時由 TempFile 刪除。
    let temp = TempFile::beside(exe, "new");
    set_current_temp(temp.path());
    download_to_file(&latest.url, temp.path(), timeouts).await?;
    verify_sha256(temp.path(), &latest.sha256)?;
    prepare_new_binary(exe, temp.path())?;
    atomic_replace_with_backup(exe, temp.path(), Path::new(&prev))?;
    // 暫存檔已被 rename 消耗，解除註冊。
    clear_current_temp();
    Ok(())
}

/// 將 URL 內容下載至指定檔案，並在下載時顯示進度（NFR-105-01）。
async fn download_to_file(url: &str, dest: &Path, timeouts: &Timeouts) -> Result<(), UpdateError> {
    let client = oh_my_moda_model::tls::client_builder()
        .connect_timeout(timeouts.connect)
        .read_timeout(timeouts.idle)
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

#[cfg(test)]
mod tests;
