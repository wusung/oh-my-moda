//! D-092：新會話自動載入已安裝並啟用的外掛（對齊 Claude Code：`plugin install`
//! 後新會話即可使用，不需再帶 `--plugin-dir`）。
//!
//! 規則：
//! - safe mode（REQ-051 FR-051-02）與 `--bare`（CC：略過外掛同步）不載入。
//! - registry 不存在視為空；registry 壞檔、外掛未記錄路徑、目錄不見或載入失敗，
//!   只印一行 stderr 警告並略過，不讓會話失敗（隱含載入，與 `--plugin-dir` 的 exit 1 不同）。
//! - 呼叫端在 `--plugin-dir`／`--plugin-url` 載入之後才呼叫；技能名稱與已載入者
//!   衝突時只略過該技能（[`Agent::load_plugin_from`] 內處理），其餘技能與 hook 照常載入。
//! - `OMMD_DEBUG=1` 時每個載入成功的外掛印一行 `[debug]` 至 stderr。

use crate::commands::plugin::state::{load_registry, PluginRegistry};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_config::printable::printable;

/// 會話啟動時載入 `~/.ommd/plugins/registry.json` 中已啟用的外掛。
pub(crate) fn load_installed_plugins(agent: &mut Agent, safe_mode: bool, bare: bool) {
    if safe_mode || bare {
        return;
    }
    let warnings = match load_registry() {
        Ok(reg) => load_from_registry(agent, &reg),
        Err(e) => vec![format!("略過已安裝外掛的自動載入：{e}")],
    };
    for w in warnings {
        eprintln!("Warning: {}", printable(&w));
    }
}

/// 依 registry 載入已啟用的外掛；回傳警告訊息（每個略過的外掛一則）。
pub(crate) fn load_from_registry(agent: &mut Agent, reg: &PluginRegistry) -> Vec<String> {
    let debug = oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1");
    let mut warnings = Vec::new();
    for plugin in reg.plugins.iter().filter(|p| p.enabled) {
        let Some(path) = plugin.path.as_deref() else {
            warnings.push(format!(
                "外掛 '{}' 未記錄安裝路徑，未自動載入（重新執行 `ommd plugin install` 即可記錄）",
                plugin.name
            ));
            continue;
        };
        // 技能同名只略過該技能（已載入者優先），其餘技能與 hook 照常載入（REQ-311 FR-311-03）。
        match agent.load_installed_plugin(path, &plugin.name) {
            Ok(n) if debug => {
                eprintln!("[debug] plugins: 已自動載入 '{}'（{n} 個元件，{}）", printable(&plugin.name), printable(path));
            }
            Ok(_) => {}
            Err(e) => warnings.push(format!("外掛 '{}' 自動載入失敗，已略過：{e}", plugin.name)),
        }
    }
    warnings
}

#[cfg(test)]
mod tests;
