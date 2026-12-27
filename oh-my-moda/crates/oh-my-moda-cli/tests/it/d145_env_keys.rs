//! D-145 範圍 9（REQ-181、184、292；D-242）：端點與金鑰寫在 shell、設定檔或兩者時採用哪一個。
//!
//! 以本機 stub 收到的請求判定主機與金鑰標頭。
#![cfg(unix)]

use crate::d145_support::{count, hosts, print, set, without_endpoint, Layer, Output, Sandbox, Stub, LAYERS, LEGACY_WARNING};
use serde_json::{json, Value};
use crate::d145_support;

const SHELL: &str = "FAKE-D145-SHELL";
const FILE: &str = "FAKE-D145-FILE";

/// 變數設在哪裡。
const PLACES: [(bool, bool); 3] = [(true, false), (false, true), (true, true)];

const OLD_HOST: &str = "old.example.invalid";
const NEW_HOST: &str = "new.example.invalid";

/// 至少有一個請求，而且全部送往 `host`。
#[track_caller]
fn assert_hosts(sb: &Sandbox, host: &str, case: &str) {
    let hosts = hosts(&sb.stub);
    assert!(!hosts.is_empty() && hosts.iter().all(|h| h == host), "{case}：{hosts:?}");
}

fn assert_quiet(sb: &Sandbox, out: &Output) {
    for value in [SHELL, FILE] {
        sb.assert_not_printed(value, out);
    }
}

/// `var` 依 `place` 設在 shell、`layer` 或兩者；`others` 一律設在 shell。
fn place(sb: Sandbox, var: &str, (shell, file): (bool, bool), layer: Layer, values: (&str, &str)) -> Sandbox {
    if file {
        set(&sb, layer, json!({var: values.1}));
    }
    if shell { sb.with(var, values.0) } else { sb }
}

/// 端點變數：同名時設定檔優先。
#[test]
fn endpoint_variables() {
    for (var, key) in [("OMMD_BASE_URL", "OMMD_API_KEY"), ("ANTHROPIC_BASE_URL", "ANTHROPIC_API_KEY")] {
        for layer in LAYERS {
            for at in PLACES {
                let sb = without_endpoint().with(key, SHELL);
                let sb = place(sb, var, at, layer, (&format!("http://{OLD_HOST}"), &format!("http://{NEW_HOST}")));
                let out = print(&sb, &[], "hi");
                assert_hosts(&sb, if at.1 { NEW_HOST } else { OLD_HOST }, &format!("{var} {layer:?} {at:?}"));
                sb.assert_only_key(SHELL, &out);
                assert_quiet(&sb, &out);
            }
        }
    }
}

/// `MODA_ENDPOINT` 不是 ommd 的端點變數，任何來源都不使用。
#[test]
fn moda_endpoint_is_not_used() {
    for at in PLACES {
        let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", SHELL);
        let other = Stub::start(sb.path("a.env"));
        let sb = place(sb, "MODA_ENDPOINT", at, Layer::Ommd, (&other.url(), &other.url()));
        let out = print(&sb, &[], "hi");
        assert_eq!(other.hits(), 0, "{at:?}");
        sb.assert_only_key(SHELL, &out);
    }
}

/// 金鑰變數：同名時設定檔優先。`ANTHROPIC_*` 只搭配 `ANTHROPIC_BASE_URL`。
#[test]
fn key_variables() {
    for var in ["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY"] {
        for layer in LAYERS {
            for at in PLACES {
                let sb = if var.starts_with("ANTHROPIC") { Sandbox::anthropic_endpoint() } else { Sandbox::ommd_endpoint() };
                let sb = place(sb, var, at, layer, (SHELL, FILE));
                let out = print(&sb, &[], "hi");
                sb.assert_only_key(if at.1 { FILE } else { SHELL }, &out);
                assert_quiet(&sb, &out);
            }
        }
    }
}

