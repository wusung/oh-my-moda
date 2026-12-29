//! `dangerouslyDisableSandbox` 參數只在此解讀（SA-354 commit 2 B）。
//!
//! `honored`：設定允許、bwrap 可用、且 `allowUnsandboxedCommands` 為 true 時，模型的要求才會被尊重。
//! `normalize`：參數沒有作用時（未被尊重或值不是布林 `true`）從參數中移除 `dangerouslyDisableSandbox`。
//! `requested`：工具是 `bash` 且參數值為布林 `true`。

use oh_my_moda_config::settings::sandbox::SandboxSettings;
use serde_json::Value;

/// `dangerouslyDisableSandbox` 參數鍵名。
const DANGEROUSLY_DISABLE_SANDBOX: &str = "dangerouslyDisableSandbox";

/// 沙箱外執行是否被設定尊重：`enabled`、`bwrap` 可用、`allowUnsandboxed_commands` 三者都成立。
pub(crate) fn honored(settings: &SandboxSettings) -> bool {
    settings.enabled
        && settings.allow_unsandboxed_commands
        && super::availability::get().bwrap().is_some()
}

/// 工具是 `bash` 且 `dangerouslyDisableSandbox` 為布林 `true`。
pub(crate) fn requested(tool_name: &str, args: &Value) -> bool {
    tool_name == "bash"
        && args
            .get(DANGEROUSLY_DISABLE_SANDBOX)
            .is_some_and(|v| v.as_bool() == Some(true))
}

/// 正規化參數：工具是 `bash` 而參數沒有作用（`honored` 為 false，或值不是布林 `true`）時，
/// 從參數移除 `dangerouslyDisableSandbox`。回傳 (正規化後參數, 是否被要求沙箱外執行)。
pub(crate) fn normalize(
    tool_name: &str,
    args: &Value,
    settings: &SandboxSettings,
) -> (Value, bool) {
    let requested = requested(tool_name, args);
    if requested {
        return (args.clone(), true);
    }
    let mut args = args.clone();
    if let Some(obj) = args.as_object_mut() {
        obj.remove(DANGEROUSLY_DISABLE_SANDBOX);
    }
    (args, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_moda_config::settings::sandbox::SandboxSettings;

    fn settings(allow: bool, enabled: bool) -> SandboxSettings {
        SandboxSettings { enabled, allow_unsandboxed_commands: allow, ..SandboxSettings::default() }
    }

    #[test]
    fn requested_only_bash_with_true() {
        assert!(requested("bash", &serde_json::json!({"dangerouslyDisableSandbox": true})));
        assert!(!requested("bash", &serde_json::json!({"dangerouslyDisableSandbox": false})));
        assert!(!requested("bash", &serde_json::json!({"dangerouslyDisableSandbox": "true"})));
        assert!(!requested("read", &serde_json::json!({"dangerouslyDisableSandbox": true})));
        assert!(!requested("bash", &serde_json::json!({})));
    }

    #[test]
    fn normalize_removes_when_not_requested() {
        let args = serde_json::json!({"command": "ls", "dangerouslyDisableSandbox": true});
        let (out, req) = normalize("bash", &args, &settings(false, true));
        assert!(!req);
        assert!(out.get("dangerouslyDisableSandbox").is_none());
        assert_eq!(out.get("command").and_then(|v| v.as_str()), Some("ls"));
    }

    #[test]
    fn normalize_keeps_when_requested() {
        let args = serde_json::json!({"command": "ls", "dangerouslyDisableSandbox": true});
        let (out, req) = normalize("bash", &args, &settings(true, true));
        assert!(req);
        assert_eq!(out.get("dangerouslyDisableSandbox").and_then(|v| v.as_bool()), Some(true));
    }
}
