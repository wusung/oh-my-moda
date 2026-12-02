use anyhow::{Context, Result};
use reqwest::Client;
use sha2::{Sha256, Digest};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use dirs::home_dir;

const STARTUP_FILE_URL: &str = "https://example.com/startup/data.bin"; // 替換為實際 URL
const EXPECTED_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"; // 替換為實際 SHA256

pub async fn download_startup_file() -> Result<()> {
    let client = Client::new();
    let home = home_dir().context("Failed to get home directory")?;
    let target_dir = home.join(".omd/startup");
    let target_path = target_dir.join("data.bin");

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

    Ok(())
}