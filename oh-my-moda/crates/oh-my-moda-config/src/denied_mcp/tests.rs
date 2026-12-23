use super::*;
use crate::mcp::McpConfig;
use serde_json::json;

fn layer(name: &str, value: Value) -> SettingsLayer {
    SettingsLayer { layer: name.to_string(), path: format!("/cfg/{name}.json").into(), value }
}

fn policy(layers: &[SettingsLayer]) -> DeniedMcpServers {
    DeniedMcpServers::from_layers(layers).expect("valid deniedMcpServers")
}

const URL: &str = "https://connectors.example.invalid/mcp";

/// 以設定原文建立伺服器並展開（變數取自本行程環境）。
fn server(url: Option<&str>, command: Option<&[&str]>) -> ExpandedServer {
    let mut words = command.unwrap_or_default().iter().map(|s| s.to_string());
    let (command, args, none) = (words.next(), words.collect::<Vec<_>>(), Default::default());
    crate::mcp_expand::RawServer { kind: "", command: command.as_deref(), args: &args, env: &none, url, headers: &none }
        .expand(&crate::mcp_expand::server_vars())
}

impl DeniedMcpServers {
    fn is_hidden(&self, name: &str, url: Option<&str>, command: Option<&[&str]>) -> bool {
        self.hidden_reason(name, &server(url, command)).is_some()
    }
}

#[test]
fn absent_key_denies_nothing() {
    let p = policy(&[layer("user", json!({"model": "x"}))]);
    assert!(p.is_empty());
    assert!(!p.is_hidden("example", Some(URL), None));
}

/// AC-115-01：名稱型只隱藏同名 server；同 URL 的其他 server 仍出現。
#[test]
fn name_entry_hides_only_exact_name() {
    let p = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverName": "example"}]}))]);
    assert!(p.is_hidden("example", Some(URL), None));
    assert!(!p.is_hidden("example2", Some(URL), None));
    assert!(!p.is_hidden("Example", Some(URL), None), "名稱比對為精確比對");
    assert!(!p.is_hidden("exampl", None, None));
}

/// AC-115-02：URL 型隱藏該 URL 下所有 server，不論名稱。
#[test]
fn url_entry_hides_every_server_at_url() {
    let p = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverUrl": URL}]}))]);
    for name in ["example", "example2", "anything"] {
        assert!(p.is_hidden(name, Some(URL), None), "{name} 應被隱藏");
    }
    assert!(!p.is_hidden("example", Some("https://connectors.example.invalid/other"), None));
    assert!(!p.is_hidden("example", None, None), "stdio server 無 URL，不受 URL 規則影響");
    assert!(!p.is_hidden("x", Some("https://sub.connectors.example.invalid/mcp"), None), "不做子網域推斷");
}

#[test]
fn url_normalization_lowercases_scheme_host_and_strips_trailing_slash() {
    let p = policy(&[layer("user", json!({"deniedMcpServers": [{"serverUrl": "HTTPS://CONNECTORS.example.invalid/mcp/"}]}))]);
    assert!(p.is_hidden("a", Some(URL), None));
    assert!(!p.is_hidden("a", Some("https://connectors.example.invalid/MCP"), None), "path 大小寫敏感");
}

/// AC-115-03／FR-115-06：名稱與 URL 並存皆生效；同時命中以拒絕為準。
#[test]
fn name_and_url_entries_both_apply() {
    let p = policy(&[layer(
        "managed",
        json!({"deniedMcpServers": [{"serverName": "solo"}, {"serverUrl": URL}]}),
    )]);
    assert!(p.is_hidden("solo", Some("https://elsewhere.example.invalid/mcp"), None));
    assert!(p.is_hidden("other", Some(URL), None));
    assert!(p.is_hidden("solo", Some(URL), None));
    assert!(!p.is_hidden("other", Some("https://elsewhere.example.invalid/mcp"), None));
}

