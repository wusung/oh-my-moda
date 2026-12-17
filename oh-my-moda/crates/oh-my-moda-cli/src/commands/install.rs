//! `ommd install [options] [target]` — 安裝/更新 Claude Code 原生建置（REQ-102）。
//!
//! [target] 為 `stable`、`latest` 或特定版本號（如 `1.2.3`）。下載對應建置、
//! 顯示進度、失敗時給出明確錯誤，並依 REQ-011 儲存安裝後設定。安裝在 Claude
//! 回應佇列中執行（回合結束後）由命令分發層保證；本檔只實作子命令本身。

use crate::*;
use clap::Args;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::Duration;

/// 下載與版本查詢請求的逾時（秒）。
const DOWNLOAD_TIMEOUT_SECS: u64 = 30;
/// 安裝後設定檔名稱（依 REQ-011 儲存於設定層級）。
const INSTALL_SETTINGS_NAME: &str = "install.json";
/// 舊版執行檔備份副檔名。
const PREV_BACKUP_SUFFIX: &str = ".prev";

/// CLI 引數（REQ-102 FR-102-01）。
#[derive(Debug, Args)]
pub(crate) struct InstallArgs {
    /// 目標版本：stable、latest 或特定版本號（如 1.2.3）。預設 latest。
    #[arg(value_name = "TARGET")]
    pub(crate) target: Option<String>,
    /// 安裝目錄（預設：現行執行檔所在目錄）。
    #[arg(long, value_name = "DIR")]
    pub(crate) dir: Option<PathBuf>,
}

/// 安裝目標。
#[derive(Debug, Clone)]
enum InstallTarget {
    Stable,
    Latest,
    Version(String),
}

impl InstallTarget {
    fn parse(s: &str) -> Result<Self, InstallError> {
        match s {
            "stable" => Ok(InstallTarget::Stable),
            "latest" => Ok(InstallTarget::Latest),
            s if !s.trim().is_empty() => Ok(InstallTarget::Version(s.trim().to_string())),
            _ => Err(InstallError::Target(format!(
                "無效的 target '{s}'：須為 stable、latest 或版本號"
            ))),
        }
    }
}

/// 安裝後設定（REQ-011 設定檔層級）。
#[derive(Debug, Serialize, Deserialize)]
struct InstallSettings {
    version: String,
    path: PathBuf,
    installed_at: String,
}

/// 安裝流程錯誤（NFR-102-02：明確錯誤訊息）。
#[derive(Debug)]
enum InstallError {
    Target(String),
    Http(String),
    Io(String),
    ChecksumMismatch { expected: String, actual: String },
    Version(String),
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InstallError::Target(msg) => write!(f, "install: {msg}"),
            InstallError::Http(msg) => write!(f, "install: 網路錯誤：{msg}"),
            InstallError::Io(msg) => write!(f, "install: IO 錯誤：{msg}"),
            InstallError::ChecksumMismatch { expected, actual } => write!(
                f,
                "install: SHA-256 校驗不符（預期 {expected}，實際 {actual}）"
            ),
            InstallError::Version(msg) => write!(f, "install: 版本錯誤：{msg}"),
        }
    }
}

impl From<io::Error> for InstallError {
    fn from(e: io::Error) -> Self {
        InstallError::Io(e.to_string())
    }
}

impl From<reqwest::Error> for InstallError {
    fn from(e: reqwest::Error) -> Self {
        InstallError::Http(e.to_string())
    }
}

/// `ommd install` 進入點（REQ-102）。
pub(crate) async fn run(args: InstallArgs) {
    let target = match args.target.as_deref() {
        None | Some("latest") => InstallTarget::Latest,
        Some("stable") => InstallTarget::Stable,
        Some(s) => match InstallTarget::parse(s) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        },
    };

    let install_dir = args.dir.unwrap_or_else(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
    });

    let version = match resolve_version(&target).await {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            process::exit(1);
        }
    };

    let url = match download_url(&version).await {
        Ok(u) => u,
        Err(e) => {
            eprintln!("{e}");
            process::exit(1);
        }
    };

    if let Err(e) = apply_install(&url, &install_dir).await {
        eprintln!("install {version}: 安裝失敗：{e}；現行安裝未變更。");
        process::exit(1);
    }

    // REQ-011：依設定檔層級儲存安裝後設定。
    if let Err(e) = save_install_settings(&install_dir, &version) {
        eprintln!("install {version}: 安裝完成，但無法儲存設定：{e}");
    }

    println!("install {version}: 已安裝至 {}。", install_dir.display());
}

/// 解析目標版本（stable/latest/版本號 → 實際版本字串）。
async fn resolve_version(target: &InstallTarget) -> Result<String, InstallError> {
    let endpoint = install_endpoint();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .build()
        .map_err(InstallError::from)?;

    let version = match target {
        InstallTarget::Version(v) => v.clone(),
        InstallTarget::Latest | InstallTarget::Stable => {
            let resp = client
                .get(format!("{endpoint}/latest"))
                .send()
                .await
                .map_err(InstallError::from)?;
            let status = resp.status();
            let body: serde_json::Value = resp.json().await.map_err(InstallError::from)?;
            if !status.is_success() {
                return Err(InstallError::Http(format!("查詢版本失敗：{status}")));
            }
            body["version"]
                .as_str()
                .ok_or_else(|| {
                    InstallError::Version("回應中缺少 version 欄位".to_string())
                })?
                .to_string()
        }
    };

    Ok(version)
}

