//! `ommd install [options] [target]` — 安裝 Claude Code 原生建置（REQ-102）。
//!
//! 對標 Claude Code `claude install [target]`：自官方發行端
//! （`https://downloads.claude.ai/claude-code-releases`）解析 stable／latest／版本號，
//! 讀 `<version>/manifest.json` 取得本平台 SHA-256，下載
//! `<version>/<platform>/claude` 至 `~/.local/share/claude/versions/<version>`，
//! 驗證後將 `~/.local/bin/claude` 以原子方式指向新版本。
//! 任何步驟失敗都不碰觸現行安裝（NFR-102-02）。

use serde::Deserialize;
use sha2::Digest;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::Duration;

/// 官方發行端（可用 `OMMD_INSTALL_ENDPOINT` 覆寫，供測試與鏡像使用）。
const DEFAULT_ENDPOINT: &str = "https://downloads.claude.ai/claude-code-releases";

/// 版本查詢與 manifest 請求逾時（秒）。
const QUERY_TIMEOUT_SECS: u64 = 30;

/// 二進位下載逾時（秒；原生建置約 200～300 MB）。
const DOWNLOAD_TIMEOUT_SECS: u64 = 1800;

/// 安裝的執行檔名稱（Claude Code 原生建置）。
const INSTALL_BIN_NAME: &str = "claude";

/// 解析完成、可下載的版本。
#[derive(Debug)]
struct Release {
    version: String,
    url: String,
    sha256: String,
}

/// `<version>/manifest.json` 內容（只取用得到的欄位）。
#[derive(Debug, Deserialize)]
struct Manifest {
    platforms: HashMap<String, PlatformEntry>,
}

#[derive(Debug, Deserialize)]
struct PlatformEntry {
    checksum: String,
}

/// 安裝目標版本：stable、latest 或特定版本號。
#[derive(Debug, Clone)]
enum InstallTarget {
    Stable,
    Latest,
    Version(String),
}

impl InstallTarget {
    fn label(&self) -> &str {
        match self {
            InstallTarget::Stable => "stable",
            InstallTarget::Latest => "latest",
            InstallTarget::Version(v) => v,
        }
    }
}

/// 安裝流程錯誤。
#[derive(Debug)]
enum InstallError {
    Http(String),
    Io(io::Error),
    ChecksumMismatch { expected: String, actual: String },
    TargetParse(String),
    NotFound(String),
    Platform(String),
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
            InstallError::TargetParse(msg) => write!(f, "{msg}"),
            InstallError::NotFound(msg) => write!(f, "{msg}"),
            InstallError::Platform(msg) => write!(f, "{msg}"),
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

/// 安裝位置（對標 Claude Code 原生安裝版面）。
#[derive(Debug)]
struct InstallLayout {
    /// `~/.local/share/claude/versions`
    versions_dir: PathBuf,
    /// `~/.local/bin/claude`（symlink 指向 versions_dir/<version>）
    launcher: PathBuf,
}

impl InstallLayout {
    fn from_home() -> Result<Self, InstallError> {
        let home = dirs::home_dir()
            .ok_or_else(|| InstallError::Platform("找不到家目錄（HOME 未設定）".to_string()))?;
        Ok(Self::under(&home))
    }