/// `apiKeyHelper` 尚未實作：任何情況都不執行，也不影響採用的金鑰。
#[test]
fn api_key_helper_is_not_used() {
    for (shell, file) in PLACES {
        let sb = Sandbox::ommd_endpoint();
        let mark = sb.path("helper-ran");
        let mut settings = json!({"env": {}});
        if file {
            settings["apiKeyHelper"] = json!(format!("touch '{}'; echo {FILE}", mark.display()));
        }
        settings["env"] = json!({"OMMD_API_KEY": "FAKE-D145-KEY"});
        sb.write(Layer::Ommd.file(), &settings);
        let sb = if shell { sb.with("apiKeyHelper", SHELL) } else { sb };
        let out = print(&sb, &[], "hi");
        assert!(!mark.exists());
        sb.assert_only_key("FAKE-D145-KEY", &out);
    }
}

/// `model.api_key` 仍優先於所有變數，不論變數來自 shell 或設定檔。
#[test]
fn model_api_key_stays_on_top() {
    const TOP: &str = "FAKE-D145-MODEL-KEY";
    for (shell, file) in PLACES.into_iter().chain([(false, false)]) {
        let sb = Sandbox::ommd_endpoint();
        let env = if file { json!({"OMMD_AUTH_TOKEN": FILE, "OMMD_API_KEY": FILE}) } else { json!({}) };
        sb.write(Layer::Ommd.file(), &json!({"model": {"name": "moda", "endpoint": "", "api_key": TOP}, "env": env}));
        let sb = if shell { sb.with("OMMD_AUTH_TOKEN", SHELL) } else { sb };
        let out = print(&sb, &[], "hi");
        sb.assert_only_key(TOP, &out);
    }
}

/// REQ-184：新名優先於舊名，不論哪一個來自設定檔。
#[test]
fn new_names_win_over_old_names() {
    for (new_in_file, old_in_file) in [(false, false), (false, true), (true, false), (true, true)] {
        let sb = without_endpoint();
        let vars = [
            (new_in_file, "OMMD_BASE_URL", format!("http://{NEW_HOST}")),
            (new_in_file, "OMMD_API_KEY", SHELL.to_string()),
            (new_in_file, "OMMD_MODEL", "m-new".to_string()),
            (old_in_file, "ANTHROPIC_BASE_URL", format!("http://{OLD_HOST}")),
            (old_in_file, "ANTHROPIC_API_KEY", FILE.to_string()),
            (old_in_file, "ANTHROPIC_MODEL", "m-old".to_string()),
        ];
        let mut env = json!({});
        let mut sb = sb.without("OMMD_MODEL");
        for (in_file, name, value) in vars {
            if in_file {
                env[name] = json!(value);
            } else {
                sb = sb.with(name, &value);
            }
        }
        set(&sb, Layer::Claude, env);
        let out = print(&sb, &[], "hi");
        let case = format!("{new_in_file} {old_in_file}");
        assert_hosts(&sb, NEW_HOST, &case);
        sb.assert_only_key(SHELL, &out);
        assert!(d145_support::models(&sb.stub).iter().all(|m| m == "m-new"), "{case}");
        assert_eq!(count(&out.stderr, LEGACY_WARNING), 0, "{case}：{}", out.stderr);
    }
}

/// D-242：moda 專用金鑰不送往 `ANTHROPIC_BASE_URL`，不論兩者各自來自哪裡。
#[test]
fn moda_key_is_not_sent_to_the_anthropic_endpoint() {
    for (key_in_file, url_in_file) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut sb = without_endpoint();
        let mut env = json!({});
        for (in_file, name, value) in
            [(key_in_file, "MODA_API_KEY", FILE.to_string()), (url_in_file, "ANTHROPIC_BASE_URL", sb.stub.url())]
        {
            if in_file {
                env[name] = json!(value);
            } else {
                sb = sb.with(name, &value);
            }
        }
        set(&sb, Layer::Ommd, env);
        let out = sb.print("hi");
        let case = format!("{key_in_file} {url_in_file}");
        assert_eq!((out.code, sb.stub.hits()), (Some(1), 0), "{case}：{}", out.stderr);
        assert!(out.stderr.contains("not sending your moda API key"), "{case}：{}", out.stderr);
        assert_quiet(&sb, &out);
    }
}