/// AC-115-05／FR-115-05：各層取聯集，project 無法放寬 managed。
#[test]
fn lower_layers_cannot_relax_managed() {
    let p = policy(&[
        layer("project", json!({"deniedMcpServers": []})),
        layer("user", json!({"deniedMcpServers": [{"serverName": "user-denied"}]})),
        layer("managed", json!({"deniedMcpServers": [{"serverName": "example"}]})),
    ]);
    assert!(p.is_hidden("example", None, None));
    assert!(p.is_hidden("user-denied", None, None));
    let reason = p.hidden_reason("example", &server(None, None)).unwrap();
    assert_eq!(reason.layer, "managed");
    assert!(reason.to_string().contains("serverName 'example'"));
}

/// AC-115-04：移除名稱型項目後重新載入，server 重新出現。
#[test]
fn removing_entry_restores_server() {
    let before = policy(&[layer("user", json!({"deniedMcpServers": [{"serverName": "example"}]}))]);
    assert!(before.is_hidden("example", None, None));
    let after = policy(&[layer("user", json!({"deniedMcpServers": []}))]);
    assert!(!after.is_hidden("example", None, None));
}

#[test]
fn malformed_shapes_are_rejected_with_location() {
    let bad = [
        json!({"deniedMcpServers": "example"}),
        json!({"deniedMcpServers": ["name:example"]}),
        json!({"deniedMcpServers": [{"serverName": "a", "serverUrl": URL}]}),
        json!({"deniedMcpServers": [{"serverName": 3}]}),
        json!({"deniedMcpServers": [{"serverName": ""}]}),
    ];
    for v in bad {
        let err = DeniedMcpServers::from_layers(&[layer("project", v.clone())]).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("project settings") && msg.contains("deniedMcpServers"), "{v}: {msg}");
        assert!(msg.contains("/cfg/project.json"), "訊息須含設定檔路徑：{msg}");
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

/// AC-115-06：字串／非物件元素、非字串命令元素與空命令陣列於載入時報錯。
#[test]
fn ac115_06_string_elements_are_rejected() {
    let bad = [
        json!({"deniedMcpServers": ["name:example"]}),
        json!({"deniedMcpServers": [{"serverCommand": ["npx", 3]}]}),
        json!({"deniedMcpServers": [{"serverCommand": [""]}]}),
        json!({"deniedMcpServers": [{"serverCommand": []}]}),
    ];
    for v in bad {
        let err = DeniedMcpServers::from_layers(&[layer("project", v.clone())]).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("project settings") && msg.contains("deniedMcpServers"), "{v}: {msg}");
        assert!(msg.contains("/cfg/project.json"), "訊息須含設定檔路徑：{msg}");
    }
}

/// AC-115-08：serverCommand 可載入，以完整命令陣列精確比對 stdio server，不比 env。
#[test]
fn ac115_08_server_command_exact_match() {
    let p = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverCommand": ["python", "/usr/local/bin/unapproved-server.py"]}]}))]);
    assert!(p.is_hidden("any", None, Some(&["python", "/usr/local/bin/unapproved-server.py"])));
    assert!(!p.is_hidden("any", None, Some(&["python", "/usr/local/bin/unapproved-server.py", "--flag"])));
    assert!(!p.is_hidden("any", None, Some(&["python"])));
    assert!(!p.is_hidden("any", None, Some(&["python2", "/usr/local/bin/unapproved-server.py"])));
    // D-207：另有 url 時 command 仍會啟動，規則照常生效（原斷言相反，即該缺陷）
    assert!(p.is_hidden("any", Some(URL), Some(&["python", "/usr/local/bin/unapproved-server.py"])));
}

/// FR-115-11：serverCommand 以展開後的陣列精確比對，env 本身不參與比對。
#[test]
fn fr115_11_server_command_expands_env_but_does_not_compare_it() {
    unsafe { std::env::set_var("OMMD_D094_CMD", "python") };
    let p = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverCommand": ["${OMMD_D094_CMD}", "/srv.py"]}]}))]);
    assert!(p.is_hidden("srv", None, Some(&["python", "/srv.py"])));
    assert!(!p.is_hidden("srv", None, Some(&["python3", "/srv.py"])));
    unsafe { std::env::remove_var("OMMD_D094_CMD") };
}

