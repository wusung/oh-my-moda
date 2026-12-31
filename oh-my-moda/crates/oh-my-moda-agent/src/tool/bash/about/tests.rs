use crate::tool::bash::SandboxStatus;
use crate::tool::{BashTool, Tool};
use oh_my_moda_config::bash_script::ShellKind;

use super::description;

const PARAMETER: &str = "dangerouslyDisableSandbox";

fn tool(status: SandboxStatus) -> BashTool {
    BashTool::new().with_sandbox_status(status)
}

/// SA-354：沙箱不可用時，工具定義不提到沙箱。
#[test]
fn definition_does_not_mention_the_sandbox_when_unavailable() {
    let tool = tool(SandboxStatus::Unavailable);
    assert!(!tool.description().contains("sandbox"), "{}", tool.description());
    assert!(!tool.input_schema().to_string().contains("andbox"), "{}", tool.input_schema());
}

/// 可用與停用時只多一個參數，其餘定義不變；說明各自符合狀態。
#[test]
fn definition_adds_one_parameter_and_states_whether_it_works() {
    let plain = tool(SandboxStatus::Unavailable);
    for (status, about, parameter) in [
        (SandboxStatus::Available, "only when the user explicitly asks", "Defaults to false"),
        (SandboxStatus::Disabled, "is disabled by the settings", "Disabled by the settings"),
    ] {
        let tool = tool(status);
        let description = tool.description();
        assert!(description.starts_with(&plain.description()), "{status:?}：{description}");
        assert!(description.contains(about), "{status:?}：{description}");

        let mut schema = tool.input_schema();
        let properties = schema["properties"].as_object_mut().unwrap();
        let added = properties.remove(PARAMETER).unwrap();
        assert_eq!(added["type"], "boolean", "{status:?}");
        assert!(added["description"].as_str().unwrap().contains(parameter), "{status:?}：{added}");
        assert_eq!(schema, plain.input_schema(), "{status:?}：其餘參數與必填欄位不變");
    }
}

/// 時間上限句隨背景支援與否切換：兩種 shell × 四種 (bare, background_disabled) 組合。
#[test]
fn the_time_limit_sentence_depends_on_background_support() {
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        for (bare, background_disabled) in [
            (false, false),
            (true, false),
            (false, true),
            (true, true),
        ] {
            let d = description(shell, bare, background_disabled);
            assert!(
                d.contains("Prefer absolute paths over cd."),
                "shell={shell:?} bare={bare} disabled={background_disabled}: {d}"
            );
            if !bare && !background_disabled {
                assert!(d.contains("is moved to the background"), "shell={shell:?}: {d}");
                assert!(!d.contains("is stopped. To wait"), "shell={shell:?}: {d}");
            } else {
                assert!(d.contains("is stopped. To wait"), "shell={shell:?}: {d}");
                assert!(!d.contains("is moved to the background"), "shell={shell:?}: {d}");
            }
        }
    }
}

/// 句與句之間只有一個空格，不黏連、不留兩個空格。
#[test]
fn sentences_are_separated_by_a_space() {
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        for (bare, background_disabled) in [
            (false, false),
            (true, false),
            (false, true),
            (true, true),
        ] {
            let d = description(shell, bare, background_disabled);
            assert!(d.contains("package management. Prefer absolute paths"), "shell={shell:?}: {d}");
            assert!(d.contains("in your reply. A "), "shell={shell:?}: {d}");
            assert!(!d.contains("  "), "shell={shell:?}: {d}");
        }
    }
}
