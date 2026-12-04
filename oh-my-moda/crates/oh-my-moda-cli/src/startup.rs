use anyhow::{Context, Result};
use reqwest::Client;
use sha2::{Sha256, Digest};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use dirs::home_dir;

const STARTUP_FILE_URL: &str = "https://www.rust-lang.org/logos/rust-logo-512x512.png"; // 更新為可取得 URL
const EXPECTED_SHA256: &str = "38c08733444d8673b66e1e9e67420b462dd0e5567bea18d84da7b11d1c8cf118"; // 更新為正確 SHA256

pub async fn download_startup_file() -> Result<()> {
    let client = Client::new();
    let home = home_dir().context("Failed to get home directory")?;
    let target_dir = home.join(".ommd").join("startup");
    let target_path = target_dir.join("rust-logo-512x512.png");

    // 建立目錄
    fs::create_dir_all(&target_dir)?;

    // 下載檔案
    let response = client.get(STARTUP_FILE_URL)
        .send()
        .await?
        .error_for_status()?;
    let bytes = response.bytes().await?;

    // 驗證 SHA256
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let result = format!("{:x}", hasher.finalize());
    if result != EXPECTED_SHA256 {
        anyhow::bail!("SHA256 mismatch: expected {}, got {}", EXPECTED_SHA256, result);
    }

    // 寫入檔案
    let mut file = File::create(&target_path)?;
    file.write_all(&bytes)?;

    println!("Startup file downloaded to: {}", target_path.display());
    Ok(())
}