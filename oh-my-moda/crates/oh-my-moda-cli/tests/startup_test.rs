use dirs::home_dir;
use oh_my_moda_cli::startup::download_startup_file;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

#[tokio::test]
#[ignore]
async fn test_download_startup_file() {
    // 測試下載功能（使用 mock server 或本地測試檔案）
    // 這裡僅示範結構，實際測試需替換為真實 URL 或 mock
    if let Err(e) = download_startup_file().await {
        panic!("Download failed: {}", e);
    }

    // 驗證檔案存在
    let home = home_dir().unwrap();
    let target_path = home.join(".ommd/startup/data.bin");
    assert!(
        target_path.exists(),
        "Startup file should exist after download"
    );

    // 驗證 SHA256（替換為預期值）
    let file_bytes = fs::read(target_path).unwrap();
    let mut hasher = Sha256::new();
    hasher.update(&file_bytes);
    let result = format!("{:x}", hasher.finalize());
    assert_eq!(
        result, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "SHA256 mismatch"
    );
}
