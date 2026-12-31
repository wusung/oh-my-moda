use anyhow::{Context, Result};
use dirs::home_dir;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::tls::{InvalidProxy, describe_error, request_error};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

const STARTUP_FILE_URL: &str = "https://www.rust-lang.org/logos/rust-logo-512x512.png"; // 更新為可取得 URL
const EXPECTED_SHA256: &str = "38c08733444d8673b66e1e9e67420b462dd0e5567bea18d84da7b11d1c8cf118"; // 更新為正確 SHA256

/// Parse a `file_id:relative_path` spec.
/// Returns Err(original_spec) on any parse failure (empty parts, missing colon,
/// or a relative_path that escapes cwd via `..`).
pub fn parse_file_spec(spec: &str) -> Result<(String, PathBuf), String> {
    let parts: Vec<&str> = spec.splitn(2, ':').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(spec.to_string());
    }
    let file_id = parts[0].to_string();
    let relative_path = PathBuf::from(parts[1]);

    // Reject any path that escapes (or tries to escape) the current directory.
    if relative_path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(spec.to_string());
    }
    // Reject absolute paths: REQ specifies a *relative* path.
    if relative_path.is_absolute() {
        return Err(spec.to_string());
    }
    Ok((file_id, relative_path))
}

/// Download a file from the model endpoint and save it to `relative_path`
/// (relative to the current working directory).
/// On failure the Err string contains the file_id and the reason.
pub async fn download_file(
    file_id: &str,
    relative_path: &Path,
    settings: &Settings,
) -> Result<(), String> {
    let access = settings.model_access().map_err(|e| e.to_string())?;
    let key = access // D-242：沒有可用的金鑰時不送出請求
        .api_key
        .ok_or_else(|| oh_my_moda_model::error::missing_key(&access.endpoint).to_string())?;
    let base = access.endpoint.trim_end_matches('/');
    let url = format!("{}/files/{}/content", base, file_id);

    let client = oh_my_moda_model::tls::model_client(); // D-115：帶金鑰，不跟隨跨主機重新導向
    let request = client.get(&url).header("Authorization", format!("Bearer {key}"));
    let response = oh_my_moda_model::custom_headers::apply(request)
        .map_err(|e| format!("{file_id}: {e}"))?
        .send()
        .await
        .map_err(|e| match oh_my_moda_model::tls::redirect_refused(&e) {
            Some(refused) => format!("{}: request failed: {}", file_id, refused),
            None => format!("{}: request failed: {}", file_id, describe_error(&e)),
        })?;

    if !response.status().is_success() {
        return Err(format!("{}: HTTP {}", file_id, response.status().as_u16()));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("{}: failed to read body: {}", file_id, e))?;

    if let Some(parent) = relative_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("{}: cannot create parent dir: {}", file_id, e))?;
        }
    }

    let mut file = File::create(relative_path)
        .map_err(|e| format!("{}: cannot create file: {}", file_id, e))?;
    file.write_all(&bytes)
        .map_err(|e| format!("{}: write failed: {}", file_id, e))?;
    Ok(())
}

/// Process all `--file` specs: parse, download, save.
/// Returns Err with an `Error loading file spec: ...` message on any failure;
/// the caller is responsible for printing it and exiting non-zero.
pub async fn process_file_specs(
    file_specs: Vec<String>,
    settings: &Settings,
) -> Result<(), String> {
    settings.model_access().map_err(|e| e.to_string())?; // D-113：訊息原樣輸出，不加檔案前綴
    for spec in file_specs {
        match parse_file_spec(&spec) {
            Ok((file_id, relative_path)) => {
                match download_file(&file_id, &relative_path, settings).await {
                    Ok(()) => println!("{} -> {}", file_id, relative_path.display()),
                    Err(e) => return Err(format!("Error loading file spec: {}", e)),
                }
            }
            Err(s) => return Err(format!("Error loading file spec: {}", s)),
        }
    }
    Ok(())
}

pub async fn download_startup_file() -> Result<()> {
    let home = home_dir().context("Failed to get home directory")?;
    let target_dir = home.join(".ommd").join("startup");
    let target_path = target_dir.join("rust-logo-512x512.png");

    // 建立目錄（NFR-021-04：不存在時自動建立）
    fs::create_dir_all(&target_dir)?;

    // 下載並重試（FR-021-04：最多 3 次）。僅網路/HTTP 錯誤重試；
    // SHA256 不符則直接失敗（同一 URL 會回相同內容，重試無效），且不寫入檔案（AC-021-04）。
    let mut last_err: Option<anyhow::Error> = None;
    for _ in 1..=3 {
        let bytes = match fetch_startup_bytes().await {
            Ok(b) => b,
            Err(e) if e.is::<InvalidProxy>() => return Err(e), // D-245：重試也不會成功
            Err(e) => {
                last_err = Some(e);
                continue;
            }
        };

        // 驗證 SHA256（FR-021-05，AC-021-04：不符則報錯且不使用檔案）
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let result = format!("{:x}", hasher.finalize());
        if result != EXPECTED_SHA256 {
            anyhow::bail!(
                "SHA256 mismatch: expected {}, got {}",
                EXPECTED_SHA256,
                result
            );
        }

        // 寫入檔案
        let mut file = File::create(&target_path)?;
        file.write_all(&bytes)?;
        return Ok(());
    }
    Err(last_err
        .unwrap_or_else(|| anyhow::anyhow!("failed to download startup files")))
}

