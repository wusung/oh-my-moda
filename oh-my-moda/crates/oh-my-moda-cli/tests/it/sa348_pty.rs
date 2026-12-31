//! SA-348（REQ-311 批次 1b，E4／E12 的顯示）：互動模式（PTY）下，非阻擋的外掛 hook 失敗會顯示在畫面上，
//! 而且 Bash 照常執行。`-p` 不顯示非阻擋失敗（D-075，見 sa348_run_hooks.rs），所以顯示只在這裡驗證。
#![cfg(target_os = "linux")]

use crate::d184_support::{Sandbox, tool};
use crate::d184_support;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// 外掛目錄：hooks 檔與可選的腳本（`(檔名, 內容, 是否可執行)`）。
fn plugin(sb: &Sandbox, dir: &str, hooks: Value, script: Option<(&str, &str, bool)>) -> PathBuf {
    let root = sb.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": dir}).to_string()).unwrap();
    std::fs::write(root.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    if let Some((file, body, exec)) = script {
        use std::os::unix::fs::PermissionsExt;
        let path = root.join(file);
        std::fs::write(&path, body).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(if exec { 0o755 } else { 0o644 })).unwrap();
    }
    root
}

fn bash(command: &str) -> Value {
    tool("bash", json!({"command": command}))
}

/// 等到檔案出現（Bash 照常執行）。
fn wait_file(path: &Path) {
    let start = Instant::now();
    while !path.exists() {
        assert!(start.elapsed() < Duration::from_secs(20), "Bash 應照常執行，但 {} 沒有出現", path.display());
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// E4（無執行權限）：畫面顯示 hook 失敗與原因，Bash 照常執行。
#[test]
fn pty_no_exec_permission_failure_is_shown_and_bash_runs() {
    let sb = Sandbox::new();
    let hooks = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": r#""${CLAUDE_PLUGIN_ROOT}"/run.sh"#}]}]}});
    let root = plugin(&sb, "pty-noexec", hooks, Some(("run.sh", "#!/bin/sh\nexit 0\n", false)));
    let (tui, _stub) = sb.turn(
        &["--plugin-dir", root.to_str().unwrap(), "--permission-mode", "bypassPermissions"],
        vec![bash(&format!("touch {}", sb.path("proj/m1").display())), json!({"type": "text", "text": "done"})],
    );
    tui.wait_for("PreToolUse:Bash hook failed");
    tui.wait_for("Permission denied");
    wait_file(&sb.path("proj/m1"));
}

/// E4（會話中移走外掛目錄）：第一個 Bash 移走目錄，第二個 Bash 觸發失敗；畫面顯示「外掛目錄不存在」，第二個 Bash 照常執行。
#[test]
fn pty_moved_plugin_directory_failure_is_shown_and_bash_runs() {
    let sb = Sandbox::new();
    let hooks = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "exit 0"}]}]}});
    let root = plugin(&sb, "pty-moved", hooks, None);
    let gone = sb.path("pty-moved.gone");
    let (tui, _stub) = sb.turn(
        &["--plugin-dir", root.to_str().unwrap(), "--permission-mode", "bypassPermissions"],
        vec![
            bash(&format!("mv {} {}", root.display(), gone.display())),
            bash(&format!("touch {}", sb.path("proj/m2").display())),
        ],
    );
    tui.wait_for("Plugin directory does not exist");
    wait_file(&sb.path("proj/m2"));
}

/// E12（user_config）：畫面說明不支援 `${user_config.…}`，hook 不執行，Bash 照常執行。
#[test]
fn pty_user_config_placeholder_is_explained_and_bash_runs() {
    let sb = Sandbox::new();
    let flag = sb.path("proj/hook-ran");
    let hooks = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command",
        "command": format!("touch {}; echo ${{user_config.token}}", flag.display())}]}]}});
    let root = plugin(&sb, "pty-userconfig", hooks, None);
    let (tui, _stub) = sb.turn(
        &["--plugin-dir", root.to_str().unwrap(), "--permission-mode", "bypassPermissions"],
        vec![bash(&format!("touch {}", sb.path("proj/m3").display()))],
    );
    tui.wait_for("user_config");
    wait_file(&sb.path("proj/m3"));
    assert!(!flag.exists(), "含 ${{user_config.}} 的 hook 不可執行");
}
