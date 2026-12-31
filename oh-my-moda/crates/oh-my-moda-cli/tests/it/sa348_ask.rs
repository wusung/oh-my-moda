//! SA-348（REQ-311 批次 1b，E3 ask）：外掛 hook 回傳 `ask` 時，互動詢問畫面標示來源 `[plugin:g]`，選擇拒絕後工具不執行。
#![cfg(target_os = "linux")]

use crate::d184_support::{Sandbox, tool};
use crate::d184_support;
use serde_json::json;

const ASK: &str = "Allow this action? [y/n]: ";

#[test]
fn e3_plugin_ask_names_the_plugin_source() {
    let sb = Sandbox::new();
    let plugin = sb.path("plugin");
    std::fs::create_dir_all(plugin.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(plugin.join("hooks")).unwrap();
    std::fs::write(plugin.join(".claude-plugin/plugin.json"), json!({"name": "g"}).to_string()).unwrap();
    let out = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask",
        "permissionDecisionReason": "WHY-plugin"}});
    std::fs::write(plugin.join("out.json"), out.to_string()).unwrap();
    let hooks = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command",
        "command": format!("cat '{}'", plugin.join("out.json").display())}]}]}});
    std::fs::write(plugin.join("hooks/hooks.json"), hooks.to_string()).unwrap();

    let (mut tui, _stub) = sb.turn(
        &["--plugin-dir", plugin.to_str().unwrap(), "--permission-mode", "default"],
        vec![tool("bash", json!({"command": format!("touch {}", sb.path("proj/m1").display())}))],
    );
    tui.wait_for(ASK);
    let shown = tui.raw();
    let at = shown.find(ASK).unwrap();
    let prompt = &shown[..at];
    assert!(prompt.contains("[plugin:g] WHY-plugin"), "詢問畫面應標示外掛來源：{prompt:?}");
    tui.send("\x04");
    std::thread::sleep(std::time::Duration::from_secs(2));
    assert!(!sb.path("proj/m1").exists(), "拒絕後工具不可執行");
}
