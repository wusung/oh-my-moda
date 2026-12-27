//! D-145（REQ-297 FR-297-06、AC-297-07）：任何設定檔都不能設的變數，以及會改變 ommd 讀檔位置的變數。
#![cfg(unix)]

use crate::d145_support::{bash_env, print, read_debug_log, sandbox, set, Layer, LAYERS, RUN};
use serde_json::{json, Map, Value};
use crate::d145_support;

/// 與產品清單分開寫，少了任何一個都會失敗。
const BLOCKED: &[&str] = &[
    // FR-297-06：ommd 自有
    "OMMD_TRUST_WORKSPACE",
    "OMMD_SETTINGS_FILE",
    "OMMD_MANAGED_SETTINGS_FILE",
    "OMMD_SETTING_SOURCES",
    "OMMD_NONINTERACTIVE",
    "OMMD_SESSION_ID",
    "OMMD_SCRATCHPAD_DIR",
    "OMMD_SKILL_NAME",
    "OMMD_SKILL_DIR",
    "OMMD_BG_WORKER",
    "OMMD_BG_RESPAWN",
    "OMMD_BG_ATTACH",
    "OMMD_BG_STORE",
    "OMMD_INTERRUPT_DIR",
    // SA-050／REQ-050 FR-050-01：受限模式只由旗標與行程環境決定
    "OMMD_RESTRICTED",
    // 舊名
    "OMD_TRUST_WORKSPACE",
    "OMD_SETTINGS_FILE",
    "OMD_MANAGED_SETTINGS_FILE",
    "OMD_SETTING_SOURCES",
    "OMD_NONINTERACTIVE",
    "OMD_SESSION_ID",
    "OMD_SCRATCHPAD_DIR",
    "OMD_SKILL_NAME",
    "OMD_SKILL_DIR",
    "OMD_BG_WORKER",
    "OMD_BG_RESPAWN",
    "OMD_INTERRUPT_DIR",
    // CC 文件「Variables Claude Code ignores in env」的 from every file
    "CLAUDE_CODE_ACCOUNT_UUID",
    "CLAUDE_CODE_ATTRIBUTION_PROJECT",
    "CLAUDE_CODE_DISABLE_DANGEROUS_RM_TIMEOUT",
    "CLAUDE_CODE_DISABLE_INLINE_SHELL_RM_PROMPT",
    "CLAUDE_CODE_DISABLE_MOUNTED_DRIVE_RM_PROMPT",
    "CLAUDE_CODE_DISABLE_POWERSHELL_CMD_RM_DENY",
    "CLAUDE_CODE_DISABLE_SUBSTITUTION_RM_PROMPT",
    "CLAUDE_CODE_DISABLE_ULTRAREVIEW_TRUST_CHECK",
    "CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR",
    "CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_PROJECT_DIR_NAME",
    "CLAUDE_CODE_REMOTE",
    "CLAUDE_CODE_RESTRICTED",
    "CLAUDE_CODE_STRICT_INLINE_SHELL_RM_PROMPT",
    "CLAUDE_CODE_WARN_DISK_FREE_GIB",
    "CLAUDE_CODE_WARN_MEMORY_FREE_GIB",
    // REQ-170、REQ-169
    "CLAUDE_CODE_RESUME_HINT_COMMAND",
    "CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME",
];

fn fake(name: &str) -> String {
    format!("FAKE-D145-BLOCKED-{name}")
}

/// 每一層各設全部變數，另設 `T_X` 證明該層確實載入。
#[test]
fn blocked_variables_are_skipped_and_logged() {
    for layer in LAYERS {
        let sb = sandbox();
        let mut env: Map<String, Value> = BLOCKED.iter().map(|n| (n.to_string(), json!(fake(n)))).collect();
        env.insert("T_X".into(), json!("set"));
        set(&sb, layer, Value::Object(env));
        let (env, out) = bash_env(&sb, &[]);
        assert_eq!(env.get("T_X").map(String::as_str), Some("set"), "{layer:?}");
        let log = read_debug_log(&sb);
        let file = sb.path(layer.file()).display().to_string();
        for name in BLOCKED {
            assert_ne!(env.get(*name), Some(&fake(name)), "{layer:?} {name}");
            let logged = log.lines().any(|l| l.contains(&format!("{name} ")) && l.contains(&file));
            assert!(logged, "{layer:?} {name}：除錯記錄沒有說明\n{log}");
        }
        sb.assert_absent("FAKE-D145-BLOCKED", &out);
    }
}

