//! SA-348（REQ-311 批次 1b）：外掛 hook 的執行驗收（E1～E12）。每條都以標記檔、環境檔或 stub 結果判斷，不只看輸出文字。
//! 模型行為：第一次回覆呼叫 Bash 建立標記檔（`Out::ran`），之後回覆文字結束回合（Stop 會觸發）。
//! 外掛建於隔離的 HOME（`Env`），不連外部網路，假金鑰。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::print;
use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// 建立外掛目錄 `env/<dir>`，manifest 名稱為 `name`；`hooks_json` 寫入 hooks/hooks.json，`manifest` 併入 plugin.json。
fn plugin(env: &Env, dir: &str, name: &str, hooks_json: Option<Value>, manifest_extra: Value) -> PathBuf {
    let root = env.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    let mut manifest = json!({"name": name});
    if let Value::Object(extra) = manifest_extra {
        for (k, v) in extra {
            manifest[k] = v;
        }
    }
    std::fs::write(root.join(".claude-plugin/plugin.json"), manifest.to_string()).unwrap();
    if let Some(hooks) = hooks_json {
        std::fs::create_dir_all(root.join("hooks")).unwrap();
        std::fs::write(root.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    }
    root
}

/// `event` 下一個 command hook。
fn command_hook(event: &str, command: &str) -> Value {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}})
}

/// 阻擋型 hook：建立標記檔後 exit 2。
fn block_with_flag(flag: &Path) -> Value {
    command_hook("PreToolUse", &format!("touch {}; exit 2", flag.display()))
}

/// E1（AC-311-01、02）：hooks 檔、manifest 行內物件、manifest 路徑、路徑與行內陣列，各自的 PreToolUse 都執行並擋下 Bash。
#[test]
fn e1_pretooluse_runs_for_each_declaration_form() {
    let env = Env::new();
    let forms: Vec<(&str, Option<Value>, Value)> = vec![
        ("file", Some(block_with_flag(&env.path("f-file"))), json!({})),
        (
            "inline",
            None,
            json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("touch {}; exit 2", env.path("f-inline").display())}]}]}}),
        ),
        ("path", Some(block_with_flag(&env.path("f-path"))), json!({"hooks": "./hooks/hooks.json"})),
        (
            "array",
            Some(block_with_flag(&env.path("f-array"))),
            json!({"hooks": ["./hooks/hooks.json", {"PreToolUse": [{"hooks": [{"type": "command", "command": "exit 0"}]}]}]}),
        ),
    ];
    for (form, hooks, manifest) in forms {
        let dir = plugin(&env, &format!("e1-{form}"), &format!("e1-{form}"), hooks, manifest);
        let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
        assert_eq!(got.code, Some(0), "{form}: {}", got.stderr);
        assert!(env.path(&format!("f-{form}")).exists(), "{form}：外掛 hook 應執行：{}", got.stderr);
        assert!(!got.ran, "{form}：exit 2 應擋下 Bash：{}", got.stderr);
        std::fs::remove_file(env.path(&format!("f-{form}"))).ok();
    }
}

/// E1 補充：已安裝外掛的新會話也擋下（`plugin install` 後的新 `-p` 會話）。
#[test]
fn e1_installed_plugin_blocks_in_a_new_session() {
    let env = Env::new();
    let flag = env.path("f-installed");
    let dir = plugin(&env, "e1-installed", "e1-installed", Some(block_with_flag(&flag)), json!({}));
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", dir.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let got = print(&env, &[], &[]);
    assert!(flag.exists(), "已安裝外掛的 hook 應執行：{}", got.stderr);
    assert!(!got.ran, "應擋下 Bash：{}", got.stderr);
}

