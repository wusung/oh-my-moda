//! Integration tests for `--plugin-url` support (REQ-045).
//! Uses a local loopback HTTP server so tests are hermetic and do not
//! touch the network.

use oh_my_omda_agent::plugin::{download_plugin_url, validate_plugin_dir};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

/// Build a zip archive in memory.
fn make_zip(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut cursor = std::io::Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut cursor);
        let opts = zip::write::SimpleFileOptions::default();
        for (name, content) in entries {
            zw.start_file(*name, opts).unwrap();
            zw.write_all(content.as_bytes()).unwrap();
        }
        zw.finish().unwrap();
    }
    cursor.into_inner()
}

/// Serve exactly one HTTP response on 127.0.0.1 and return (port, join handle).
fn serve_once(status: &str, body: Vec<u8>) -> (u16, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let status = status.to_string();
    let handle = thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: application/zip\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });
    (port, handle)
}

fn valid_plugin_zip() -> Vec<u8> {
    make_zip(&[(
        "hello-plugin/SKILL.md",
        "---\nname: hello-url-plugin\ndescription: plugin from url\n---\nbody",
    )])
}

#[tokio::test]
async fn valid_url_downloads_and_validates() {
    let (port, server) = serve_once("200 OK", valid_plugin_zip());
    let url = format!("http://127.0.0.1:{port}/plugin.zip");
    let tmp = download_plugin_url(&url).await.expect("download should succeed");
    server.join().unwrap();
    let count = validate_plugin_dir(tmp.path().to_str().unwrap()).expect("plugin should validate");
    assert_eq!(count, 1);
}

#[tokio::test]
async fn invalid_url_is_rejected() {
    let err = download_plugin_url("not a url").await.unwrap_err();
    assert!(err.to_string().contains("invalid URL"), "unexpected error: {err}");
}

#[tokio::test]
async fn unsupported_scheme_is_rejected() {
    let err = download_plugin_url("ftp://example.com/plugin.zip")
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("unsupported URL scheme"),
        "unexpected error: {err}"
    );
}

#[tokio::test]
async fn unreachable_host_reports_network_error() {
    // Bind then drop a listener to obtain a port that is guaranteed closed.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let url = format!("http://127.0.0.1:{port}/plugin.zip");
    let err = download_plugin_url(&url).await.unwrap_err();
    assert!(
        err.to_string().contains("failed to download"),
        "unexpected error: {err}"
    );
}

#[tokio::test]
async fn http_error_status_is_reported() {
    let (port, server) = serve_once("404 Not Found", b"nope".to_vec());
    let url = format!("http://127.0.0.1:{port}/plugin.zip");
    let err = download_plugin_url(&url).await.unwrap_err();
    server.join().unwrap();
    assert!(err.to_string().contains("404"), "unexpected error: {err}");
}

#[tokio::test]
async fn non_zip_body_fails_validation() {
    let (port, server) = serve_once("200 OK", b"this is not a zip archive".to_vec());
    let url = format!("http://127.0.0.1:{port}/plugin.zip");
    let tmp = download_plugin_url(&url).await.expect("download should succeed");
    server.join().unwrap();
    let err = validate_plugin_dir(tmp.path().to_str().unwrap()).unwrap_err();
    assert!(err.to_string().to_lowercase().contains("zip"), "unexpected error: {err}");
}
