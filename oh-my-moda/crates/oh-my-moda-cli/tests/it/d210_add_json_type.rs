//! D-210：`ommd mcp add-json` 的 JSON 只有 `url`、沒有 `type` 時拒絕（結束碼 1、不寫入設定）。
//!
//! 參考 `d207_mcp_server_type.rs` 使用 `Sandbox` 與 user scope `home/.claude.json`。
//! add-json 僅解析並寫入設定，不連線，因此此處用虛擬網址即可。
use serde_json::{json, Value};
use crate::d151_support::Sandbox;

/// 只有 `url`、沒有 `type` → 結束碼 1、stderr 含完整訊息、設定檔沒有該伺服器；
/// 檔案原有的其他伺服器不變。
#[test]
fn d210_url_without_type_rejected() {
    let sb = Sandbox::new();
    sb.user(json!({
        "keep": json!({"type": "stdio", "command": "echo"})
    }));
    let url = "https://example.invalid/mcp";
    let run = sb.run(&[
        "mcp",
        "add-json",
        "-s",
        "user",
        "bad",
        &json!({"url": url}).to_string(),
    ]);
    assert!(!run.ok, "只有 url 應被拒絕：{}", run.all());
    assert!(
        run.stderr.contains(r#"it has a "url" but no "type""#),
        "stderr={}",
        run.stderr
    );
    let message = r#"MCP server 'bad': Invalid configuration: it has a "url" but no "type". Add "type": "http" (or "sse" / "ws")."#;
    assert!(run.stderr.contains(message), "stderr={}", run.stderr);
    let file: Value = serde_json::from_str(&sb.read("home/.claude.json")).unwrap();
    assert!(file["mcpServers"].get("bad").is_none(), "bad 不應寫入：{file}");
    assert_eq!(
        file["mcpServers"]["keep"]["type"], "stdio",
        "原有伺服器不應變"
    );
}

/// `url` 加 `{"type": ""}` 也拒絕。
#[test]
fn d210_empty_type_with_url_rejected() {
    let sb = Sandbox::new();
    // home/.claude.json 要先存在：被拒絕時不會建立設定檔。
    sb.user(json!({"keep": {"type": "stdio", "command": "echo"}}));
    let run = sb.run(&[
        "mcp",
        "add-json",
        "-s",
        "user",
        "n2",
        r#"{"type":"","url":"https://example.invalid/mcp"}"#,
    ]);
    assert!(!run.ok, "空 type 應被拒絕：{}", run.all());
    assert!(
        run.stderr.contains(r#"it has a "url" but no "type""#),
        "stderr={}",
        run.stderr
    );
    let file: Value = serde_json::from_str(&sb.read("home/.claude.json")).unwrap();
    assert!(file["mcpServers"].get("n2").is_none());
}

/// 對照：`type` 為 http／sse／ws 加 `url`，以及只有 `command`、`command` 加 `url`
/// → 成功，寫入的 type 正確。
#[test]
fn d210_typed_and_command_accepted() {
    let sb = Sandbox::new();
    let cases = [
        ("h", json!({"type": "http", "url": "https://example.invalid/mcp"}), "http"),
        ("s", json!({"type": "sse", "url": "https://example.invalid/mcp"}), "sse"),
        ("w", json!({"type": "ws", "url": "ws://example.invalid/mcp"}), "ws"),
        ("c", json!({"command": "true"}), "stdio"),
        ("b", json!({"command": "true", "url": "https://example.invalid/mcp"}), "stdio"),
    ];
    for (name, server, want) in cases {
        let run = sb.run(&[
            "mcp",
            "add-json",
            "-s",
            "user",
            name,
            &server.to_string(),
        ]);
        assert!(run.ok, "{name} 應成功：{}", run.all());
        let file: Value = serde_json::from_str(&sb.read("home/.claude.json")).unwrap();
        assert_eq!(
            file["mcpServers"][name]["type"], want,
            "{name} type 應為 {want}"
        );
    }
}

/// D-207 不變：設定檔中只有 `url` 的伺服器，`ommd mcp get <name>` 仍顯示為 `http`。
#[test]
fn d210_d207_url_only_get_shows_http() {
    let sb = Sandbox::new();
    let url = "https://example.invalid/mcp";
    sb.user(json!({
        "onlyurl": json!({"url": url})
    }));
    let run = sb.run(&["mcp", "get", "onlyurl"]);
    assert!(run.ok, "get onlyurl 應成功：{}", run.all());
    assert!(
        run.stdout.contains("  傳輸：http\n"),
        "stdout={}",
        run.stdout
    );
}