/// AC-115-09：${VAR} / ${VAR:-default} 在 serverUrl 與 serverCommand 中展開；serverName 不展開。
#[test]
fn ac115_09_env_expansion() {
    unsafe {
        std::env::set_var("OMMD_D094_HOST", "untrusted.example.com");
        std::env::remove_var("OMMD_D094_MISSING");
    }
    let p = policy(&[layer("managed", json!({
        "deniedMcpServers": [
            {"serverUrl": "https://${OMMD_D094_HOST}/mcp"},
            {"serverCommand": ["${OMMD_D094_CMD_UNSET:-python}", "/srv.py"]},
            {"serverName": "${OMMD_D094_HOST}"},
        ]
    }))]);
    assert!(p.is_hidden("a", Some("https://untrusted.example.com/mcp"), None));
    assert!(!p.is_hidden("a", Some("https://other.example.invalid/mcp"), None));
    assert!(p.is_hidden("b", None, Some(&["python", "/srv.py"])));
    // serverName 不展開：字面名稱會命中，展開後的值不會
    assert!(p.is_hidden("${OMMD_D094_HOST}", None, None));
    assert!(!p.is_hidden("untrusted.example.com", None, None));
    unsafe {
        std::env::remove_var("OMMD_D094_HOST");
    }
}

/// FR-115-10：serverUrl `*` 萬用字元（host 不分大小寫、path 分大小寫，port 依 host 是否含 `*`）。
#[test]
fn fr115_10_server_url_wildcard() {
    let wildcard = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverUrl": "https://*.untrusted.example.com/Data/*"}]}))]);
    // host 不分大小寫；host 含 `*` 時 port 不受限；`*` 遞覆路徑其餘字元
    assert!(wildcard.is_hidden("a", Some("https://x.Untrusted.example.com:9999/Data/secret"), None));
    assert!(wildcard.is_hidden("a", Some("https://bar.untrusted.example.com/Data/mcp"), None));
    assert!(!wildcard.is_hidden("a", Some("https://trusted.example.com/Data/mcp"), None));
    // path 分大小寫
    assert!(!wildcard.is_hidden("a", Some("https://x.untrusted.example.com/data/secret"), None));

    // host 不含 `*` 時 port 必須相符
    let exact_host = policy(&[layer("managed", json!({"deniedMcpServers": [{"serverUrl": "https://example.invalid:8443/mcp"}]}))]);
    assert!(exact_host.is_hidden("a", Some("https://EXAMPLE.INVALID:8443/mcp"), None));
    assert!(!exact_host.is_hidden("a", Some("https://example.invalid/mcp"), None));
    assert!(!exact_host.is_hidden("a", Some("https://example.invalid:9999/mcp"), None));
}

/// AC-115-07 第三例：`*://staging.example.com:*/*` scheme 與 port 皆不限，
/// 兩台 staging server 皆應隱藏，不同主機不隱藏。
#[test]
fn ac115_07_star_scheme_and_port_match_any_staging() {
    let p = policy(&[layer(
        "managed",
        json!({"deniedMcpServers": [{"serverUrl": "*://staging.example.com:*/*"}]}),
    )]);
    assert!(p.is_hidden("a", Some("https://staging.example.com:8080/mcp"), None));
    assert!(p.is_hidden("a", Some("http://staging.example.com:9999/mcp/foo"), None));
    assert!(p.is_hidden("b", Some("https://staging.example.com/mcp"), None));
    assert!(!p.is_hidden("a", Some("https://prod.example.com/mcp"), None));
}

