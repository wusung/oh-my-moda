use super::*;
use crate::mcp_expand::{server_vars, RawServer};
use serde_json::json;

fn layer(name: &str, value: Value) -> SettingsLayer {
    SettingsLayer { layer: name.to_string(), path: format!("/cfg/{name}.json").into(), value }
}

fn server(url: Option<&str>, words: &[&str]) -> ExpandedServer {
    let args: Vec<String> = words.iter().skip(1).map(|s| s.to_string()).collect();
    let none = Default::default();
    let kind = if url.is_some() { "http" } else { "stdio" };
    RawServer { kind, command: words.first().copied(), args: &args, env: &none, url, headers: &none }.expand(&server_vars())
}

fn http(url: &str) -> ExpandedServer {
    server(Some(url), &[])
}

/// 判定一個伺服器；`trusted` 為資料夾是否確切受信任。
fn permits(layers: &[SettingsLayer], trusted: bool, name: &str, server: &ExpandedServer) -> bool {
    let mut env = PolicyEnv::default();
    layers.iter().for_each(|l| env.add_layer(&l.layer, &l.value));
    AllowedMcpServers::from_layers(layers, trusted).unwrap().permits(name, server, &env)
}

fn user(rules: Value) -> [SettingsLayer; 1] {
    [layer("user", json!({"allowedMcpServers": rules}))]
}

/// AC-295-01。
#[test]
fn unset_allows_all_and_empty_blocks_all() {
    let (stdio, remote) = (server(None, &["sh", "a.sh"]), http("https://a.test/mcp"));
    for s in [&stdio, &remote] {
        assert!(permits(&[layer("user", json!({}))], true, "x", s));
        assert!(permits(&user(Value::Null), true, "x", s));
        assert!(!permits(&user(json!([])), true, "x", s));
    }
}

/// AC-295-02、AC-295-03。
#[test]
fn typed_entries_take_over_from_names() {
    let only_command = user(json!([{"serverCommand": ["sh", "a.sh"]}]));
    assert!(permits(&only_command, true, "x", &server(None, &["sh", "a.sh"])));
    assert!(!permits(&only_command, true, "x", &server(None, &["sh", "a.sh", "b"])));
    assert!(!permits(&only_command, true, "x", &http("https://a.test/mcp")));
    let with_name = user(json!([{"serverCommand": ["sh", "a.sh"]}, {"serverName": "x"}]));
    assert!(!permits(&with_name, true, "x", &server(None, &["sh", "other.sh"])));
    assert!(permits(&with_name, true, "x", &http("https://a.test/mcp")));
    let with_url = user(json!([{"serverUrl": "https://*.a.test/*"}, {"serverName": "x"}]));
    assert!(permits(&with_url, true, "y", &http("https://api.a.test/mcp")));
    assert!(!permits(&with_url, true, "x", &http("https://b.test/mcp")));
    assert!(permits(&with_url, true, "x", &server(None, &["sh"])));
}

/// AC-295-05。
#[test]
fn layers_are_merged_unless_managed_only() {
    let (a, b) = (server(None, &["a"]), server(None, &["b"]));
    let both = |managed: Value, user: Value| {
        let layers = [layer("user", user), layer("managed", managed)];
        (permits(&layers, true, "a", &a), permits(&layers, true, "b", &b))
    };
    let (list_a, list_b) = (json!([{"serverName": "a"}]), json!([{"serverName": "b"}]));
    assert_eq!(both(json!({"allowedMcpServers": list_b}), json!({"allowedMcpServers": list_a})), (true, true));
    let only = json!({"allowedMcpServers": list_b, "allowManagedMcpServersOnly": true});
    assert_eq!(both(only, json!({"allowedMcpServers": list_a})), (false, true));
    let user_key = json!({"allowedMcpServers": list_a, "allowManagedMcpServersOnly": true});
    assert_eq!(both(json!({"allowedMcpServers": list_b}), user_key), (true, true));
    assert_eq!(both(json!({"allowManagedMcpServersOnly": true}), json!({"allowedMcpServers": list_a})), (true, true));
}

/// AC-295-07、FR-295-06。
#[test]
fn variables_come_from_managed_or_launch_env_only() {
    let rule = json!([{"serverUrl": "https://${SA316_UNSET_HOST}/*"}]);
    let remote = http("https://ok.test/mcp");
    for (name, value, allowed) in [
        ("managed", "ok.test", true),
        ("project", "ok.test", false),
        ("user", "ok.test", false),
        ("managed", "*", false),
        ("managed", "ok.test/mcp?x=", false),
        ("managed", "", false),
    ] {
        let layers = [layer(name, json!({"env": {"SA316_UNSET_HOST": value}})), layer("managed", json!({"allowedMcpServers": rule}))];
        assert_eq!(permits(&layers, true, "x", &remote), allowed, "{name}={value}");
    }
    let default = user(json!([{"serverUrl": "https://${SA316_UNSET_HOST:-ok.test}/*"}]));
    assert!(permits(&default, true, "x", &remote));
}

