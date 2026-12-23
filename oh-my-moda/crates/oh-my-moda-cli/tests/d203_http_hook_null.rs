//! D-203 端到端驗收：HTTP hook 白名單的 `null` 等同該層沒有設定，不得取消其他層的限制。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "sa341_http_hook/stub.rs"]
mod stub;

use harness::Env;
use serde_json::{Value, json};
use stub::{Outcome, Stub, blocking, pre_tool};

const URLS: &str = "allowedHttpHookUrls";
const VARS: &str = "httpHookAllowedEnvVars";

/// 使用者層有 hook；各層另外設定 `key`。回傳執行結果與 hook 服務收到的 `Authorization`。
fn run(key: &str, layers: &[(&str, Value)]) -> (Outcome, Vec<String>) {
    let hook = Stub::fixed(200, "");
    let mut handler = blocking(json!({"type": "http", "url": hook.url(), "timeout": 10}));
    handler["headers"] = json!({"Authorization": "Bearer $MY_TOKEN"});
    handler["allowedEnvVars"] = json!(["MY_TOKEN"]);
    let env = Env::new();
    let mut user = pre_tool(handler);
    let mut vars = vec![("OMMD_TRUST_WORKSPACE", "1".to_string()), ("MY_TOKEN", "D203-token".to_string())];
    for (layer, value) in layers {
        let settings = json!({key: value});
        match *layer {
            "user" => user[key] = value.clone(),
            "project" => drop(env.project(&settings)),
            "local" => drop(env.put("work/.claude/settings.local.json", &settings)),
            "custom" => vars.push(("OMMD_SETTINGS_FILE", env.put("custom.json", &settings))),
            "managed" => vars.push(("OMMD_MANAGED_SETTINGS_FILE", env.put("managed.json", &settings))),
            other => panic!("{other}"),
        }
    }
    env.user(&user);
    let vars: Vec<(&str, &str)> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let got = stub::run(&env, &vars);
    let seen = hook.requests().iter().map(|r| r.header("authorization").unwrap_or_default().to_string()).collect();
    (got, seen)
}

/// 高層的 `null` 不得取消使用者層的網址清單；`[]` 仍全部擋下。
#[test]
fn null_does_not_lift_the_url_list() {
    for list in [json!(["https://hooks.example.invalid/*"]), json!([])] {
        for layer in ["project", "local", "custom"] {
            let (got, seen) = run(URLS, &[("user", list.clone()), (layer, Value::Null)]);
            assert!(seen.is_empty(), "{layer} {list}: 不得送出請求");
            assert!(!got.ran && got.stdout.contains(URLS), "{layer} {list}: {}", got.stdout);
        }
    }
}

/// 高層的 `null` 不得取消使用者層的變數清單；`[]` 仍全部不展開。
#[test]
fn null_does_not_lift_the_variable_list() {
    for list in [json!(["OTHER"]), json!([])] {
        for layer in ["project", "local", "custom"] {
            let (got, seen) = run(VARS, &[("user", list.clone()), (layer, Value::Null)]);
            assert_eq!(seen, ["Bearer"], "{layer} {list}: {}", got.stderr);
        }
    }
}

/// managed 清單不受其他層的 `null` 影響；managed 的 `null` 也不取消使用者層的清單。
#[test]
fn managed_lists_are_unaffected() {
    let (url, var) = (json!(["https://hooks.example.invalid/*"]), json!(["OTHER"]));
    for (listed, null) in [("managed", "user"), ("managed", "project"), ("user", "managed")] {
        assert!(run(URLS, &[(listed, url.clone()), (null, Value::Null)]).1.is_empty(), "{listed}/{null}");
        assert_eq!(run(VARS, &[(listed, var.clone()), (null, Value::Null)]).1, ["Bearer"], "{listed}/{null}");
    }
}

/// 沒有任何清單（未設定或只有 `null`）時不限制。
#[test]
fn no_list_anywhere_means_no_limit() {
    for key in [URLS, VARS] {
        for layers in [vec![], vec![("user", Value::Null), ("project", Value::Null)]] {
            let (got, seen) = run(key, &layers);
            assert_eq!(seen, ["Bearer D203-token"], "{key} {layers:?}: {}", got.stderr);
            assert!(got.ran, "{key}: {}", got.stdout);
        }
    }
}

/// 型別錯誤維持現行做法：視為全部不允許。
#[test]
fn wrong_type_still_blocks_everything() {
    let (got, seen) = run(URLS, &[("user", json!(["http://127.0.0.1:*"])), ("project", json!("x"))]);
    assert!(seen.is_empty() && !got.ran, "{}", got.stdout);
    let (_, seen) = run(VARS, &[("user", json!(["MY_TOKEN"])), ("project", json!(1))]);
    assert_eq!(seen, ["Bearer"]);
}