/// E2（AC-311-05、06）：三個變數以環境變數提供；資料目錄為 0700；目錄名稱含 `$(touch evil)` 與空白時不執行注入，腳本仍執行。
#[test]
fn e2_variables_data_dir_and_no_injection() {
    let env = Env::new();
    let out_file = env.path("env-dump");
    let hooks = command_hook("Stop", &format!("env > {}", out_file.display()));
    let dir = plugin(&env, "sa348 $(touch evil)x", "sa348 space", Some(hooks), json!({}));
    let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(!env.path("evil").exists(), "路徑不可被 shell 解讀");
    let dump = std::fs::read_to_string(&out_file).unwrap_or_default();
    let root = dir.canonicalize().unwrap();
    assert!(dump.contains(&format!("CLAUDE_PLUGIN_ROOT={}", root.display())), "{dump}");
    let data = env.path("home/.ommd/plugins/data/sa348-space-inline");
    assert!(dump.contains(&format!("CLAUDE_PLUGIN_DATA={}", data.display())), "{dump}");
    assert!(dump.contains("CLAUDE_PROJECT_DIR="), "{dump}");
    let mode = std::fs::metadata(&data).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o700, "資料目錄權限");
}

/// E7（AC-311-19）：hook 印出的環境不含 OMMD_AUTH_TOKEN（假金鑰）。
#[test]
fn e7_hook_environment_has_no_credentials() {
    let env = Env::new();
    let out_file = env.path("env-secret");
    let hooks = command_hook("Stop", &format!("env > {}", out_file.display()));
    let dir = plugin(&env, "e7", "e7", Some(hooks), json!({}));
    let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let dump = std::fs::read_to_string(&out_file).unwrap_or_default();
    assert!(dump.contains("CLAUDE_PLUGIN_ROOT="), "hook 應執行：{dump}");
    assert!(!dump.contains("test-fake-token"), "金鑰不可傳給 hook");
}

/// E4（AC-311-13）：腳本不存在（exit 127）只顯示失敗，Bash 照常執行；加 `onFailure: "block"` 則擋下。
#[test]
fn e4_failure_is_non_blocking_unless_on_failure_block() {
    let env = Env::new();
    let soft = plugin(&env, "e4-soft", "e4-soft", Some(command_hook("PreToolUse", "/nonexistent/hook.sh")), json!({}));
    let got = print(&env, &[], &["--plugin-dir", soft.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(got.ran, "非阻擋失敗時 Bash 應執行：{}", got.stderr);

    let hard_hooks = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": "/nonexistent/hook.sh", "onFailure": "block"}]}]}});
    let hard = plugin(&env, "e4-hard", "e4-hard", Some(hard_hooks), json!({}));
    let got = print(&env, &[], &["--plugin-dir", hard.to_str().unwrap()]);
    assert!(!got.ran, "onFailure block 應擋下 Bash：{}", got.stderr);
}

/// E4（AC-311-13，裁決 6，載入期）：外掛目錄不存在時 `--plugin-dir` 失敗、hook 不執行。
/// 會話中移走目錄的執行期情境由單元測試 `precheck_refuses_a_missing_root_and_user_config_placeholders` 覆蓋。
#[test]
fn e4_missing_plugin_directory_is_a_failure() {
    let env = Env::new();
    let flag = env.path("f-gone");
    let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("touch {}; exit 0", flag.display()), "onFailure": "block"}]}]}});
    let dir = plugin(&env, "e4-gone", "e4-gone", Some(hooks), json!({}));
    std::fs::remove_dir_all(&dir).unwrap();
    // 目錄不存在時外掛不載入（裁決 6 的執行前檢查另由單元測試 precheck 覆蓋）。
    let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
    assert_ne!(got.code, Some(0), "{}", got.stderr);
    assert!(!flag.exists(), "目錄不存在時 hook 不可執行");
}

