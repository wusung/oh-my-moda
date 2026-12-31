//! D-339：`/config` 只顯示設定「有無」，不顯示金鑰值與 HTTP 標頭值。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use crate::d330_support::{pong, Stub};
use serde_json::json;
use std::fs;
use std::path::Path;

const MODEL_NAME: &str = "d339-model";
const MODEL_KEY: &str = "D339-FAKE-MODEL-KEY-0001";
const URL_PASSWORD: &str = "D339-FAKE-URL-PASSWORD";
const HEADER_VALUE: &str = "D339-FAKE-HEADER-0002";
const QUERY: &str = "D339-FAKE-QUERY-0003";

fn settings_json(moda_port: u16) -> serde_json::Value {
    json!({
        "model": {
            "name": MODEL_NAME,
            "endpoint": format!("http://127.0.0.1:{moda_port}/v1"),
            "api_key": MODEL_KEY,
        },
        "hooks": {
            "Stop": [{
                "hooks": [{
                    "type": "http",
                    "url": format!("http://user:{URL_PASSWORD}@127.0.0.1:9/hook?t={QUERY}"),
                    "headers": { "X-D339-Header": HEADER_VALUE },
                }]
            }]
        },
    })
}

/// 移除 ANSI 控制序列、控制字元與所有空白：終端折行與捲動不影響比對。
fn flat(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    let mut out = String::new();
    let mut bytes = s.bytes().peekable();
    while let Some(b) = bytes.next() {
        if b == 0x1b {
            if bytes.peek() == Some(&b'[') {
                bytes.next();
                while let Some(&b) = bytes.peek() {
                    bytes.next();
                    if b.is_ascii() && (0x40..=0x7e).contains(&b) {
                        break;
                    }
                }
            }
            continue;
        }
        if !b.is_ascii_control() {
            out.push(b as char);
        }
    }
    out.split_whitespace().collect::<Vec<&str>>().join("")
}

#[test]
fn config_does_not_print_secret_values() {
    let sb = Sandbox::new();
    let _stub = Stub::start(pong);
    sb.settings(settings_json(_stub.port));

    let mut term = Term::start(&sb, _stub.port, (120, 40), &[]);
    term.send("/config\r");
    term.wait("輸出 X-D339-Header", |s| {
        s.all().iter().any(|line| line.contains("X-D339-Header"))
    });
    let screen = flat(&term.raw());
    assert!(screen.contains("<secret>"), "畫面：{screen}");
    assert!(screen.contains("X-D339-Header"), "畫面：{screen}");
    assert!(screen.contains(MODEL_NAME), "畫面：{screen}");
    for secret in [MODEL_KEY, URL_PASSWORD, HEADER_VALUE, QUERY] {
        assert!(!screen.contains(secret), "洩漏 {secret}，畫面：{screen}");
    }
    // 畫面由同樣的處理方式找到 X-D339-Header，說明折行處理有效。

    term.send("/exit\r");
    drop(term);

    // 沙盒會話目錄不得殘留任何假值。
    let mut hits = 0;
    let sessions = sb.path("sessions");
    if sessions.is_dir() {
        collect_matches(&sessions, &mut hits);
    }
    assert_eq!(hits, 0, "會話目錄殘留機密");
}

fn collect_matches(dir: &Path, hits: &mut usize) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_matches(&path, hits);
            } else if let Ok(content) = fs::read_to_string(&path) {
                for secret in [MODEL_KEY, URL_PASSWORD, HEADER_VALUE, QUERY] {
                    *hits += content.matches(secret).count();
                }
            }
        }
    }
}
