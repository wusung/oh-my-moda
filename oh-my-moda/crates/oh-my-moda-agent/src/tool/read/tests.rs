use super::super::ReadTool;
use super::page::number_lines;
use crate::tool::blocking;
use crate::tool::output_limit::{OutputContext, scope};
use crate::tool::output_limit::store::ToolResults;
use crate::tool::Tool;
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::fs;
use std::sync::Arc;
use tempfile::TempDir;

/// 短檔回傳原文；超過輸出上限的讀取在阻塞執行緒內存檔並附摘錄，存檔內容完整。
/// 若阻塞執行緒未還原 output_limit（即拿掉 `enter_blocking`），本測試會失敗，
/// 因為 `number_lines` 在阻塞執行緒內讀不到 `blocking_current()`，不會產生摘錄。
#[tokio::test]
async fn long_read_is_still_saved() {
    let dir = TempDir::new().unwrap();

    // 短檔：原文
    let short = dir.path().join("short.txt");
    fs::write(&short, "hello world").unwrap();

    let tool = ReadTool::new();
    let result = tool.invoke(json!({ "path": short.to_str().unwrap() })).await.unwrap();
    assert_eq!(result["content"], "1\thello world");

    // 長檔：100 KB（在 256 KB 檔案上限內，但超過輸出 token 上限）
    let long = dir.path().join("long.txt");
    let content = "x".repeat(100_000);
    fs::write(&long, &content).unwrap();

    unsafe {
        std::env::set_var("CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS", "10");
    }

    let results = Arc::new(ToolResults::for_session(dir.path(), "s1"));
    let settings = Arc::new(Settings::default());
    let context = OutputContext { settings, results: results.clone() };

    let numbered = scope(context, async {
        let raw = fs::read_to_string(&long).unwrap();
        blocking::run(move |_cancelled| {
            Ok::<_, anyhow::Error>(number_lines(&raw, 1))
        }).await
    }).await.unwrap();

    // 應有摘錄與存檔路徑
    assert!(numbered.contains("saved to:"), "應有存檔路徑，實際：{numbered}");
    assert!(numbered.contains("Output too large"), "應有過長提示，實際：{numbered}");

    // 存檔內容應完整（行號 + Tab + 100 KB 的 x）
    let saved_path = extract_saved_path(&numbered);
    let stored = fs::read_to_string(&saved_path).unwrap();
    let expected = format!("1\t{}", content);
    assert_eq!(stored, expected, "存檔內容應與帶行號的原文完整一致");

    unsafe {
        std::env::remove_var("CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS");
    }
}

/// 沒有輸出上限時，number_lines 回傳完整內容（不存檔、不摘錄）。
/// 確認拿掉 output_limit 帶入時不會產生摘錄（本測試若改為不帶 output_limit 即應失敗）。
#[tokio::test]
async fn number_lines_without_output_limit_returns_full() {
    let content = "x".repeat(100_000);
    let result = number_lines(&content, 1);
    let expected = format!("1\t{}", content);
    assert_eq!(result, expected, "沒有 output_limit 時應回傳完整內容");
}

/// 檔案超過 256 KB 的整檔讀取必須報錯（既有行維持，另立測試）。
#[tokio::test]
async fn over_256kb_read_is_rejected() {
    let dir = TempDir::new().unwrap();
    let long = dir.path().join("long.txt");
    let mut content = String::new();
    for _ in 0..300_000 {
        content.push('x');
    }
    fs::write(&long, &content).unwrap();

    let tool = ReadTool::new();
    let err = tool.invoke(json!({ "path": long.to_str().unwrap() })).await.unwrap_err();
    assert!(
        err.to_string().contains("256 KB"),
        "over-long read must be rejected, got: {err}"
    );
}

fn extract_saved_path(message: &str) -> std::path::PathBuf {
    let marker = "saved to: ";
    let start = message.find(marker).expect("應有 saved to: 路徑") + marker.len();
    let end = message[start..].find('\n').map_or(message.len(), |n| start + n);
    std::path::PathBuf::from(message[start..end].trim())
}