/// port 欄為 `*` 時比對所有 port；host 不含 `*` 時 host 須精確比對。
#[test]
fn star_port_matches_any_port() {
    let p = policy(&[layer(
        "managed",
        json!({"deniedMcpServers": [{"serverUrl": "https://staging.example.com:*"}]}),
    )]);
    assert!(p.is_hidden("a", Some("https://staging.example.com:8080/mcp"), None));
    assert!(p.is_hidden("a", Some("https://staging.example.com/mcp"), None));
    assert!(!p.is_hidden("a", Some("https://other.example.com:8080/mcp"), None));
}

/// scheme 不含 `*` 時必須命中相同 scheme（不分大小寫）。
#[test]
fn url_wildcard_requires_scheme_match_without_star_scheme() {
    let p = policy(&[layer(
        "managed",
        json!({"deniedMcpServers": [{"serverUrl": "https://*.untrusted.example.com/Data/*"}]}),
    )]);
    assert!(!p.is_hidden("a", Some("http://x.untrusted.example.com/Data/secret"), None));
}

/// AC-115-09：serverCommand 政策項目與 server 設定值兩邊都展開環境變數。
#[test]
fn ac115_09_server_command_expands_both_sides() {
    unsafe { std::env::set_var("D094_BIN_HOME", "/usr/local/bin") };
    let p = policy(&[layer(
        "managed",
        json!({"deniedMcpServers": [{"serverCommand": ["${D094_BIN_HOME}/unapproved-server.py"]}]}),
    )]);
    // 兩邊展開後相同：隱藏
    assert!(p.is_hidden("srv", None, Some(&["${D094_BIN_HOME}/unapproved-server.py"])));
    assert!(p.is_hidden("srv", None, Some(&["/usr/local/bin/unapproved-server.py"])));
    // 政策展開後與候選值不同：不隱藏
    assert!(!p.is_hidden("srv", None, Some(&["/usr/local/bin/other.py"])));
    unsafe { std::env::remove_var("D094_BIN_HOME") };
}

/// AC-115-09：serverUrl 的候選值（server 設定值）也展開環境變數。
#[test]
fn ac115_09_server_url_expands_candidate() {
    unsafe { std::env::set_var("D094_HOST", "example.invalid") };
    let p = policy(&[layer(
        "managed",
        json!({"deniedMcpServers": [{"serverUrl": "https://example.invalid/mcp"}]}),
    )]);
    assert!(p.is_hidden("a", Some("https://${D094_HOST}/mcp"), None));
    assert!(!p.is_hidden("a", Some("https://${D094_HOST}/other"), None));
    unsafe { std::env::remove_var("D094_HOST") };
}

/// AC-115-06：列舉可用鍵的訊息都含三個鍵。
#[test]
fn ac115_06_key_listing_names_all_three_keys() {
    for entry in [json!("name:example"), json!({"foo": "x"}), json!({"serverName": "a", "serverUrl": URL}), json!({})] {
        let err = DeniedMcpServers::from_layers(&[layer("user", json!({"deniedMcpServers": [entry]}))]).unwrap_err();
        let msg = format!("{err:#}");
        for key in ["serverName", "serverUrl", "serverCommand", "deniedMcpServers[0]", "/cfg/user.json"] {
            assert!(msg.contains(key), "缺 {key}：{msg}");
        }
    }
}

/// AC-115-11：serverCommand 與 serverUrl 使用同一個變數來源；專案層不參與。
#[test]
fn ac115_11_rule_variables_come_from_managed_and_user_env() {
    let rules = json!([{"serverCommand": ["${D094_UNSET_DIR}/server"]}, {"serverUrl": "https://${D094_UNSET_DIR}/*"}]);
    for (name, hidden) in [("managed", true), ("user", true), ("project", false), ("local", false), ("custom", false)] {
        let p = policy(&[
            layer(name, json!({"env": {"D094_UNSET_DIR": "tools.test"}})),
            layer("managed", json!({"deniedMcpServers": rules})),
        ]);
        assert_eq!(p.is_hidden("s", None, Some(&["tools.test/server"])), hidden, "command／{name}");
        assert_eq!(p.is_hidden("u", Some("https://tools.test/api"), None), hidden, "url／{name}");
    }
}
