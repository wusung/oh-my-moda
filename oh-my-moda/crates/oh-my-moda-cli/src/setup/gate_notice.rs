//! REQ-173 FR-173-09：CLI 旗標（`--permission-mode`、`--permission-prompts auto`）的要求被權限模式閘門
//! 擋下時的啟動警告；設定檔的要求由 config 的 `apply_gates_to_settings` 產生，兩者合計每個閘門每次啟動至多一行。

use oh_my_moda_config::permission_gate::gate_warnings;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use std::collections::BTreeSet;
use std::sync::Mutex;

/// 本行程已警告過的閘門鍵（互動模式會重複載入 settings）。
static WARNED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// 警告行所屬的閘門鍵；不是閘門警告時為 None。
fn gate_key(line: &str) -> Option<&str> {
    line.strip_prefix("warning: permission-mode-gate key=")?.split(' ').next()
}

/// 以閘門套用前的 `mode` 與 `settings.permissions.prompts` 判定，補上尚未警告過的閘門警告。
pub(crate) fn warn_overridden(settings: &Settings, mode: PermissionMode, warnings: &mut Vec<String>) {
    let mut warned = WARNED.lock().unwrap_or_else(|e| e.into_inner());
    add_once(&mut warned, settings, mode, warnings);
}

/// `warnings` 中既有的閘門警告（來自設定檔）視為已警告。
fn add_once(warned: &mut BTreeSet<String>, settings: &Settings, mode: PermissionMode, warnings: &mut Vec<String>) {
    warned.extend(warnings.iter().filter_map(|l| gate_key(l)).map(str::to_string));
    let lines = gate_warnings(
        mode,
        settings.permissions.prompts,
        &settings.disable_bypass_gate,
        &settings.disable_auto_gate,
    );
    for line in lines.into_iter().map(|w| format!("warning: {w}")) {
        if gate_key(&line).is_some_and(|k| warned.insert(k.to_string())) {
            warnings.push(line);
        }
    }
}

#[cfg(test)]
mod tests;