/// FR-295-05：經由設定的完整路徑也使用較嚴的比對。
#[test]
fn url_rules_keep_trailing_slash_and_query() {
    let rules = user(json!([{"serverUrl": "https://a.test/mcp"}]));
    assert!(permits(&rules, true, "x", &http("https://a.test/mcp")));
    assert!(!permits(&rules, true, "x", &http("https://a.test/mcp/")));
    assert!(!permits(&rules, true, "x", &http("https://a.test/mcp?x=1")));
}

/// 規則的 `V` 為 `value`（None 為未設）時，是否放行 `url`。
fn allows(rule: &str, value: Option<&str>, url: &str) -> bool {
    let rule = rule.replace("${V", "${SA316_V");
    let env = value.map_or(json!({}), |v| json!({"SA316_V": v}));
    let layers = [layer("managed", json!({"env": env, "allowedMcpServers": [{"serverUrl": rule}]}))];
    permits(&layers, true, "x", &http(url))
}

/// AC-295-11。無效的值另以字面值確認規則本身比對得到。
#[test]
fn values_may_only_fill_their_own_url_part() {
    for (rule, value, url) in [
        ("http://${V}/*", "localhost:8080", "http://localhost:8080/z"),
        ("http://${V}/*", "[::1]:8080", "http://[::1]:8080/z"),
        ("http://${V}/*", "[::1]", "http://[::1]/z"),
        ("http://${V}/*", "127.0.0.1", "http://127.0.0.1/z"),
        ("http://${V}:8080/*", "127.0.0.1", "http://127.0.0.1:8080/z"),
        ("https://${V}/*", "a.test", "https://a.test/mcp"),
        ("https://${V}/*", "A.TEST", "https://a.test/mcp"),
        ("https://${V}.test/*", "z.a", "https://z.a.test/mcp"),
        ("https://*.${V}/*", "a.test:8443", "https://z.a.test:8443/mcp"),
        ("http://127.0.0.1:${V}/*", "8080", "http://127.0.0.1:8080/z"),
        ("https://a.test/x/${V}", "y/z", "https://a.test/x/y/z"),
        ("https://a.test/x/${V}", "y:1@b", "https://a.test/x/y:1@b"),
        ("https://a.test/x?k=${V}", "a/b:c@d", "https://a.test/x?k=a/b:c@d"),
        ("https://a.test${V}", "", "https://a.test/mcp"),
        ("${V}://a.test/*", "https", "https://a.test/mcp"),
    ] {
        assert!(allows(rule, Some(value), url), "{rule} V={value} {url}");
    }
    for (rule, value, url) in [
        ("http://${V}/*", "127.0.0.1:8080", "http://127.0.0.1:8080/z"),
        ("https://${V}/*", "*", "https://a.test/mcp"),
        ("https://${V}/*", "*.test", "https://a.test/mcp"),
        ("https://${V}/*", "u@a.test", "https://a.test/mcp"),
        ("https://${V}/*", "a.test/x", "https://a.test/x/mcp"),
        ("http://127.0.0.1:${V}/*", "*", "http://127.0.0.1:8080/z"),
        ("http://127.0.0.1:${V}/*", "8080/z", "http://127.0.0.1:8080/z/y"),
        ("https://a.test/x/${V}", "../mcp", "https://a.test/mcp"),
        ("https://a.test/x/${V}", "*", "https://a.test/x/y"),
        ("https://a.test/x/${V}", "y?k=1", "https://a.test/x/y?k=1"),
        ("https://a.test/x/.${V}", "./mcp", "https://a.test/mcp"),
        ("https://a.test${V}", "/mcp", "https://a.test/mcp"),
        ("https://a.test${V}", ":8443", "https://a.test:8443/mcp"),
        ("${V}://a.test/*", "*", "https://a.test/mcp"),
        ("${V}", "https://a.test/mcp", "https://a.test/mcp"),
        ("${V}/*", "https://a.test", "https://a.test/mcp"),
    ] {
        assert!(!allows(rule, Some(value), url), "{rule} V={value} {url}");
        assert!(allows(&rule.replace("${V}", value), None, url), "字面值：{rule} V={value} {url}");
    }
}

