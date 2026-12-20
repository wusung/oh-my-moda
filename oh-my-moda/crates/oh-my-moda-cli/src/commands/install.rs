//! `ommd install [options] [target]` — 安裝 Claude Code 原生建置（REQ-102）。
//!
//! 使用 [target] 選擇版本（穩定、最新或特定版本號），下載並安裝
//! Claude Code 原生建置；安裝過程顯示進度，失敗時提供明確錯誤訊息，
//! 並採「完整換新或完整保留舊」策略，不留損毀安裝。

use serde::Deserialize;
use sha2::Digest;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process;
use std::time::Duration;

/// 下載與版本查詢請求的逾時（秒；NFR-102-02 建議給足網路餘量）。
const DOWNLOAD_TIMEOUT_SECS: u64 = 30;

/// 舊版執行檔備份副檔名。
const PREV_BACKUP_SUFFIX: &str = ".prev";

/// 安裝的目標執行檔名稱（Claude Code 原生建置）。
const INSTALL_BIN_NAME: &str = "claude";

/// 發佈端回傳的版本資訊。
#[derive(Debug, Deserialize)]
struct Release {
    version: String,
    url: String,
    sha256: String,
}

/// 安裝目標版本：stable、latest 或特定版本號。
#[derive(Debug, Clone)]
enum InstallTarget {
    Stable,
    Latest,
    Version(String),
}

/// 安裝流程錯誤。
#[derive(Debug)]
enum InstallError {
    Http(String),
    Io(io::Error),
    ChecksumMismatch { expected: String, actual: String },
    TargetParse(String),
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InstallError::Http(msg) => write!(f, "網路錯誤：{msg}"),
            InstallError::Io(e) => write!(f, "IO 錯誤：{e}"),
            InstallError::ChecksumMismatch { expected, actual } => write!(
                f,
                "SHA-256 校驗不符（預期 {expected}，實際 {actual}）"
            ),
            InstallError::TargetParse(msg) => write!(f, "目標解析錯誤：{msg}"),
        }
    }
}

impl From<io::Error> for InstallError {
    fn from(e: io::Error) -> Self {
        InstallError::Io(e)
    }
}

impl From<reqwest::Error> for InstallError {
    fn from(e: reqwest::Error) -> Self {
        InstallError::Http(e.to_string())
    }
}

/// `ommd install [target]` 參數。
#[derive(Debug, clap::Args)]
pub(crate) struct InstallArgs {
    /// 要安裝的版本：stable、latest 或特定版本號（如 1.2.3）。
    #[arg(value_name = "TARGET", default_value = "stable")]
    target: String,
}

/// `ommd install [target]` 進入點（同步入口，內部以 tokio 執行下載與安裝）。
pub(crate) fn run(args: InstallArgs) {
    let target = match parse_target(&args.target) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("ommd install: {e}");
            process::exit(2);
        }
    };

    let runtime = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("ommd install: 無法啟動執行階段：{e}");
            process::exit(1);
        }
    };

    let release = match runtime.block_on(fetch_release(&target)) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("ommd install: 無法取得版本資訊：{e}");
            process::exit(1);
        }
    };

    if let Err(e) = runtime.block_on(apply_install(&release)) {
        eprintln!("ommd install: 安裝失敗：{e}；現行安裝未變更。");
        process::exit(1);
    }

    println!(
        "ommd install: 已安裝 Claude Code {}（來源：{}）。",
        release.version, release.url
    );
}

/// 解析使用者給定的 target 字串為 InstallTarget。
fn parse_target(s: &str) -> Result<InstallTarget, InstallError> {
    match s {
        "stable" => Ok(InstallTarget::Stable),
        "latest" => Ok(InstallTarget::Latest),
        other if is_version(other) => Ok(InstallTarget::Version(other.to_string())),
        _ => Err(InstallError::TargetParse(format!(
            "未知的目標 '{s}'：請使用 stable、latest 或版本號（如 1.2.3）"
        ))),
    }
}

/// 驗證字串是否為純數字與點組成的版本號（至少一段，每段非空且全數字）。
fn is_version(s: &str) -> bool {
    let mut parts = s.split('.');
    let first = parts.next();
    if first.is_none() || first.unwrap().is_empty() {
        return false;
    }
    parts.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        && first.unwrap().bytes().all(|b| b.is_ascii_digit())
}

/// 發佈端基礎 URL（可透過 `OMMD_INSTALL_ENDPOINT` 覆寫，以利測試與部署）。
fn install_endpoint() -> String {
    std::env::var("OMMD_INSTALL_ENDPOINT")
        .unwrap_or_else(|_| "https://api.oh-my-moda.dev/v1/install".to_string())
}

