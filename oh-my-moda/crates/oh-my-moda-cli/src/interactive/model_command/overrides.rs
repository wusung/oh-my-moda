//! `/model` 如何顯示 `modelOverrides` 的對應（REQ-177 FR-177-05）。

use oh_my_moda_agent::terminal_text::{for_stderr, for_stdout};
use oh_my_moda_config::settings::Settings;

/// 顯示用名稱：有對應時為 `<名稱>  (→ <ID>)`。
pub(super) fn label(settings: &Settings, name: &str) -> String {
    let wire = settings.wire_model(name);
    let name_shown = for_stdout(name);
    if wire == name { name_shown.to_string() } else { format!("{name_shown}  (→ {})", for_stdout(wire)) }
}

/// 可以選用的對應名稱；`models` 是 moda 端點的清單。
/// ID 不在清單中的只在 stderr 說明；清單本來就有的名稱與模型政策不允許的不列出。
pub(super) fn selectable(settings: &Settings, models: &[String]) -> Vec<String> {
    let mut names = Vec::new();
    for (name, wire) in &settings.model_overrides {
        if !settings.model_allowed(name) {
            continue;
        }
        if !models.contains(wire) {
            eprintln!("ommd: modelOverrides: '{}' → '{}' is not available at this endpoint", for_stderr(name), for_stderr(wire));
        } else if !models.contains(name) {
            names.push(name.clone());
        }
    }
    names
}

/// 端點清單中，本身有對應但實際 ID 不可用的名稱不能選。
pub(super) fn usable(settings: &Settings, models: &[String], name: &str) -> bool {
    models.iter().any(|m| m == settings.wire_model(name))
}
