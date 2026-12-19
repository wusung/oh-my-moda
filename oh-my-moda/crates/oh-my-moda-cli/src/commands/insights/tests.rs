//! Unit tests for `ommd insights` (REQ-082 / FR-082-01～06).

use super::*;
use oh_my_moda_agent::history::{HistoryEntry, HistoryToolCall};
use std::collections::HashSet;
use std::fs::File;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tempfile::tempdir;

fn user_entry(text: &str) -> HistoryEntry {
    HistoryEntry::User { text: text.to_string() }
}

fn assistant_entry(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant { text: text.to_string(), tool_calls: Vec::new() }
}

#[test]
fn is_short_session_detects_short() {
    assert!(is_short_session(&[]));
    assert!(is_short_session(&[user_entry("hi")]));
    assert!(is_short_session(&[user_entry("hi"), assistant_entry("hello")]));
    // 兩條較長訊息且總 token 夠多 → 不過短（超過 50 token 門檻）
    let long = "this is a sufficiently long user message that contains many words and should exceed the short session token threshold easily by itself";
    assert!(!is_short_session(&[user_entry(long), assistant_entry(long)]));
}

#[test]
fn analyze_session_theme_bug() {
    let entries = vec![user_entry("fix this bug, it doesn't work in the code"), assistant_entry("ok")];
    let s = analyze_session("s1", &entries);
    assert_eq!(s.theme, "除錯");
    assert!(!s.friction_points.is_empty());
    assert!(!s.has_tool_calls);
    assert_eq!(s.messages, 2);
}

#[test]
fn analyze_session_theme_code() {
    let entries = vec![user_entry("write a function to sort a list"), assistant_entry("done")];
    let s = analyze_session("s2", &entries);
    assert_eq!(s.theme, "編寫程式碼");
}

#[test]
fn analyze_session_tool_calls_flagged() {
    let entries = vec![
        user_entry("run the tests"),
        HistoryEntry::Assistant {
            text: "running".to_string(),
            tool_calls: vec![HistoryToolCall {
                id: "tc1".to_string(),
                name: "bash".to_string(),
                arguments: serde_json::json!({ "cmd": "cargo test" }),
            }],
        },
    ];
    let s = analyze_session("s3", &entries);
    assert!(s.has_tool_calls);
    assert!(s.suggestions.iter().any(|sug| sug.contains("auto mode")));
}

#[test]
fn aggregate_counts_and_theme_distribution() {
    let sessions = vec![
        SessionAnalysis { id: "a".to_string(), theme: "除錯".to_string(), ..Default::default() },
        SessionAnalysis { id: "b".to_string(), theme: "除錯".to_string(), ..Default::default() },
        SessionAnalysis { id: "c".to_string(), theme: "編寫程式碼".to_string(), ..Default::default() },
    ];
    let report = aggregate(&sessions, 412, false);
    assert_eq!(report.analyzed, 3);
    assert_eq!(report.total, 412);
    assert_eq!(report.theme_distribution.get("除錯"), Some(&2));
    assert_eq!(report.theme_distribution.get("編寫程式碼"), Some(&1));
    assert!(report.auto_mode_estimate.is_none());
    assert!(!report.generated_at.is_empty());
}

#[test]
fn aggregate_auto_mode_estimate() {
    let sessions = vec![
        SessionAnalysis { id: "a".to_string(), has_tool_calls: true, ..Default::default() },
        SessionAnalysis { id: "b".to_string(), has_tool_calls: true, ..Default::default() },
        SessionAnalysis { id: "c".to_string(), has_tool_calls: false, ..Default::default() },
    ];
    let report = aggregate(&sessions, 3, true);
    let est = report.auto_mode_estimate.expect("auto mode 應有估算");
    assert!(est.contains("2 個"));
    // auto mode 啟用但無工具呼叫會話 → 仍給提示但無數字
    let sessions2 = vec![SessionAnalysis { id: "x".to_string(), ..Default::default() }];
    let report2 = aggregate(&sessions2, 1, true);
    assert!(report2.auto_mode_estimate.is_some());
    // auto mode 不可用 → 無估算
    let report3 = aggregate(&sessions, 3, false);
    assert!(report3.auto_mode_estimate.is_none());
}

#[test]
fn generate_html_header_format_ac082_04() {
    let report = InsightsReport {
        analyzed: 200,
        total: 412,
        ..Default::default()
    };
    let html = generate_html(&report);
    assert!(html.contains("200 sessions (412 total)"));
    // NFR-082-02：自包含，無外部資源請求
    assert!(!html.contains("http://"));
    assert!(!html.contains("https://"));
    assert!(html.contains("工作主題分佈"));
    assert!(html.contains("摩擦點"));
    assert!(html.contains("可行建議"));
}

