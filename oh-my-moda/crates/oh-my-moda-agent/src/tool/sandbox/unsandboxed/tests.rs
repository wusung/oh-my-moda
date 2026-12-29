use super::*;
use serde_json::json;

#[test]
fn only_bash_with_a_boolean_true_is_a_request() {
    assert!(requested("bash", &json!({"command": "ls", "dangerouslyDisableSandbox": true})));
    for args in [json!({}), json!({"dangerouslyDisableSandbox": false}), json!({"dangerouslyDisableSandbox": "true"})] {
        assert!(!requested("bash", &args), "{args}");
    }
    assert!(!requested("read", &json!({"dangerouslyDisableSandbox": true})));
}

/// 設定不允許時移除參數；允許時只留下布林 `true`。
#[test]
fn a_request_without_effect_is_removed() {
    let plain = json!({"command": "ls"});
    for (honored, value, kept) in [
        (true, json!(true), true),
        (false, json!(true), false),
        (true, json!("true"), false),
        (true, json!(false), false),
    ] {
        let sent = json!({"command": "ls", "dangerouslyDisableSandbox": value});
        let mut args = sent.clone();
        keep_if(honored, &mut args);
        assert_eq!(args, if kept { sent } else { plain.clone() }, "honored={honored}，值={value}");
    }
}

/// 沙箱關閉，或 `allowUnsandboxedCommands: false`，參數都沒有作用。
#[test]
fn settings_decide_whether_the_request_is_honored() {
    for (enabled, allow) in [(false, true), (true, false)] {
        let settings = SandboxSettings { enabled, allow_unsandboxed_commands: allow, ..SandboxSettings::default() };
        assert!(!honored(&settings));
        let mut args = json!({"command": "ls", "dangerouslyDisableSandbox": true});
        normalize("bash", &mut args, &settings);
        assert_eq!(args, json!({"command": "ls"}), "enabled={enabled}，allow={allow}");
    }
    // 其他工具的參數不動。
    let mut args = json!({"dangerouslyDisableSandbox": true});
    normalize("mcp__s__t", &mut args, &SandboxSettings::default());
    assert_eq!(args, json!({"dangerouslyDisableSandbox": true}));
}
