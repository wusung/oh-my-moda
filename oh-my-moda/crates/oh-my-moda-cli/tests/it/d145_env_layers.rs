//! D-145（REQ-297 AC-297-01～04、08、09、11；REQ-051 AC-051-15、18）：設定檔 `env` 的層級、值與 safe mode。
#![cfg(unix)]

use crate::d145_support::{bash_env, models, print, read_debug_log, sandbox, set, t_x, Layer, Stub, LAYERS};
use serde_json::json;
use crate::d145_support;

const NOTICE: &str = "Safe mode: custom configuration is disabled";

/// AC-297-01：每一層單獨設定都生效。
#[test]
fn each_layer_reaches_bash() {
    for layer in LAYERS {
        let sb = sandbox();
        assert_eq!(t_x(&sb, &[]), None, "{layer:?}：對照");
        set(&sb, layer, json!({"T_X": "set"}));
        assert_eq!(t_x(&sb, &[]).as_deref(), Some("set"), "{layer:?}");
    }
}

/// AC-297-01：四個檔都設時由高至低；同時確認逐鍵合併。
#[test]
fn higher_layer_wins_per_key() {
    let sb = sandbox();
    for layer in LAYERS {
        set(&sb, layer, json!({"T_X": layer.file(), format!("T_{layer:?}"): "own"}));
    }
    for (i, layer) in LAYERS.into_iter().enumerate() {
        let (env, _) = bash_env(&sb, &[]);
        assert_eq!(env.get("T_X").map(String::as_str), Some(layer.file()), "{layer:?}");
        for lower in &LAYERS[i..] {
            assert_eq!(env.get(&format!("T_{lower:?}")).map(String::as_str), Some("own"), "{lower:?}");
        }
        std::fs::write(sb.path(layer.file()), "{}").unwrap();
    }
}

/// AC-297-02：設定檔優先於 shell；旗標優先於兩者。
#[test]
fn settings_beat_shell_and_flags_beat_settings() {
    for layer in LAYERS {
        let sb = sandbox().with("T_X", "shell").with("OMMD_MODEL", "m-shell");
        assert_eq!(t_x(&sb, &[]).as_deref(), Some("shell"), "{layer:?}：對照");
        let before = sb.stub.hits();
        set(&sb, layer, json!({"T_X": "set", "OMMD_MODEL": "m-set"}));
        assert_eq!(t_x(&sb, &[]).as_deref(), Some("set"), "{layer:?}");
        assert!(sb.stub.hits() > before);
        print(&sb, &["--model", "other"], "hi");
        let models = models(&sb.stub);
        assert_eq!(models.first().unwrap(), "m-shell", "{layer:?}");
        assert!(models.contains(&"m-set".to_string()), "{layer:?}：{models:?}");
        assert_eq!(models.last().unwrap(), "other", "{layer:?}");
    }
}

/// AC-297-03：空字串蓋過 shell。ommd 自己讀取時視為未設定。
#[test]
fn empty_string_replaces_the_shell_value() {
    for layer in LAYERS {
        let sb = sandbox().with("T_X", "shell").with("OMMD_MODEL", "m-shell");
        sb.write(layer.file(), &json!({"env": {"T_X": "", "OMMD_MODEL": ""}, "model": "m-settings"}));
        let (env, _) = bash_env(&sb, &[]);
        assert_eq!(env.get("T_X").map(String::as_str), Some(""), "{layer:?}");
        let models = models(&sb.stub);
        assert!(models.iter().all(|m| m == "m-settings"), "{layer:?}：{models:?}");
    }
}

/// 高層的空字串也蓋過低層的值。
#[test]
fn empty_string_replaces_a_lower_layer() {
    let sb = sandbox();
    set(&sb, Layer::Claude, json!({"T_X": "low"}));
    set(&sb, Layer::Ommd, json!({"T_X": ""}));
    assert_eq!(t_x(&sb, &[]).as_deref(), Some(""));
}

/// AC-297-04：值不展開；數字與布林轉為字串；其他型別與不能用的鍵名略過並警告，訊息不含值。
#[test]
fn value_formats() {
    let sb = sandbox();
    let secret = "FAKE-D145-SKIPPED";
    set(
        &sb,
        Layer::Ommd,
        json!({
            "T_REF": "${HOME}/x", "T_NUM": 5, "T_FLOAT": 1.5, "T_TRUE": true, "T_FALSE": false,
            "T_NULL": null, "T_OBJ": {"a": secret}, "T_ARR": [secret], "": secret, "T=EQ": secret,
            "T_NUL\u{0}K": secret, "T_NULV": format!("{secret}\u{0}"), "T_LAST": "ok",
        }),
    );
    let (env, out) = bash_env(&sb, &[]);
    for (name, value) in [("T_REF", "${HOME}/x"), ("T_NUM", "5"), ("T_FLOAT", "1.5"), ("T_TRUE", "true"), ("T_FALSE", "false"), ("T_LAST", "ok")] {
        assert_eq!(env.get(name).map(String::as_str), Some(value), "{name}");
    }
    let file = sb.path(Layer::Ommd.file()).display().to_string();
    for name in ["T_NULL", "T_OBJ", "T_ARR", "T=EQ", "T_NUL", "T_NULV"] {
        assert!(!env.contains_key(name), "{name}");
        assert!(out.stderr.lines().any(|l| l.contains(name) && l.contains(&file)), "{name}：{}", out.stderr);
    }
    assert!(!env.contains_key("T"));
    sb.assert_absent(secret, &out);
}

