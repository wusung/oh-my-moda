//! D-141／D-142：內層區段須為物件；鍵名逐層統一後才合併。
use super::super::layer_merge::merge_paths;
use super::super::Settings;
use super::*;
use serde_json::{json, Value};

/// 合併使用者層（低）與專案層（高）的 `sandbox`，回傳 (設定, 是否 fail-closed, 警告)。
fn merge(user: Value, project: Value) -> (SandboxSettings, bool, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let candidates = [("project", project), ("user", user)]
        .into_iter()
        .map(|(layer, sandbox)| {
            let path = dir.path().join(format!("{layer}.json"));
            std::fs::write(&path, json!({"sandbox": sandbox}).to_string()).unwrap();
            (layer.to_string(), path)
        })
        .collect();
    let (mut warnings, mut sources) = (Vec::new(), Vec::new());
    let (layer, fail, _) = merge_paths(candidates, &mut warnings, &mut sources);
    (layer.expect("至少一層").2.sandbox, fail.is_some(), warnings)
}

#[test]
fn non_object_inner_section_fails_closed_and_keeps_lower_layer() {
    let user = json!({
        "enabled": true,
        "filesystem": {"denyRead": ["/secret"]},
        "network": {"allowedDomains": ["example.com"]},
        "certificateMasking": {"paths": ["/cert"]},
    });
    for section in ["filesystem", "network", "certificateMasking", "certificate_masking"] {
        for bad in [json!([]), json!([[], [], []]), json!("x"), json!(1), json!(null)] {
            let (s, fail, warnings) = merge(user.clone(), json!({"enabled": false, section: bad}));
            assert!(fail, "{section}={bad}");
            assert!(s.enabled, "{section}={bad}：該層整個 sandbox 不得參與合併");
            assert_eq!(s.filesystem.deny_read, ["/secret"], "{section}={bad}");
            assert_eq!(s.network.allowed_domains, ["example.com"], "{section}={bad}");
            assert_eq!(s.certificate_masking.paths, [PathBuf::from("/cert")], "{section}={bad}");
            let hits = warnings.iter().filter(|w| w.contains("sandbox：") && w.contains("必須是 JSON 物件"));
            assert_eq!(hits.count(), 1, "{section}={bad}：{warnings:?}");
        }
    }
}

const CAMEL: [&str; 4] =
    ["excludedCommands", "failIfUnavailable", "allowUnsandboxedCommands", "certificateMasking"];
const SNAKE: [&str; 4] =
    ["excluded_commands", "fail_if_unavailable", "allow_unsandboxed_commands", "certificate_masking"];

fn four_keys(names: [&str; 4], on: bool, item: &str) -> Value {
    json!({names[0]: [item], names[1]: on, names[2]: on, names[3]: {"paths": [item]}})
}

/// 純量高層覆蓋，陣列串接；兩種寫法在不同層混用時結果相同。
#[test]
fn four_keys_merge_across_layers_in_any_spelling() {
    for (user, project) in [(CAMEL, CAMEL), (SNAKE, CAMEL), (CAMEL, SNAKE), (SNAKE, SNAKE)] {
        for on in [true, false] {
            let (s, fail, warnings) = merge(four_keys(user, !on, "low"), four_keys(project, on, "high"));
            assert!(!fail, "{user:?} {project:?}：{warnings:?}");
            assert_eq!(s.excluded_commands, ["low", "high"]);
            assert_eq!(s.fail_if_unavailable, on);
            // 兩層必有一層是 `false`：專案層只能收緊，不能把使用者層的 `false` 改回 `true`（SA-354）。
            assert!(!s.allow_unsandboxed_commands, "{user:?} {project:?} {on}");
            assert_eq!(s.certificate_masking.paths, [PathBuf::from("low"), PathBuf::from("high")]);
            let legacy = [user, project].iter().filter(|k| **k == SNAKE).count() * 4;
            assert_eq!(warnings.len(), legacy, "每層每鍵一次：{warnings:?}");
        }
    }
}

#[test]
fn camel_case_wins_within_one_layer() {
    let mut both = four_keys(CAMEL, true, "camel");
    both.as_object_mut().unwrap().extend(four_keys(SNAKE, false, "snake").as_object().unwrap().clone());
    let (s, fail, _) = merge(json!({}), both);
    assert!(!fail);
    assert_eq!(s.excluded_commands, ["camel"]);
    assert!(s.fail_if_unavailable && s.allow_unsandboxed_commands);
    assert_eq!(s.certificate_masking.paths, [PathBuf::from("camel")]);
}

#[test]
fn direct_deserialize_accepts_both_spellings() {
    for names in [CAMEL, SNAKE] {
        let v = json!({"sandbox": four_keys(names, true, "x")});
        let s = serde_json::from_value::<Settings>(v).unwrap().sandbox;
        assert!(s.fail_if_unavailable && s.allow_unsandboxed_commands, "{names:?}");
        assert_eq!(s.excluded_commands, ["x"]);
    }
}