    fn under(home: &Path) -> Self {
        InstallLayout {
            versions_dir: home.join(".local/share/claude/versions"),
            launcher: home.join(".local/bin").join(INSTALL_BIN_NAME),
        }
    }
}

/// `ommd install [target]` 進入點。
///
/// 呼叫端（`commands/dispatch.rs`）已在 tokio runtime 內，這裡直接 `.await`，
/// 不另建 runtime（另建會 panic：Cannot start a runtime from within a runtime）。
pub(crate) async fn run(args: InstallArgs) {
    let target = match parse_target(&args.target) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("ommd install: {e}");
            process::exit(2);
        }
    };
    let platform = match detect_platform() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("ommd install: {e}");
            process::exit(1);
        }
    };
    let layout = match InstallLayout::from_home() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("ommd install: {e}");
            process::exit(1);
        }
    };

    eprintln!("ommd install: 查詢 Claude Code 版本（{}）…", target.label());
    let release = match fetch_release(&target, &platform).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("ommd install: 無法取得版本資訊：{e}");
            process::exit(1);
        }
    };
    eprintln!("ommd install: 下載 Claude Code {}（{platform}）…", release.version);

    if let Err(e) = apply_install(&release, &layout).await {
        eprintln!("ommd install: 安裝失敗：{e}；現行安裝未變更。");
        process::exit(1);
    }

    println!(
        "ommd install: 已安裝 Claude Code {}（{}）。",
        release.version,
        layout.launcher.display()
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
    !s.is_empty() && s.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// 發行端基礎 URL（`OMMD_INSTALL_ENDPOINT` 覆寫；去掉結尾斜線）。
fn install_endpoint() -> String {
    std::env::var("OMMD_INSTALL_ENDPOINT")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_ENDPOINT.to_string())
        .trim_end_matches('/')
        .to_string()
}

/// 偵測本機平台字串（與官方 manifest 的 key 相同）。
fn detect_platform() -> Result<String, InstallError> {
    let os = match std::env::consts::OS {
        "linux" => "linux",
        "macos" => "darwin",
        other => {
            return Err(InstallError::Platform(format!(
                "不支援的作業系統：{other}（僅支援 linux、macOS）"
            )))
        }
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => return Err(InstallError::Platform(format!("不支援的 CPU 架構：{other}"))),
    };
    let musl = os == "linux"
        && (Path::new("/lib/libc.musl-x86_64.so.1").exists()
            || Path::new("/lib/libc.musl-aarch64.so.1").exists());
    Ok(platform_string(os, arch, musl))
}

fn platform_string(os: &str, arch: &str, musl: bool) -> String {
    if musl {
        format!("{os}-{arch}-musl")
    } else {
        format!("{os}-{arch}")
    }
}

/// 建立帶逾時的 HTTP 客戶端（供版本查詢與二進位下載使用；v0.8.0 基底尚無 oh_my_moda_model::tls::client_builder，此處改用 reqwest 直接建構）。
fn http_client(timeout_secs: u64) -> Result<reqwest::Client, InstallError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(InstallError::from)
}

/// GET 文字內容；404 轉為 NotFound，其他非 2xx 轉為 Http。
async fn get_text(client: &reqwest::Client, url: &str) -> Result<String, InstallError> {
    let resp = client.get(url).send().await?;
    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(InstallError::NotFound(format!("發行端找不到 {url}（404）")));
    }
    if !status.is_success() {
        return Err(InstallError::Http(format!("{url} 回應 {status}")));
    }
    Ok(resp.text().await?)
}

/// 解析目標版本並讀取 manifest，組出下載 URL 與 SHA-256。
async fn fetch_release(target: &InstallTarget, platform: &str) -> Result<Release, InstallError> {
    let client = http_client(QUERY_TIMEOUT_SECS)?;
    let base = install_endpoint();

    let version = match target {
        InstallTarget::Version(v) => v.clone(),
        channel => {
            let body = get_text(&client, &format!("{base}/{}", channel.label())).await?;
            let v = body.trim().to_string();
            if !is_version_prefix(&v) {
                return Err(InstallError::Http(format!(
                    "發行端回傳的 {} 版本格式不正確：{:?}",
                    channel.label(),
                    v.chars().take(80).collect::<String>()
                )));
            }
            v
        }
    };

    let manifest_url = format!("{base}/{version}/manifest.json");
    let manifest_text = get_text(&client, &manifest_url).await.map_err(|e| match e {
        InstallError::NotFound(_) => {
            InstallError::NotFound(format!("Claude Code 版本 {version} 不存在於發行端"))
        }
        other => other,
    })?;
    let manifest: Manifest = serde_json::from_str(&manifest_text)
        .map_err(|e| InstallError::Http(format!("manifest.json 格式錯誤：{e}")))?;
    let entry = manifest.platforms.get(platform).ok_or_else(|| {
        InstallError::NotFound(format!("版本 {version} 未提供平台 {platform} 的建置"))
    })?;

    Ok(Release {
        url: format!("{base}/{version}/{platform}/{INSTALL_BIN_NAME}"),
        sha256: entry.checksum.clone(),
        version,
    })
}