/// 根據目標組建查詢 URL。
fn release_url(target: &InstallTarget) -> String {
    let base = install_endpoint();
    match target {
        InstallTarget::Stable => format!("{base}/stable"),
        InstallTarget::Latest => format!("{base}/latest"),
        InstallTarget::Version(v) => format!("{base}/{v}"),
    }
}

/// 向發佈端查詢指定目標的版本資訊（NFR-102-02：30 秒逾時）。
async fn fetch_release(target: &InstallTarget) -> Result<Release, InstallError> {
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .build()
        .map_err(InstallError::from)?;

    let url = release_url(target);
    let resp = client.get(&url).send().await.map_err(InstallError::from)?;
    let status = resp.status();
    let release: Release = resp.json().await.map_err(InstallError::from)?;

    if !status.is_success() {
        return Err(InstallError::Http(format!("發佈端回應 {status}")));
    }
    Ok(release)
}

/// 將 URL 內容下載至指定檔案，並在 stderr 回報進度（NFR-102-01）。
async fn download_to_file(url: &str, dest: &Path) -> Result<(), InstallError> {
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .build()
        .map_err(InstallError::from)?;

    let mut resp = client.get(url).send().await.map_err(InstallError::from)?;
    if !resp.status().is_success() {
        return Err(InstallError::Http(format!("下載失敗：{}", resp.status())));
    }

    let mut file = fs::File::create(dest).map_err(InstallError::from)?;
    let mut total: u64 = 0;
    while let Some(chunk) = resp.chunk().await.map_err(InstallError::from)? {
        file.write_all(&chunk).map_err(InstallError::from)?;
        total += chunk.len() as u64;
        let _ = writeln!(io::stderr(), "\r下載進度：{total} bytes");
    }
    file.sync_all().map_err(InstallError::from)?;
    let _ = writeln!(io::stderr());
    Ok(())
}

/// 驗證檔案的 SHA-256 雜湊值（NFR-102-01）。
fn verify_sha256(path: &Path, expected: &str) -> Result<(), InstallError> {
    let data = fs::read(path).map_err(InstallError::from)?;
    let mut hasher = sha2::Sha256::new();
    hasher.update(&data);
    let actual = format!("{:x}", hasher.finalize());
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(InstallError::ChecksumMismatch {
            expected: expected.to_string(),
            actual,
        })
    }
}

/// 執行安裝：下載、SHA-256 驗證、原子替換並保留 `.prev` 備份。
/// 任何失敗都不會碰觸現行安裝（NFR-102-02）。
async fn apply_install(release: &Release) -> Result<(), InstallError> {
    let exe = std::env::current_exe().map_err(InstallError::from)?;
    let exe_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let install_path = exe_dir.join(INSTALL_BIN_NAME);
    let prev_path = exe_dir.join(format!("{INSTALL_BIN_NAME}{PREV_BACKUP_SUFFIX}"));

    // 下載到同目錄暫存檔（確保 rename 於同一檔案系統，具備原子性）。
    let temp_path = exe_dir.join(format!(".ommd-install-{}.tmp", process::id()));
    download_to_file(&release.url, &temp_path).await?;

    // 驗證失敗時刪除暫存檔，絕不碰觸現行安裝。
    verify_sha256(&temp_path, &release.sha256).map_err(|e| {
        let _ = fs::remove_file(&temp_path);
        e
    })?;

    // 原子替換：現行 → .prev 備份，暫存 → 現行。
    atomic_replace_with_backup(&install_path, &temp_path, &prev_path)?;

    Ok(())
}

/// 原子替換：現行執行檔更名為 `.prev` 備份，暫存檔更名為現行執行檔。
/// 中途失敗時盡量保留現行執行檔。
/// 現行執行檔不存在（首次安裝）時跳過備份步驟，直接將暫存檔更名為現行執行檔。
fn atomic_replace_with_backup(install_path: &Path, temp: &Path, prev: &Path) -> Result<(), InstallError> {
    if install_path.exists() {
        if let Err(e) = fs::rename(install_path, prev) {
            return Err(InstallError::Io(e));
        }
    }

    if let Err(e) = fs::rename(temp, install_path) {
        let _ = fs::rename(prev, install_path);
        return Err(InstallError::Io(e));
    }

    if let Some(dir) = install_path.parent() {
        if let Ok(f) = fs::File::open(dir) {
            let _ = f.sync_all();
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests;