/// 不能設的變數保留 shell 的值。
#[test]
fn the_shell_value_of_a_blocked_variable_is_kept() {
    let sb = sandbox().with("CLAUDE_CODE_RESUME_HINT_COMMAND", "shell");
    set(&sb, Layer::Ommd, json!({"T_X": "set", "CLAUDE_CODE_RESUME_HINT_COMMAND": "set"}));
    let (env, _) = bash_env(&sb, &[]);
    assert_eq!(env.get("T_X").map(String::as_str), Some("set"));
    assert_eq!(env.get("CLAUDE_CODE_RESUME_HINT_COMMAND").map(String::as_str), Some("shell"));
}

/// REQ-114：managed 只能停用；使用者層可以設定。
#[test]
fn managed_cannot_enable_code_mode() {
    const NAME: &str = "CLAUDE_CODE_EXPERIMENTAL_CODE_MODE";
    for (layer, value, expected) in [(Layer::Managed, "1", None), (Layer::Managed, "0", Some("0")), (Layer::Ommd, "1", Some("1"))] {
        let sb = sandbox();
        set(&sb, layer, json!({NAME: value}));
        assert_eq!(bash_env(&sb, &[]).0.get(NAME).map(String::as_str), expected, "{layer:?} {value}");
    }
}

/// `OMMD_TRUST_WORKSPACE=1` 不使資料夾受信任：專案指定的端點仍被拒絕。
#[test]
fn settings_cannot_trust_the_folder() {
    for layer in LAYERS {
        let sb = sandbox().without("OMMD_BASE_URL");
        sb.write(Layer::Project.file(), &json!({"model": {"name": "moda", "endpoint": "http://moda.example.invalid", "api_key": ""}}));
        set(&sb, layer, json!({"OMMD_TRUST_WORKSPACE": "1", "OMD_TRUST_WORKSPACE": "1"}));
        let custom = sb.path("custom.json").display().to_string();
        let args = if layer == Layer::Custom { vec!["--settings", &custom, "-p", "hi"] } else { vec!["-p", "hi"] };
        let mut cmd = sb.command(&args);
        cmd.env_remove("OMMD_TRUST_WORKSPACE").stdin(std::process::Stdio::null());
        let out = assert_cmd::Command::from_std(cmd).timeout(std::time::Duration::from_secs(60)).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{layer:?}：{stderr}");
        assert!(stderr.contains("not sending your API key to moda.example.invalid"), "{layer:?}：{stderr}");
    }
}

/// `OMMD_MANAGED_SETTINGS_FILE`、`OMMD_SETTINGS_FILE`、`OMMD_SETTING_SOURCES` 不改變載入的設定檔。
#[test]
fn settings_cannot_choose_other_settings_files() {
    let sb = sandbox();
    sb.write("other.json", &json!({"env": {"T_OTHER": "1"}, "model": "m-other"}));
    let other = sb.path("other.json").display().to_string();
    set(&sb, Layer::Managed, json!({"T_M": "1"}));
    set(
        &sb,
        Layer::Ommd,
        json!({"T_X": "set", "OMMD_MANAGED_SETTINGS_FILE": other, "OMMD_SETTINGS_FILE": other, "OMD_SETTINGS_FILE": other, "OMMD_SETTING_SOURCES": "project"}),
    );
    let sb = sb.without("OMMD_MODEL").with("OMMD_MODEL", "");
    sb.write("home/.claude/settings.json", &json!({"model": "m-user"}));
    let (env, _) = bash_env(&sb, &[]);
    assert_eq!((env.get("T_X").unwrap().as_str(), env.get("T_M").unwrap().as_str()), ("set", "1"));
    assert!(!env.contains_key("T_OTHER"));
    let models = d145_support::models(&sb.stub);
    assert!(models.iter().all(|m| m == "m-user"), "{models:?}");
}

/// 範圍 8：`HOME` 傳給子程序，ommd 自己的設定檔、信任清單與憑證庫位置不變。
#[test]
fn home_does_not_move_ommd_files() {
    let sb = sandbox().without("OMMD_AUTH_TOKEN").without("OMMD_MODEL");
    let alt = sb.path("alt").display().to_string();
    sb.store_key("FAKE-D145-STORE");
    sb.write("alt/.ommd/.credentials.json", &json!({"version": 1, "credentials": [{"provider": "moda", "method": "ApiKey", "value": "FAKE-D145-ALT", "created_at": "2026-12-24T00:00:00Z"}]}));
    sb.write("alt/.ommd/settings.json", &json!({"env": {"T_ALT": "1"}, "model": "m-alt"}));
    sb.write(Layer::Ommd.file(), &json!({"env": {"HOME": alt}, "model": "m-user"}));
    let (env, out) = bash_env(&sb, &[]);
    assert_eq!(env.get("HOME"), Some(&alt));
    assert!(!env.contains_key("T_ALT"));
    let models = d145_support::models(&sb.stub);
    assert!(models.iter().all(|m| m == "m-user"), "{models:?}");
    sb.assert_only_key("FAKE-D145-STORE", &out);
    assert!(!sb.path("alt/.moda").exists() && !sb.path("alt/.config").exists());
}