/// AC-295-11：字面值不一定比對得到、但值本身須判為無效的寫法。
#[test]
fn unusual_values_are_rejected() {
    let newline = format!("a.test{}", 10 as char);
    let back = format!("..{}mcp", url_value::BACKSLASH);
    for (rule, value, url) in [
        ("https://${V}/*", "", "https://a.test/mcp"),
        ("https://${V}/*", "a.test#", "https://a.test/mcp"),
        ("https://${V}/*", newline.as_str(), "https://a.test/mcp"),
        ("https://a.test/x/${V}", back.as_str(), "https://a.test/mcp"),
        ("https://a.test/x/${V}", ".%2e/mcp", "https://a.test/mcp"),
        ("https://a.test/x/${V}", "y#k", "https://a.test/x/y"),
    ] {
        assert!(!allows(rule, Some(value), url), "{rule} V={value} {url}");
    }
    let default = "https://${V:-*.test}/*";
    assert!(allows(default, None, "https://a.test/mcp"), "預設值視同字面值");
    assert!(!allows(default, Some("*.test"), "https://a.test/mcp"));
    assert!(allows("${V:-https://a.test}/*", None, "https://a.test/mcp"));
}

/// AC-295-12：無效的項目仍算有該類項目，不退回名稱。
#[test]
fn invalid_entries_do_not_fall_back_to_names() {
    let (h, c) = (http("https://a.test/mcp"), server(None, &["sh", "a.sh"]));
    for value in [Some("*"), Some(""), None] {
        let env = value.map_or(json!({}), |v| json!({"SA316_V": v}));
        let mut rules = vec![json!({"serverUrl": "https://${SA316_V}/*"}), json!({"serverName": "h"}), json!({"serverName": "c"})];
        let check = |rules: &[Value]| {
            let layers = [layer("managed", json!({"env": env, "allowedMcpServers": rules}))];
            (permits(&layers, true, "h", &h), permits(&layers, true, "c", &c))
        };
        assert_eq!(check(&rules), (false, true), "{value:?}");
        rules.push(json!({"serverUrl": "https://a.test/*"}));
        assert_eq!(check(&rules), (true, true), "{value:?}");
    }
    let rules = user(json!([{"serverCommand": ["sh", "${SA316_UNSET_N}"]}, {"serverName": "h"}, {"serverName": "c"}]));
    assert!(!permits(&rules, true, "c", &c) && permits(&rules, true, "h", &h));
}

/// FR-295-06：記錄的原因含變數名稱，不含變數值。
#[test]
fn ignored_entries_report_the_variable_but_not_its_value() {
    let mut env = PolicyEnv::default();
    env.add_layer("managed", &json!({"env": {"SA316_BAD": "secret.test/x", "SA316_OK": "a.test"}}));
    let url = |s: &str| problem(&DeniedMcpRule::Url(s.to_string()), &env);
    let bad = url("https://${SA316_BAD}/*").unwrap();
    assert!(bad.contains("SA316_BAD") && !bad.contains("secret"), "{bad}");
    assert!(url("https://${SA316_UNSET_HOST}/*").unwrap().contains("SA316_UNSET_HOST is not set"));
    assert_eq!(url("https://${SA316_OK}/*"), None);
    let command = |s: &str| problem(&DeniedMcpRule::Command(vec!["sh".to_string(), s.to_string()]), &env);
    assert!(command("${SA316_UNSET_N}").unwrap().contains("SA316_UNSET_N is not set"));
    assert_eq!(command("${SA316_BAD}"), None, "命令的值沒有限制");
    let list = AllowedMcpServers::from_layers(&user(json!([{"serverName": "a"}, {"serverUrl": "https://a.test"}])), true).unwrap();
    assert_eq!(list.rules.unwrap()[1].at, "user settings: allowedMcpServers[1]");
}

/// AC-295-09。
#[test]
fn bad_entries_name_the_file_and_index() {
    for entry in [json!({"serverName": "a b"}), json!("a")] {
        for name in ["user", "project"] {
            let layers = [layer(name, json!({"allowedMcpServers": [entry]}))];
            let msg = format!("{:#}", AllowedMcpServers::from_layers(&layers, false).unwrap_err());
            assert!(msg.contains("allowedMcpServers[0]") && msg.contains(&format!("/cfg/{name}.json")), "{msg}");
        }
    }
}

/// AC-295-10。
#[test]
fn untrusted_project_list_is_ignored() {
    let b = server(None, &["b"]);
    for name in ["project", "local"] {
        let project = layer(name, json!({"allowedMcpServers": [{"serverName": "b"}]}));
        let layers = [layer("user", json!({"allowedMcpServers": [{"serverName": "a"}]})), project];
        assert!(!permits(&layers, false, "b", &b), "{name}");
        assert!(permits(&layers, true, "b", &b), "{name}");
    }
}