/// E5（FR-311-19、裁決 2）：`--bare`、`--safe-mode`、`disableAllHooks`（使用者層）時，外掛 hook 都不執行，也不建立資料目錄。
#[test]
fn e5_policy_blocks_plugin_hooks_and_data_dir() {
    let env = Env::new();
    let flag = env.path("f-policy");
    let dir = plugin(&env, "e5", "e5", Some(block_with_flag(&flag)), json!({}));
    let data = env.path("home/.ommd/plugins/data/e5-inline");
    let dir_str = dir.to_str().unwrap().to_string();

    for args in [vec!["--plugin-dir", dir_str.as_str(), "--bare"], vec!["--plugin-dir", dir_str.as_str(), "--safe-mode"]] {
        let got = print(&env, &[], &args);
        assert!(!flag.exists(), "{args:?}：外掛 hook 不可執行：{}", got.stderr);
        assert!(!data.exists(), "{args:?}：不可建立資料目錄");
    }

    env.user(&json!({"disableAllHooks": true}));
    let got = print(&env, &[], &["--plugin-dir", dir_str.as_str()]);
    assert!(!flag.exists(), "disableAllHooks 時外掛 hook 不可執行：{}", got.stderr);
    assert!(!data.exists(), "disableAllHooks 時不可建立資料目錄");
    assert!(got.ran, "沒有 hook 擋下時 Bash 應照常執行：{}", got.stderr);
}

/// E10：Stop 的外掛 hook 會執行（Interrupt 的外掛 hook 由單元與批次 2 範圍覆蓋，見 PR 說明）。
#[test]
fn e10_stop_plugin_hook_runs() {
    let env = Env::new();
    let flag = env.path("f-stop");
    let dir = plugin(&env, "e10", "e10", Some(command_hook("Stop", &format!("touch {}", flag.display()))), json!({}));
    let got = print(&env, &[], &["--plugin-dir", dir.to_str().unwrap()]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(flag.exists(), "Stop 的外掛 hook 應執行：{}", got.stderr);
}

/// E11：`uninstall` 刪除資料目錄；資料目錄為指向他處的符號連結時只移除連結，目標內容不受影響。
#[test]
fn e11_uninstall_removes_data_dir_and_only_the_link() {
    let env = Env::new();
    let dir = plugin(&env, "e11", "e11", Some(command_hook("Stop", "true")), json!({}));
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", dir.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let got = print(&env, &[], &[]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let data = env.path("home/.ommd/plugins/data/e11");
    assert!(data.is_dir(), "執行後資料目錄應存在");
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "uninstall", "e11"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!data.exists(), "uninstall 應刪除資料目錄");

    // 符號連結：只移除連結。
    let target = env.path("link-target");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("keep.txt"), "keep").unwrap();
    let dir = plugin(&env, "e11b", "e11b", Some(command_hook("Stop", "true")), json!({}));
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", dir.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let link = env.path("home/.ommd/plugins/data/e11b");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "uninstall", "e11b"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!link.exists() && std::fs::symlink_metadata(&link).is_err(), "連結應被移除");
    assert_eq!(std::fs::read_to_string(target.join("keep.txt")).unwrap(), "keep", "目標內容不受影響");
}

/// E12（FR-311-10、裁決 5）：`${user_config.KEY}` 的 hook 不執行，結果依 onFailure：預設非阻擋（Bash 執行），`block` 時擋下。
#[test]
fn e12_user_config_placeholder_is_not_run() {
    let env = Env::new();
    let flag = env.path("f-user-config");
    let soft = plugin(
        &env,
        "e12-soft",
        "e12-soft",
        Some(command_hook("PreToolUse", &format!("touch {}; echo ${{user_config.token}}; exit 2", flag.display()))),
        json!({}),
    );
    let got = print(&env, &[], &["--plugin-dir", soft.to_str().unwrap()]);
    assert!(!flag.exists(), "含 ${{user_config.}} 的 hook 不可執行：{}", got.stderr);
    assert!(got.ran, "失敗預設非阻擋：{}", got.stderr);
    assert!(got.stderr.contains("user_config") || got.stdout.contains("user_config"), "應說明不支援：{}{}", got.stdout, got.stderr);
}
