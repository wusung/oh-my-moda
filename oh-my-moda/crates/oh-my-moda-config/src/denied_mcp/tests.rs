use super::*;
use crate::mcp::McpConfig;
use serde_json::json;

fn layer(name: &str, v: Value) -> (String, Value) {
    (name.to_string(), v)
}

fn policy(layers: &[(String, Value)]) -> DeniedMcpServers {
    DeniedMcpServers::from_layers(layers).expect("valid deniedMcpServers")
}

const URL: &str = "https://connectors.example.invalid/mcp";

#[test]
fn absent_key_denies_nothing() {
    let p = policy(&[layer("user", json!({"model": "x"}))]);
    assert!(p.is_empty());
    assert!(!p.is_hidden("example", Some(URL)));
}

/// AC-115-01：名稱型只隱藏同名 server；同 URL 的其他 server 仍出現。
#[test]
fn name_entry_hides_only_exact_name() {
    let p = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverName": "example"}]}))]);
    assert!(p.is_hidden("example", Some(URL)));
    assert!(!p.is_hidden("example2", Some(URL)));
    assert!(!p.is_hidden("Example", Some(URL)), "名稱比對為精確比對");
    assert!(!p.is_hidden("exampl", None));
}

/// AC-115-02：URL 型隱藏該 URL 下所有 server，不論名稱。
#[test]
fn url_entry_hides_every_server_at_url() {
    let p = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverUrl": URL}]}))]);
    for name in ["example", "example2", "anything"] {
        assert!(p.is_hidden(name, Some(URL)), "{name} 應被隱藏");
    }
    assert!(!p.is_hidden("example", Some("https://connectors.example.invalid/other")));
    assert!(!p.is_hidden("example", None), "stdio server 無 URL，不受 URL 規則影響");
    assert!(!p.is_hidden("x", Some("https://sub.connectors.example.invalid/mcp")), "不做子網域推斷");
}

#[test]
fn url_normalization_lowercases_scheme_host_and_strips_trailing_slash() {
    assert_eq!(normalize_url("HTTPS://Connectors.Example.INVALID/MCP/"), "https://connectors.example.invalid/MCP");
    assert_eq!(normalize_url("https://User@Host.Example/x"), "https://User@host.example/x");
    let p = policy(&[layer("user", json!({"deniedMcpServers": [{"serverUrl": "HTTPS://CONNECTORS.example.invalid/mcp/"}]}))]);
    assert!(p.is_hidden("a", Some(URL)));
    assert!(!p.is_hidden("a", Some("https://connectors.example.invalid/MCP")), "path 大小寫敏感");
}

/// AC-115-03／FR-115-06：名稱與 URL 並存皆生效；同時命中以拒絕為準。
#[test]
fn name_and_url_entries_both_apply() {
    let p = policy(&[layer(
        "managed",
        json!({"deniedMcpServers": [{"serverName": "solo"}, {"serverUrl": URL}]}),
    )]);
    assert!(p.is_hidden("solo", Some("https://elsewhere.example.invalid/mcp")));
    assert!(p.is_hidden("other", Some(URL)));
    assert!(p.is_hidden("solo", Some(URL)));
    assert!(!p.is_hidden("other", Some("https://elsewhere.example.invalid/mcp")));
}

/// AC-115-05／FR-115-05：各層取聯集，project 無法放寬 managed。
#[test]
fn lower_layers_cannot_relax_managed() {
    let p = policy(&[
        layer("project", json!({"deniedMcpServers": []})),
        layer("user", json!({"deniedMcpServers": [{"serverName": "user-denied"}]})),
        layer("managed", json!({"deniedMcpServers": [{"serverName": "example"}]})),
    ]);
    assert!(p.is_hidden("example", None));
    assert!(p.is_hidden("user-denied", None));
    let reason = p.hidden_reason("example", None).unwrap();
    assert_eq!(reason.layer, "managed");
    assert!(reason.to_string().contains("serverName 'example'"));
}

/// AC-115-04：移除名稱型項目後重新載入，server 重新出現。
#[test]
fn removing_entry_restores_server() {
    let before = policy(&[layer("user", json!({"deniedMcpServers": [{"serverName": "example"}]}))]);
    assert!(before.is_hidden("example", None));
    let after = policy(&[layer("user", json!({"deniedMcpServers": []}))]);
    assert!(!after.is_hidden("example", None));
}

#[test]
fn malformed_shapes_are_rejected_with_location() {
    let bad = [
        json!({"deniedMcpServers": "example"}),
        json!({"deniedMcpServers": ["name:example"]}),
        json!({"deniedMcpServers": [{"serverCommand": ["npx"]}]}),
        json!({"deniedMcpServers": [{"serverName": "a", "serverUrl": URL}]}),
        json!({"deniedMcpServers": [{"serverName": 3}]}),
        json!({"deniedMcpServers": [{"serverName": ""}]}),
    ];
    for v in bad {
        let err = DeniedMcpServers::from_layers(&[layer("project", v.clone())]).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("project settings") && msg.contains("deniedMcpServers"), "{v}: {msg}");
    }
    let err = DeniedMcpServers::from_layers(&[layer("managed", json!({"deniedMcpServers": [{"serverName": "ok"}, 1]}))])
        .unwrap_err();
    assert!(format!("{err:#}").contains("deniedMcpServers[1]"));
}

/// FR-115-03：被隱藏者從 `--mcp-config` 允許清單移除，與從未設定不可區分。
#[test]
fn filter_mcp_config_removes_hidden_servers() {
    let cfg = McpConfig::from_str(&format!(
        r#"{{ "mcpServers": {{
            "example": {{ "url": "{URL}" }},
            "example2": {{ "url": "{URL}" }},
            "local": {{ "command": "true" }}
        }} }}"#
    ))
    .unwrap();
    let by_name = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverName": "example"}]}))]);
    assert_eq!(by_name.filter_mcp_config(cfg.clone()).server_names(), vec!["example2", "local"]);
    let by_url = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverUrl": URL}]}))]);
    let filtered = by_url.filter_mcp_config(cfg);
    assert_eq!(filtered.server_names(), vec!["local"]);
    assert!(filtered.get("example").is_none());
}
