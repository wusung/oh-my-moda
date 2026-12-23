use super::*;
use serde_json::json;

fn env(layers: &[(&str, Value)]) -> PolicyEnv {
    let mut out = PolicyEnv::default();
    for (layer, vars) in layers {
        out.add_layer(layer, &json!({ "env": vars }));
    }
    out
}

/// AC-115-11：managed > 啟動環境 > `:-default` > user；啟動環境以必定存在的 `PATH` 代表。
#[test]
fn ac115_11_precedence() {
    let launch = std::env::var("PATH").unwrap();
    let user = env(&[("user", json!({"D094_NONE": "u", "PATH": "u"}))]);
    assert_eq!(user.expand_rule("${D094_NONE}"), "u");
    assert_eq!(user.expand_rule("${D094_NONE:-d}"), "d");
    assert_eq!(user.expand_rule("${PATH}"), launch);
    let both = env(&[("user", json!({"D094_NONE": "u"})), ("managed", json!({"D094_NONE": "m", "PATH": "m"}))]);
    assert_eq!(both.expand_rule("${D094_NONE:-d}"), "m");
    assert_eq!(both.expand_rule("${PATH}"), "m");
}

/// 同為使用者層時，先讀到的 `~/.ommd/settings.json` 優先於 `~/.claude/settings.json`。
#[test]
fn first_user_file_wins_and_scalars_are_accepted() {
    let e = env(&[("user", json!({"D094_NONE": 8443})), ("user", json!({"D094_NONE": "2", "D094_B": true}))]);
    assert_eq!(e.expand_rule("${D094_NONE}/${D094_B}"), "8443/true");
}

/// REQ-299 C50、C51：未設的變數保留原文；空字串算已設定，不用預設值。
#[test]
fn unset_is_literal_and_empty_counts_as_set() {
    let e = env(&[("managed", json!({"D094_EMPTY": ""}))]);
    assert_eq!(e.expand_rule("a${D094_NONE}b${D094_NONE:-d}"), "a${D094_NONE}bd");
    assert_eq!(e.expand_rule("a${D094_EMPTY:-d}"), "a");
    assert_eq!(e.expand_rule("x${D094_NONE"), "x${D094_NONE");
}

/// REQ-299 C53、C54：憑證類變數在 `serverUrl` 比對實際值與空值，在 `serverCommand` 只用實際值。
#[test]
fn credentials_in_url_rules_match_both_values() {
    let e = env(&[("managed", json!({"VAULT_TOKEN": "v"}))]);
    assert_eq!(e.expand_url_rule("h/${VAULT_TOKEN}"), ["h/v", "h/"]);
    assert_eq!(e.expand_rule("${VAULT_TOKEN}"), "v");
}