/// 版本字串須以 `數字.數字.數字` 開頭（擋掉 HTML 錯誤頁等內容）。
fn is_version_prefix(s: &str) -> bool {
    let core = s.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() >= 3 && is_version(core) && !s.contains(char::is_whitespace) && !s.contains('/')
}

/// 將 URL 內容下載至指定檔案，並在 stderr 回報進度（NFR-102-01）。
async fn download_to_file(url: &str, dest: &Path) -> Result<(), InstallError> {
    let client = http_client(DOWNLOAD_TIMEOUT_SECS)?;
    let mut resp = client.get(url).send().await?;
    if !resp.status().is_success() {
        return Err(InstallError::Http(format!("下載 {url} 失敗：{}", resp.status())));
    }
    let size = resp.content_length();

    let mut file = fs::File::create(dest)?;
    let mut total: u64 = 0;
    let mut last_pct: Option<u64> = None;
    while let Some(chunk) = resp.chunk().await? {
        file.write_all(&chunk)?;
        total += chunk.len() as u64;
        if let Some(size) = size.filter(|s| *s > 0) {
            let pct = total * 100 / size;
            if last_pct.is_none_or(|p| pct >= p + 10 || (pct == 100 && p != 100)) {
                eprintln!("下載進度：{pct}%（{total}/{size} bytes）");
                last_pct = Some(pct);
            }
        }
    }
    file.sync_all()?;
    eprintln!("下載完成：{total} bytes");
    Ok(())
}

/// 驗證檔案的 SHA-256 雜湊值。
fn verify_sha256(path: &Path, expected: &str) -> Result<(), InstallError> {
    let data = fs::read(path)?;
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

/// 執行安裝：下載到暫存檔 → SHA-256 驗證 → 放入 versions/<version> → 切換 launcher。
/// 驗證前的任何失敗都只清掉暫存檔，不碰觸現行安裝。
async fn apply_install(release: &Release, layout: &InstallLayout) -> Result<(), InstallError> {
    fs::create_dir_all(&layout.versions_dir)?;
    let target_path = layout.versions_dir.join(&release.version);
    let temp_path = layout
        .versions_dir
        .join(format!(".ommd-install-{}-{}.tmp", release.version, process::id()));

    let staged = async {
        download_to_file(&release.url, &temp_path).await?;
        verify_sha256(&temp_path, &release.sha256)?;
        set_executable(&temp_path)?;
        fs::rename(&temp_path, &target_path)?;
        Ok::<(), InstallError>(())
    }
    .await;
    if let Err(e) = staged {
        let _ = fs::remove_file(&temp_path);
        return Err(e);
    }

    switch_launcher(&layout.launcher, &target_path)
}

#[cfg(unix)]
fn set_executable(path: &Path) -> Result<(), InstallError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn set_executable(_path: &Path) -> Result<(), InstallError> {
    Ok(())
}

/// 以「建暫存 symlink → rename 覆蓋」原子切換 launcher；失敗時現行 launcher 不變。
#[cfg(unix)]
fn switch_launcher(launcher: &Path, target: &Path) -> Result<(), InstallError> {
    let dir = launcher.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir)?;
    let temp_link = dir.join(format!(".{INSTALL_BIN_NAME}.ommd-{}.tmp", process::id()));
    let _ = fs::remove_file(&temp_link);
    std::os::unix::fs::symlink(target, &temp_link)?;
    if let Err(e) = fs::rename(&temp_link, launcher) {
        let _ = fs::remove_file(&temp_link);
        return Err(InstallError::Io(e));
    }
    Ok(())
}

#[cfg(not(unix))]
fn switch_launcher(_launcher: &Path, _target: &Path) -> Result<(), InstallError> {
    Err(InstallError::Platform("此平台不支援 ommd install".to_string()))
}

#[cfg(test)]
mod tests;