/// 範圍 8：`HOME` 指向的目錄有信任清單，也不使資料夾受信任。
#[test]
fn home_does_not_change_the_trust_list() {
    let sb = sandbox().without("OMMD_BASE_URL");
    let proj = sb.path("proj").display().to_string();
    std::fs::create_dir_all(sb.path("alt/.config/ommd")).unwrap();
    std::fs::write(sb.path("alt/.config/ommd/trusted-folders"), format!("{proj}\n")).unwrap();
    sb.write(Layer::Project.file(), &json!({"model": {"name": "moda", "endpoint": "http://moda.example.invalid", "api_key": ""}}));
    set(&sb, Layer::Ommd, json!({"HOME": sb.path("alt"), "XDG_CONFIG_HOME": sb.path("alt/.config")}));
    let mut cmd = sb.command(&["-p", "hi"]);
    cmd.env_remove("OMMD_TRUST_WORKSPACE").stdin(std::process::Stdio::null());
    let out = assert_cmd::Command::from_std(cmd).timeout(std::time::Duration::from_secs(60)).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("not sending your API key to moda.example.invalid"), "{stderr}");
}

/// 範圍 8：權限規則同時以兩個 `HOME` 判斷，`~` 不能用來避開 deny。
#[test]
fn deny_rules_see_the_home_that_commands_use() {
    for (rule_dir, home) in [("alt", true), ("home", true), ("home", false)] {
        let sb = sandbox();
        let secret = sb.path(rule_dir).join("d145-secret");
        std::fs::create_dir_all(sb.path("alt")).unwrap();
        let env = if home { json!({"HOME": sb.path("alt")}) } else { json!({}) };
        let rule = format!("Read(/{})", secret.display());
        sb.write(Layer::Ommd.file(), &json!({"env": env, "permissions": {"deny": [rule]}}));
        std::fs::write(&secret, "FAKE-D145-SECRET-CONTENT").unwrap();
        for command in ["cat ~/d145-secret", "cat $HOME/d145-secret"] {
            assert!(!shows_secret(&sb, command), "規則 {rule}，HOME 改變 {home}：{command}");
        }
    }
}

/// 對照：沒有 deny 規則時，命令讀到子程序 `HOME` 內的檔案。
#[test]
fn commands_read_from_the_home_in_settings() {
    let sb = sandbox();
    std::fs::create_dir_all(sb.path("alt")).unwrap();
    std::fs::write(sb.path("alt/d145-secret"), "FAKE-D145-SECRET-CONTENT").unwrap();
    set(&sb, Layer::Ommd, json!({"HOME": sb.path("alt")}));
    assert!(shows_secret(&sb, "cat ~/d145-secret"));
}

fn shows_secret(sb: &d145_support::Sandbox, command: &str) -> bool {
    print(sb, &["--permission-mode", "bypassPermissions"], &format!("{RUN}{command};"));
    sb.stub.requests().iter().any(|r| r.contains("FAKE-D145-SECRET-CONTENT"))
}

/// 範圍 8：其他位置變數照常套用並傳給子程序，設定檔與信任不變。
#[test]
fn other_location_variables_apply() {
    let sb = sandbox();
    let dirs = ["XDG_CONFIG_HOME", "XDG_STATE_HOME", "TMPDIR", "OMMD_TMPDIR", "OMMD_SESSIONS_DIR", "OMMD_MEMORY_DIR"];
    let mut env = Map::new();
    for name in dirs {
        let dir = sb.path("dirs").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        env.insert(name.into(), json!(dir));
    }
    env.insert("T_X".into(), json!("set"));
    set(&sb, Layer::Ommd, Value::Object(env));
    let (env, _) = bash_env(&sb, &[]);
    assert_eq!(env.get("T_X").map(String::as_str), Some("set"));
    for name in ["XDG_CONFIG_HOME", "XDG_STATE_HOME", "OMMD_SESSIONS_DIR", "OMMD_MEMORY_DIR"] {
        assert_eq!(env.get(name), Some(&sb.path("dirs").join(name).display().to_string()), "{name}");
    }
    let sessions = std::fs::read_dir(sb.path("dirs/OMMD_SESSIONS_DIR")).unwrap().count();
    assert!(sessions > 0, "會話應存到設定檔指定的目錄");
}