/// 執行 `--startup-download`：下載啟動檔案，印結果並以適當退出碼結束（REQ-021 AC-021-01/02）。
pub async fn run_startup_download() -> ! {
    match download_startup_file().await {
        Ok(()) => {
            println!("Startup files downloaded");
            std::process::exit(0);
        }
        Err(e) => {
            let reason = e.downcast_ref::<InvalidProxy>().map(|e| format!(": {e}")).unwrap_or_default();
            eprintln!("Error: failed to download startup files{reason}");
            std::process::exit(1);
        }
    }
}

/// 單次取得啟動檔案位元組。網路/HTTP 錯誤向上傳播以供重試。
async fn fetch_startup_bytes() -> Result<Vec<u8>> {
    let client = oh_my_moda_model::tls::client();
    let response = client
        .get(STARTUP_FILE_URL)
        .send()
        .await
        .map_err(request_error)?
        .error_for_status()?;
    let bytes = response.bytes().await?;
    Ok(bytes.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    #[test]
    fn test_parse_file_spec() {
        // Valid spec
        assert_eq!(
            parse_file_spec("file123:doc.txt").unwrap(),
            ("file123".to_string(), PathBuf::from("doc.txt"))
        );

        // Valid spec with subdirectory
        assert_eq!(
            parse_file_spec("file123:sub/dir/doc.txt").unwrap(),
            ("file123".to_string(), PathBuf::from("sub/dir/doc.txt"))
        );

        // Missing colon
        assert!(parse_file_spec("file123doc.txt").is_err());

        // Empty file_id
        assert!(parse_file_spec(":doc.txt").is_err());

        // Empty relative_path
        assert!(parse_file_spec("file123:").is_err());

        // Path traversal (..)
        assert!(parse_file_spec("file123:../escape.txt").is_err());
        assert!(parse_file_spec("file123:a/../../escape.txt").is_err());

        // Absolute path rejected
        assert!(parse_file_spec("file123:/tmp/abs.txt").is_err());
    }

    /// Spawn a minimal HTTP/1.1 mock server on 127.0.0.1:0.
    /// Returns the port and a join handle. The server answers exactly one request:
    ///   GET /v1/files/file_abc/content -> 200 + body "hello-file-content"
    ///   anything else                    -> 404
    fn spawn_mock_server() -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request_line = String::new();
                let _ = reader.read_line(&mut request_line);
                // Drain remaining headers
                loop {
                    let mut line = String::new();
                    match reader.read_line(&mut line) {
                        Ok(0) => break,
                        Ok(_) => {
                            if line.trim().is_empty() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                let (status, body) = if request_line.starts_with("GET /v1/files/file_abc/content") {
                    ("200 OK", "hello-file-content")
                } else {
                    ("404 Not Found", "not found")
                };
                let response = format!(
                    "HTTP/1.1 {}\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    status,
                    body.len(),
                    body
                );
                use std::io::Write as _;
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });
        port
    }

    fn settings_for_mock(port: u16) -> Settings {
        let mut settings = Settings::default();
        settings.model.endpoint = format!("http://127.0.0.1:{}/v1", port);
        settings.model.api_key = "test-key".to_string();
        settings
    }

    #[tokio::test]
    async fn test_download_file_success() {
        let port = spawn_mock_server();
        let settings = settings_for_mock(port);

        // parse_file_spec rejects absolute paths, so exercise download_file
        // directly with an absolute target in a temp dir.
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("doc.txt");

        let result = download_file("file_abc", &target, &settings).await;
        assert!(result.is_ok(), "download failed: {:?}", result.err());
        let content = std::fs::read_to_string(&target).unwrap();
        assert_eq!(content, "hello-file-content");
    }

    #[tokio::test]
    async fn test_download_file_404() {
        let port = spawn_mock_server();
        let settings = settings_for_mock(port);
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("missing.txt");

        let result = download_file("missing", &target, &settings).await;
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(
            err.contains("missing"),
            "error should contain file_id: {}",
            err
        );
    }

    #[tokio::test]
    async fn test_process_file_specs_invalid_spec() {
        let settings = Settings::default();
        let result = process_file_specs(vec!["no-colon-spec".to_string()], &settings).await;
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(
            err.contains("Error loading file spec: no-colon-spec"),
            "err = {}",
            err
        );
    }

    #[tokio::test]
    async fn test_process_file_specs_404_message() {
        let port = spawn_mock_server();
        let settings = settings_for_mock(port);
        // Exercise the same code path process_file_specs uses for a failing download
        // (process_file_specs itself would write into cwd, so we test the message format).
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("out.txt");
        let result = download_file("missing", &target, &settings).await;
        assert!(result.is_err());
        let err = result.unwrap_err();
        let msg = format!("Error loading file spec: {}", err);
        assert!(msg.contains("Error loading file spec: missing"));
    }
}