#[test]
fn generate_html_escapes_html() {
    let report = InsightsReport {
        friction_points: vec!["<script>alert('x')</script>".to_string()],
        ..Default::default()
    };
    let html = generate_html(&report);
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;"));
}

#[test]
fn cleanup_old_reports_removes_expired_keeps_recent() {
    let dir = tempdir().unwrap();
    let old_path = dir.path().join("report-old.html");
    let new_path = dir.path().join("report-new.html");
    let other_path = dir.path().join("other.html");
    File::create(&old_path).unwrap();
    File::create(&new_path).unwrap();
    File::create(&other_path).unwrap();
    let forty_days_ago = SystemTime::now() - Duration::from_secs(40 * 86400);
    File::create(&old_path).unwrap().set_modified(forty_days_ago).unwrap();

    cleanup_old_reports(dir.path(), 30).unwrap();

    assert!(!old_path.exists(), "逾期 report 檔應被清理");
    assert!(new_path.exists(), "近期 report 檔應保留");
    assert!(other_path.exists(), "非 report 檔不應被觸動");
}

#[test]
fn cleanup_old_reports_default_days() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("report-x.html");
    File::create(&path).unwrap();
    // 預設 30 天；新檔不應被清理（即使未設 mtime 也是最近）
    cleanup_old_reports(dir.path(), DEFAULT_CLEANUP_DAYS).unwrap();
    assert!(path.exists());
}

#[test]
fn write_report_creates_report_and_timestamped_copy() {
    let dir = tempdir().unwrap();
    write_report("<html>body</html>", dir.path()).unwrap();
    assert!(dir.path().join("report.html").exists(), "report.html 應存在（AC-082-01）");
    let copies: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("report-") && n.ends_with(".html"))
        .collect();
    assert_eq!(copies.len(), 1, "應產生一份帶時間戳副本（AC-082-02）");
    // 連續寫入兩次，report.html 被覆寫、副本累積
    write_report("<html>v2</html>", dir.path()).unwrap();
    let copies2: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("report-") && n.ends_with(".html"))
        .collect();
    assert_eq!(copies2.len(), 2, "兩次執行應出現兩份帶時間戳副本");
    let content = std::fs::read_to_string(dir.path().join("report.html")).unwrap();
    assert_eq!(content, "<html>v2</html>", "最新報告內容應被覆寫");
}

#[test]
fn load_save_analyzed_roundtrip() {
    let dir = tempdir().unwrap();
    let mut set = HashSet::new();
    set.insert("s1".to_string());
    set.insert("s2".to_string());
    save_analyzed(dir.path(), &set).unwrap();
    let loaded = load_analyzed(dir.path());
    assert_eq!(loaded.len(), 2);
    assert!(loaded.contains("s1"));
    assert!(loaded.contains("s2"));
    // 不存在的檔案 → 空集合
    let dir2 = tempdir().unwrap();
    assert!(load_analyzed(dir2.path()).is_empty());
}

#[test]
fn now_timestamp_format() {
    let ts = now_timestamp();
    assert_eq!(ts.len(), 22, "YYYYMMDDTHHMMSS.ffffff 長度為 22");
    assert!(ts.contains('T'));
    assert!(ts.contains('.'));
}

/// 回歸（SA-101 Redo，AC-082-02）：未設 `cleanupPeriodDays` 時保留天數為 30，不可為 0。
#[test]
fn report_retention_days_defaults_to_30_without_setting() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("settings.json");
    fs::write(&path, r#"{"checkpoint": {}}"#).unwrap();
    let src = oh_my_moda_config::settings::SettingsSource { layer: "user".into(), path };
    assert_eq!(report_retention_days(&[src]), Some(DEFAULT_CLEANUP_DAYS));
    assert_eq!(report_retention_days(&[]), Some(DEFAULT_CLEANUP_DAYS));
}

#[test]
fn report_retention_days_reads_top_level_key() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("settings.json");
    fs::write(&path, r#"{"cleanupPeriodDays": 7}"#).unwrap();
    let src = oh_my_moda_config::settings::SettingsSource { layer: "user".into(), path };
    assert_eq!(report_retention_days(&[src]), Some(7));
}

/// 回歸（AC-082-02）：模擬連續兩次執行（清理→寫入）×2，副本須累積為兩份。
#[test]
fn two_runs_keep_two_timestamped_copies() {
    let dir = tempdir().unwrap();
    let days = report_retention_days(&[]).unwrap();
    for body in ["<html>v1</html>", "<html>v2</html>"] {
        cleanup_old_reports(dir.path(), days).unwrap();
        write_report(body, dir.path()).unwrap();
    }
    let copies = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("report-"))
        .count();
    assert_eq!(copies, 2, "連續兩次應保留兩份帶時間戳副本");
    // days == 0 不得清掉任何副本
    cleanup_old_reports(dir.path(), 0).unwrap();
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 3);
}