/// 被略過的值不遮住低層的有效值。
#[test]
fn a_skipped_value_does_not_hide_a_lower_layer() {
    let sb = sandbox();
    set(&sb, Layer::Ommd, json!({"T_X": "low"}));
    set(&sb, Layer::Managed, json!({"T_X": null}));
    assert_eq!(t_x(&sb, &[]).as_deref(), Some("low"));
}

#[test]
fn env_that_is_not_an_object_is_reported() {
    let sb = sandbox();
    set(&sb, Layer::Ommd, json!("FAKE-D145-SKIPPED"));
    let (_, out) = bash_env(&sb, &[]);
    let file = sb.path(Layer::Ommd.file()).display().to_string();
    assert!(out.stderr.lines().any(|l| l.contains(&file) && l.contains("env")), "{}", out.stderr);
    sb.assert_absent("FAKE-D145-SKIPPED", &out);
}

#[test]
fn yaml_files_are_supported() {
    let sb = sandbox();
    std::fs::write(sb.path("home/.ommd/settings.yaml"), "env:\n  T_X: 7\n").unwrap();
    assert_eq!(t_x(&sb, &[]).as_deref(), Some("7"));
}

/// `--settings` 直接給 JSON。
#[test]
fn inline_settings_are_supported() {
    let sb = sandbox().with("T_X", "shell");
    assert_eq!(t_x(&sb, &["--settings", r#"{"env":{"T_X":"inline"}}"#]).as_deref(), Some("inline"));
}

/// AC-297-08：沒有載入的層不提供 `env`。
#[test]
fn setting_sources_without_user() {
    let sb = sandbox();
    set(&sb, Layer::Ommd, json!({"T_X": "user", "T_U": "user"}));
    set(&sb, Layer::Claude, json!({"T_C": "user"}));
    set(&sb, Layer::Managed, json!({"T_M": "managed"}));
    set(&sb, Layer::Custom, json!({"T_S": "custom"}));
    let (env, _) = bash_env(&sb, &["--setting-sources", "project"]);
    for name in ["T_X", "T_U", "T_C"] {
        assert!(!env.contains_key(name), "{name}");
    }
    assert_eq!((env.get("T_M").unwrap().as_str(), env.get("T_S").unwrap().as_str()), ("managed", "custom"));
}

/// AC-297-09：由旗標寫入環境的值不被蓋掉。
#[test]
fn max_tokens_flag_wins() {
    let sb = sandbox();
    let max = |sb: &d145_support::Sandbox| {
        let request = sb.stub.requests().into_iter().rfind(|r| r.starts_with("POST")).unwrap();
        let body: serde_json::Value = serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
        body["max_tokens"].as_u64().unwrap()
    };
    set(&sb, Layer::Ommd, json!({"OMMD_MAX_TOKENS": 1000, "OMMD_NONINTERACTIVE": "0"}));
    print(&sb, &[], "hi");
    assert_eq!(max(&sb), 1000);
    let (env, _) = bash_env(&sb, &["--max-tokens", "2000"]);
    assert_eq!(max(&sb), 2000);
    assert_eq!(env.get("OMMD_NONINTERACTIVE").map(String::as_str), Some("1"));
}

/// AC-297-11：專案層與 local 層整段不生效。資料夾已受信任，仍然如此。
#[test]
fn project_and_local_layers_do_not_apply() {
    for layer in [Layer::Project, Layer::Local] {
        let sb = sandbox();
        let other = Stub::start(sb.path("unused.env"));
        set(&sb, layer, json!({"T_X": "p", "OMMD_BASE_URL": other.url(), "ANTHROPIC_BASE_URL": other.url(), "OMMD_MODEL": "m-p"}));
        assert_eq!(t_x(&sb, &[]), None, "{layer:?}");
        assert_eq!(other.hits(), 0, "{layer:?}");
        assert!(models(&sb.stub).iter().all(|m| m == "moda"), "{layer:?}");
    }
}

/// 子命令同樣套用：`--list-models` 查詢設定檔指定的端點。
#[test]
fn list_models_uses_the_settings_endpoint() {
    for layer in [Layer::Managed, Layer::Ommd, Layer::Claude] {
        let sb = sandbox();
        let other = Stub::start(sb.path("unused.env"));
        set(&sb, layer, json!({"OMMD_BASE_URL": other.url()}));
        let out = sb.run(&["--list-models"]);
        assert_eq!(out.code, Some(0), "{layer:?}：{}", out.stderr);
        assert_eq!((sb.stub.hits(), other.hits() > 0), (0, true), "{layer:?}");
    }
}

// ---- safe mode ----

/// AC-051-15：safe mode 照常提供 `env`。
#[test]
fn safe_mode_keeps_env() {
    for layer in LAYERS {
        let sb = sandbox().with("T_X", "shell");
        set(&sb, layer, json!({"T_X": "set"}));
        assert_eq!(t_x(&sb, &["--safe-mode"]).as_deref(), Some("set"), "{layer:?}");
    }
}

/// 有 hook 的使用者設定；回傳 (標記檔是否出現, stderr)。
fn run_with_hook(env: serde_json::Value, args: &[&str]) -> (bool, String) {
    let sb = sandbox();
    let hook = json!({"type": "command", "command": format!("touch '{}'", sb.path("hook-ran").display())});
    sb.write(Layer::Ommd.file(), &json!({"env": env, "hooks": {"Stop": [{"hooks": [hook]}]}}));
    let out = print(&sb, args, "hi");
    let root = sb.path("").display().to_string();
    (sb.path("hook-ran").exists(), out.stderr.replace(&root, "ROOT/"))
}

/// AC-051-18：設為真值等同 `--safe-mode`，包括啟動提示與停用的項目。
#[test]
fn settings_can_enable_safe_mode() {
    let (ran, plain) = run_with_hook(json!({}), &[]);
    assert!(ran && !plain.contains(NOTICE), "對照：{plain}");
    let (ran, flag) = run_with_hook(json!({}), &["--safe-mode"]);
    assert!(!ran && flag.contains(NOTICE), "對照：{flag}");
    for value in [json!("1"), json!("TRUE"), json!("yes"), json!("on"), json!(1), json!(true)] {
        let (ran, stderr) = run_with_hook(json!({"CLAUDE_CODE_SAFE_MODE": value}), &[]);
        assert!(!ran, "{value}");
        assert_eq!(stderr, flag, "{value}");
    }
}

/// AC-051-18：不能關閉 `--safe-mode`；其他值不啟用。
#[test]
fn settings_cannot_disable_safe_mode() {
    for value in ["0", "false", "off", ""] {
        let env = json!({"CLAUDE_CODE_SAFE_MODE": value});
        let (ran, stderr) = run_with_hook(env.clone(), &["--safe-mode"]);
        assert!(!ran && stderr.contains(NOTICE), "{value:?}：{stderr}");
        let (ran, stderr) = run_with_hook(env, &[]);
        assert!(ran && !stderr.contains(NOTICE), "{value:?}：{stderr}");
    }
}

/// `doctor` 寫出停用自動更新的來源；設定檔蓋過 shell，專案層不算。
#[test]
fn doctor_names_the_source() {
    let status = |sb: &d145_support::Sandbox| {
        let out = sb.run(&["doctor"]);
        out.stdout.lines().find_map(|l| l.strip_prefix("Auto-updates: ")).expect("有 Auto-updates 一行").to_string()
    };
    for name in ["DISABLE_AUTOUPDATER", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC"] {
        let sb = sandbox();
        set(&sb, Layer::Project, json!({ name: "1" }));
        assert_eq!(status(&sb), "enabled", "{name}");
        set(&sb, Layer::Ommd, json!({ name: "1" }));
        let file = sb.path(Layer::Ommd.file()).display().to_string();
        assert_eq!(status(&sb), format!("disabled (set by settings env: {name} in {file})"));

        let sb = sandbox().with(name, "1");
        assert_eq!(status(&sb), format!("disabled (set by env: {name})"));
        set(&sb, Layer::Ommd, json!({ name: "0" }));
        assert_eq!(status(&sb), "enabled", "{name}");
    }
}

/// 除錯記錄列出套用的變數與檔案，不含值。
#[test]
fn debug_log_names_the_source() {
    let sb = sandbox();
    set(&sb, Layer::Ommd, json!({"T_X": "FAKE-D145-VALUE"}));
    let out = print(&sb, &[], "hi");
    let log = read_debug_log(&sb);
    let file = sb.path(Layer::Ommd.file()).display().to_string();
    assert!(log.lines().any(|l| l.contains("T_X") && l.contains(&file)), "{log}");
    sb.assert_absent("FAKE-D145-VALUE", &out);
}