/// 下載基礎 URL（可透過 `OMMD_INSTALL_ENDPOINT` 覆寫，以利測試）。
fn install_endpoint() -> String {
    std::env::var("OMMD_INSTALL_ENDPOINT")
        .unwrap_or_else(|_| "https://api.oh-my-moda.dev/v1/install".to_string())
}

/// 決定指定版本的下載 URL。
async fn download_url(version: &str) -> Result<String, InstallError> {
    let endpoint = install_endpoint();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .build()
        .map_err(InstallError::from)?;

    let resp = client
        .get(format!("{endpoint}/download/{version}"))
        .send()
        .await
        .map_err(InstallError::from)?;
    let status = resp.status();
    let body: serde_json::Value = resp.json().await.map_err(InstallError::from)?;
    if !status.is_success() {
        return Err(InstallError::Http(format!("查詢下載 URL 失敗：{status}")));
    }
    body["url"]
        .as_str()
        .ok_or_else(|| {
            InstallError::Version("回應中缺少 url 欄位".to_string())
        })
        .map(|s| s.to_string())
}

/// 執行安裝：下載、原子替換。
async fn apply_install(url: &str, install_dir: &Path) -> Result<(), InstallError> {
    let exe_name = "ommd";
    let exe_path = install_dir.join(exe_name);
    let prev_path = install_dir.join(format!("{exe_name}{PREV_BACKUP_SUFFIX}"));

    // 下載到同目錄暫存檔（確保 rename 於同一檔案系統，具備原子性）。
    let temp_path = install_dir.join(format!(".ommd-install-{}.tmp", process::id()));
    download_to_file(url, &temp_path).await?;

    // 原子替換：現行 → .prev 備份，暫存 → 現行。
    atomic_replace_with_backup(&exe_path, &temp_path, &prev_path)?;

    Ok(())
}

/// 將 URL 內容下載至指定檔案，下載期間印出進度（NFR-102-01）。
async fn download_to_file(url: &str, dest: &Path) -> Result<(), InstallError> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .build()
        .map_err(InstallError::from)?;

    let mut resp = client.get(url).send().await.map_err(InstallError::from)?;
    if !resp.status().is_success() {
        return Err(InstallError::Http(format!("下載失敗：{}", resp.status())));
    }

    let total = resp.content_length().unwrap_or(0);
    let mut file = fs::File::create(dest).map_err(InstallError::from)?;
    let mut downloaded: u64 = 0;
    while let Some(chunk) = resp.chunk().await.map_err(InstallError::from)? {
        file.write_all(&chunk).map_err(InstallError::from)?;
        downloaded += chunk.len() as u64;
        if total > 0 {
            let pct = downloaded * 100 / total;
            print!("\rinstall: 下載中 {pct}% ({downloaded}/{total} bytes)");
            let _ = io::stdout().flush();
        }
    }
    file.sync_all().map_err(InstallError::from)?;
    if total > 0 {
        println!(); // 換行，結束進度列
    }
    Ok(())
}

/// 原子替換：現行執行檔更名為 `.prev` 備份，暫存檔更名為現行執行檔。
/// 首次安裝現行執行檔不存在時略過備份（REQ-102：安裝或更新皆須成功）。
/// 中途失敗時盡量保留現行執行檔（NFR-102-02）。
fn atomic_replace_with_backup(exe: &Path, temp: &Path, prev: &Path) -> Result<(), InstallError> {
    let has_exe = exe.exists();
    if has_exe {
        if let Err(e) = fs::rename(exe, prev) {
            return Err(InstallError::Io(e.to_string()));
        }
    }
    if let Err(e) = fs::rename(temp, exe) {
        if has_exe {
            let _ = fs::rename(prev, exe);
        }
        return Err(InstallError::Io(e.to_string()));
    }
    if let Some(dir) = exe.parent() {
        if let Ok(f) = fs::File::open(dir) {
            let _ = f.sync_all();
        }
    }
    Ok(())
}

/// 預設設定目錄（依 REQ-011 設定檔層級）。
fn default_config_dir() -> PathBuf {
    dirs::config_dir()
        .map(|d| d.join("oh-my-moda"))
        .unwrap_or_else(|| PathBuf::from(".config/oh-my-moda"))
}

/// 依 REQ-011 儲存安裝後設定（設定檔層級）。
pub(crate) fn save_install_settings(config_dir: &Path, version: &str) -> Result<(), InstallError> {
    fs::create_dir_all(config_dir)
        .map_err(|e| InstallError::Io(e.to_string()))?;
    let settings = InstallSettings {
        version: version.to_string(),
        path: default_config_dir(),
        installed_at: chrono::Utc::now().to_rfc3339(),
    };
    let content = serde_json::to_string_pretty(&settings)
        .map_err(|e| InstallError::Io(e.to_string()))?;
    fs::write(config_dir.join(INSTALL_SETTINGS_NAME), content)
        .map_err(|e| InstallError::Io(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests;
