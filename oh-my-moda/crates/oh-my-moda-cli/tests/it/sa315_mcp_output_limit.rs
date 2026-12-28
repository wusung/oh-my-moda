//! SA-315（REQ-294 AC-294-07）：MCP 工具結果過長時存檔或只留頭尾。
#![cfg(target_os = "linux")]

use crate::sa314_support::{call, id_of, saved_path, Env, Run};
use serde_json::{json, Value};

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

/// 設好 `t` 伺服器的環境；`declared` 是工具宣告的字元上限。
fn mcp_env(declared: Option<&str>) -> Env {
    let env = Env::new().permission("allow", "mcp__t");
    let mut server = json!({"type": "stdio", "command": "python3", "args": ["-I", FAKE]});
    if let Some(chars) = declared {
        server["env"] = json!({"FAKE_MCP_MAX_RESULT_CHARS": chars});
    }
    std::fs::write(env.at("home/.claude.json"), json!({"mcpServers": {"t": server}}).to_string()).unwrap();
    env
}

/// 成功結果第 `i` 個的第一個文字區塊。
fn text(run: &Run, i: usize) -> String {
    let (result, is_error) = run.result(i);
    assert!(!is_error, "{result}");
    let result: Value = serde_json::from_str(&result).unwrap();
    result["content"][0]["text"].as_str().unwrap().to_string()
}

/// 模型收到的第 `i` 個結果（完整 JSON）。
fn json_result(run: &Run, i: usize) -> Value {
    serde_json::from_str(&run.result(i).0).unwrap()
}

#[test]
fn ac07_long_result_is_saved() {
    let env = mcp_env(None);
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(60_000)}))]);
    let t = text(&run, 0);
    assert!(t.contains("Output too large"), "{t}");
    assert!(t.contains(&"z".repeat(2_000)) && !t.contains(&"z".repeat(2_001)), "預覽應為 2000 個 z");
    let path = saved_path(&t);
    assert!(path.file_name().unwrap().to_string_lossy().starts_with("mcp__t__echo-"), "{}", path.display());
    assert_eq!(std::fs::read(&path).unwrap(), "z".repeat(60_000).into_bytes());
}

#[test]
fn ac07_result_at_the_limit_is_unchanged() {
    let env = mcp_env(None);
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(50_000)}))]);
    assert_eq!(text(&run, 0), "z".repeat(50_000));
    assert!(env.saved_files().is_empty());
}

#[test]
fn ac07_declared_size_raises_the_limit() {
    let env = mcp_env(Some("200000"));
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(60_000)}))]);
    assert_eq!(text(&run, 0), "z".repeat(60_000));
    assert!(env.saved_files().is_empty());

    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(200_001)}))]);
    assert!(text(&run, 0).contains("Output too large"));
    assert_eq!(env.saved_files().len(), 1);
}

#[test]
fn ac07_long_error_keeps_both_ends() {
    let env = mcp_env(None);
    let run = env.print(&[], vec![call("mcp__t__fail", json!({"text": "中".repeat(60_000)}))]);
    let (result, is_error) = run.result(0);
    assert!(is_error, "{result}");
    assert!(result.contains("[50000 characters truncated]"), "{result}");
    assert_eq!(result.matches('中').count(), 10_000);
    assert!(env.saved_files().is_empty());
}

#[test]
fn token_variable_lowers_the_limit() {
    let env = mcp_env(None).var("MAX_MCP_OUTPUT_TOKENS", "100");
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(1_000)}))]);
    assert!(text(&run, 0).contains("Output too large"));
    assert_eq!(env.saved_files().len(), 1);

    // 含圖片時不受 token 上限限制。
    let env = mcp_env(None).var("MAX_MCP_OUTPUT_TOKENS", "100");
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(1_000), "image": true}))]);
    assert_eq!(text(&run, 0), "z".repeat(1_000));
    assert!(env.saved_files().is_empty());
}

#[test]
fn image_is_kept_when_text_is_saved() {
    let env = mcp_env(None);
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(60_000), "image": true}))]);
    assert!(text(&run, 0).contains("Output too large"));
    let content = json_result(&run, 0)["content"].clone();
    assert_eq!(content.as_array().unwrap().len(), 2, "{content}");
    assert_eq!(content[1]["type"], "image");
    assert_eq!(env.saved_files().len(), 1);
}

#[test]
fn structured_content_is_limited() {
    let env = mcp_env(None);
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(60_000), "structured": true}))]);
    let result = json_result(&run, 0);
    assert!(text(&run, 0).contains("Output too large"));
    assert!(result.get("structuredContent").is_none(), "{result}");
    assert_eq!(env.saved_files().len(), 1);

    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "z".repeat(1_000), "structured": true}))]);
    assert_eq!(json_result(&run, 0)["structuredContent"], json!({"data": "z".repeat(1_000)}));
    assert_eq!(env.saved_files().len(), 1);
}

#[test]
fn ac10_unwritable_directory_gives_an_excerpt() {
    use std::os::unix::fs::PermissionsExt;
    let env = mcp_env(None);
    let id = "3b0f7a52-6f0e-4a8e-9b57-0d3c1c5a0002";
    let dir = env.at("sessions").join(id).join("tool-results");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).unwrap();
    let body = format!("HEAD{}TAIL", "x".repeat(200_000));
    let run = env.print(&["--session-id", id], vec![call("mcp__t__echo", json!({"text": body})), call("mcp__t__echo", json!({"text": "next"}))]);
    let t = text(&run, 0);
    assert!(!run.result(0).1);
    assert!(t.contains("could not be saved") && t.contains("HEAD") && t.contains("TAIL"), "{}", t.chars().take(300).collect::<String>());
    assert_eq!(text(&run, 1), "next");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    env.assert_no_temp_files();
}

#[test]
fn ac11_multibyte_result_is_never_cut_inside_a_character() {
    let env = mcp_env(None);
    let run = env.print(&[], vec![call("mcp__t__echo", json!({"text": "中".repeat(200_000)}))]);
    let t = text(&run, 0);
    assert!(t.contains(&"中".repeat(2_000)) && !t.contains(&"中".repeat(2_001)), "預覽應為 2000 個中");
    assert!(!t.contains('\u{FFFD}'));
    assert_eq!(std::fs::read_to_string(saved_path(&t)).unwrap(), "中".repeat(200_000));
}

#[test]
fn transcript_and_stream_json_hold_the_replacement() {
    let env = mcp_env(None);
    let run = env.print(&["--output-format", "stream-json", "--verbose"], vec![call("mcp__t__echo", json!({"text": "z", "repeat": 60_000}))]);
    let t = text(&run, 0);
    let session = id_of(&saved_path(&t));
    let transcript = std::fs::read_to_string(env.at("sessions").join(format!("{session}.messages.jsonl"))).unwrap();
    for (what, log) in [("transcript", &transcript), ("stream-json", &run.stdout)] {
        assert!(log.contains("Full output saved to") && !log.contains(&"z".repeat(2_001)), "{what}");
    }
}
