use super::*;
use crate::history::{read_history, HistoryEntry, HistoryRecorder};
use serde_json::{json, Value};

fn assert_rfc3339_z(ts: &str) {
    chrono::DateTime::parse_from_rfc3339(ts)
        .unwrap_or_else(|e| panic!("timestamp '{ts}' 應可被 parse_from_rfc3339 解析：{e}"));
    assert!(ts.ends_with('Z'), "timestamp 應以 Z 結尾：{ts}");
}

fn ts_of(line: &str) -> String {
    let v: Value = serde_json::from_str(line).unwrap();
    v["timestamp"]
        .as_str()
        .unwrap_or_else(|| panic!("行應含字串形式的 timestamp：{line}"))
        .to_string()
}

#[test]
fn stamp_utc_millis_z() {
    let line = r#"{"type":"user","text":"hello"}"#;
    let stamped = stamp(line);
    assert_rfc3339_z(&ts_of(&stamped));
    let v: Value = serde_json::from_str(&stamped).unwrap();
    assert_eq!(v["type"], "user");
    assert_eq!(v["text"], "hello");
}

#[test]
fn stamp_keeps_existing_fields() {
    let line = r#"{"type":"assistant","text":"hi","usage":{"input_tokens":1,"output_tokens":2}}"#;
    let stamped = stamp(line);
    let v: Value = serde_json::from_str(&stamped).unwrap();
    assert_rfc3339_z(&ts_of(&stamped));
    assert_eq!(v["usage"]["input_tokens"], 1);
    assert_eq!(v["usage"]["output_tokens"], 2);
}

/// user、injected、assistant（有與沒有用量）、tool_result、`request_usage`、
/// `compact_boundary`、`compact_summary` 都加 timestamp，且仍是有效的 JSON。
#[test]
fn stamp_applies_to_every_line_type() {
    let lines = [
        r#"{"type":"user","text":"hi"}"#,
        r#"{"type":"injected","text":"hi"}"#,
        r#"{"type":"assistant","text":"hi"}"#,
        r#"{"type":"assistant","text":"hi","usage":{"input_tokens":1,"output_tokens":1}}"#,
        r#"{"type":"tool_result","tool_call_id":"c1","content":"ok"}"#,
        r#"{"type":"request_usage","model":"m","usage":{}}"#,
        r#"{"type":"system","subtype":"compact_boundary","trigger":"manual"}"#,
        r#"{"type":"compact_summary","isCompactSummary":true,"text":"S"}"#,
    ];
    for line in lines {
        let stamped = stamp(line);
        let v: Value = serde_json::from_str(&stamped).unwrap();
        assert_rfc3339_z(&ts_of(&stamped));
    }
}

/// 內容含 `}`、引號、換行與中文時，蓋戳後仍是有效的 JSON。
#[test]
fn stamp_survives_special_content() {
    let line = r#"{"type":"user","text":"} \"quotes\" \n中文換行"}"#;
    let stamped = stamp(line);
    let v: Value = serde_json::from_str(&stamped).unwrap();
    assert_rfc3339_z(&ts_of(&stamped));
    assert_eq!(v["text"], "} \"quotes\" \n中文換行");
}

/// 沒有以 `}` 結尾的行不加 timestamp。
#[test]
fn stamp_no_brace_unchanged() {
    assert_eq!(stamp("not json"), "not json");
    assert_eq!(stamp(""), "");
}

/// 紀錄器寫入的每一行都有可解析的 timestamp；讀回的 HistoryEntry 與寫入前相等。
#[test]
fn recorder_lines_have_timestamp_and_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(HistoryEntry::User {
        text: "hello".into(),
    });
    rec.record(HistoryEntry::Injected {
        text: "inj".into(),
    });
    rec.record(HistoryEntry::Assistant {
        thinking: Vec::new(),
        text: "hi".into(),
        usage: Some(Default::default()),
        tool_calls: Vec::new(),
    });
    rec.record(HistoryEntry::ToolResult {
        tool_call_id: "c1".into(),
        content: "ok".into(),
        is_error: false,
    });
    let lines: Vec<String> = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(lines.len(), 4);
    for line in &lines {
        assert_rfc3339_z(&ts_of(line));
    }
    let back = read_history(&path).unwrap();
    assert_eq!(back.len(), 4);
    assert_eq!(back[0], HistoryEntry::User {
        text: "hello".into(),
    });
    assert!(matches!(&back[2], HistoryEntry::Assistant { usage: Some(_), .. }));
}

/// `record_raw`（goal 事件）不加 timestamp；原本的數字 timestamp 保留、能還原。
#[test]
fn goal_event_keeps_numeric_timestamp() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record_raw(&json!({"type":"goal","text":"g","timestamp":1_735_516_800}));
    let line = std::fs::read_to_string(&path).unwrap().trim().to_string();
    let v: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(v["timestamp"], json!(1_735_516_800), "goal 的 timestamp 仍是數字：{line}");
    assert!(!line.contains(r#""timestamp":""#), "goal 行不加上 RFC3339 timestamp：{line}");
    // 讀回時略過非 HistoryEntry 的行，不影響對話注入
    assert!(read_history(&path).unwrap().is_empty());
}

/// 沒有時間戳的舊檔內容完整讀回。
#[test]
fn old_file_without_timestamp_reads_fully() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    std::fs::write(&path, "{\"type\":\"user\",\"text\":\"old\"}\n{\"type\":\"assistant\",\"text\":\"reply\"}\n").unwrap();
    let back = read_history(&path).unwrap();
    assert_eq!(back.len(), 2);
    assert_eq!(back[0], HistoryEntry::User {
        text: "old".into(),
    });
    assert_eq!(back[1], HistoryEntry::Assistant {
        thinking: Vec::new(),
        text: "reply".into(),
        usage: None,
        tool_calls: Vec::new(),
    });
}