/// D-242：`ANTHROPIC_*` 金鑰不送往 `OMMD_BASE_URL`，不論兩者各自來自哪裡。
#[test]
fn anthropic_key_is_not_sent_to_the_ommd_endpoint() {
    for (key_in_file, url_in_file) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut sb = without_endpoint();
        let mut env = json!({});
        for (in_file, name, value) in [
            (key_in_file, "ANTHROPIC_API_KEY", FILE.to_string()),
            (key_in_file, "ANTHROPIC_AUTH_TOKEN", FILE.to_string()),
            (url_in_file, "OMMD_BASE_URL", sb.stub.url()),
        ] {
            if in_file {
                env[name] = json!(value);
            } else {
                sb = sb.with(name, &value);
            }
        }
        set(&sb, Layer::Managed, env);
        let out = sb.print("hi");
        assert!(sb.stub.keys().iter().all(|k| k != FILE), "{key_in_file} {url_in_file}");
        assert!(out.stderr.contains("已忽略 ANTHROPIC_AUTH_TOKEN、ANTHROPIC_API_KEY"), "{}", out.stderr);
        sb.assert_absent(FILE, &out);
    }
}

/// REQ-292：設定檔 `env` 的金鑰屬使用者，不送往未信任專案指定的主機。
#[test]
fn settings_keys_are_not_sent_to_an_untrusted_project_endpoint() {
    for var in ["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY"] {
        for layer in [Layer::Managed, Layer::Ommd, Layer::Claude] {
            let sb = without_endpoint();
            sb.write(Layer::Project.file(), &json!({"model": {"name": "moda", "endpoint": "http://moda.example.invalid", "api_key": ""}}));
            set(&sb, layer, json!({var: FILE}));
            let mut cmd = sb.command(&["-p", "hi"]);
            cmd.env_remove("OMMD_TRUST_WORKSPACE").stdin(std::process::Stdio::null());
            let out = assert_cmd::Command::from_std(cmd).timeout(std::time::Duration::from_secs(60)).output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains("not sending your API key to moda.example.invalid"), "{var} {layer:?}：{stderr}");
            assert!(!stderr.contains(FILE));
        }
    }
}

/// REQ-184：採用舊名時警告一次；`auth status` 回報的來源與實際採用的相同。
#[test]
fn sources_are_reported() {
    for (var, warnings) in [("OMMD_API_KEY", 0), ("ANTHROPIC_API_KEY", 1)] {
        let sb = if warnings == 1 { Sandbox::anthropic_endpoint() } else { Sandbox::ommd_endpoint() };
        set(&sb, Layer::Ommd, json!({var: FILE}));
        // 端點也用舊名，所以同一個行程仍只警告一次。
        let out = print(&sb, &[], "hi");
        assert_eq!(count(&out.stderr, LEGACY_WARNING), warnings, "{var}：{}", out.stderr);
        let out = sb.run(&["auth", "status", "--json"]);
        let status: Value = serde_json::from_str(&out.stdout).unwrap();
        assert!(status.to_string().contains(var), "{var}：{status}");
        assert_quiet(&sb, &out);
    }
}

/// NFR-297-03：只有自訂變數或 `OMMD_*` 時沒有棄用警告，也不提示改用 `~/.ommd`。
#[test]
fn no_deprecation_warning_for_custom_or_new_names() {
    for layer in LAYERS {
        let sb = Sandbox::ommd_endpoint();
        set(&sb, layer, json!({"T_X": "1", "OMMD_API_KEY": FILE, "OMMD_MODEL": "m-set"}));
        let out = print(&sb, &[], "hi");
        assert_eq!(count(&out.stderr, LEGACY_WARNING), 0, "{layer:?}：{}", out.stderr);
        let hints = count(&out.stderr, "已從 ~/.claude/settings.json 讀取後備設定");
        assert_eq!(hints, usize::from(layer == Layer::Claude), "{layer:?}：{}", out.stderr);
    }
}
