//! `ommd hooks` — 列出可註冊的 hook 事件與說明（REQ-109 AC-109-06）。
//!
//! 僅做說明輸出；實際執行交由 `oh-my-moda-hooks` crate 依 settings 註冊的
//! 事件分派。設定範例見 `settings.json` 的 `hooks` 欄位。

use crate::*;
use oh_my_moda_config::printable::printable;

/// CLI entry point for `ommd hooks`：列出所有可註冊的 hook 事件。
pub(crate) fn run() {
    println!("Supported hook events (register under `hooks` in settings.json):");
    for (name, desc) in oh_my_moda_config::settings::hook_events::SUPPORTED {
        println!("  {name:<16} {desc}");
    }
    println!();
    println!("Setting example:");
    println!("  {{\"hooks\": {{\"Interrupt\": [{{\"matcher\": \"*\", \"hooks\": [{{\"type\": \"command\", \"command\": \"...\"}}]}}]}}}}");
    println!();
    for line in HTTP_HOOKS.iter().chain(INTERRUPT_SOURCES) {
        println!("{line}");
    }
    let plugin_lines = plugin_hook_lines();
    if !plugin_lines.is_empty() {
        println!();
        println!("Plugin hooks (enabled plugins; they run only when hooks are enabled):");
        for line in plugin_lines {
            println!("{line}");
        }
    }
}

/// 已啟用外掛的 hook（SA-348 裁決 9）：外掛名稱、事件、matcher、來源檔。沒有時回傳空清單。
fn plugin_hook_lines() -> Vec<String> {
    let Ok(reg) = crate::commands::plugin::state::load_registry() else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for plugin in reg.plugins.iter().filter(|p| p.enabled) {
        let Some(path) = plugin.path.as_deref() else {
            continue;
        };
        let Ok(loaded) = oh_my_moda_agent::plugin::discover_loadable(std::path::Path::new(path)) else {
            continue;
        };
        for hook in &loaded.hooks {
            let commands = hook.group.hooks.len();
            lines.push(format!(
                "  {:<16} {:<16} matcher={} hooks={commands} source={}",
                printable(&plugin.name),
                hook.event,
                printable(&hook.group.matcher),
                printable(&hook.source)
            ));
        }
    }
    lines
}

/// `type: "http"` 的範例與失敗行為（REQ-305 FR-305-14）。
const HTTP_HOOKS: &[&str] = &[
    "HTTP hooks (POST the same JSON to a URL):",
    "  {\"type\": \"http\", \"url\": \"https://hooks.example.com/check\", \"headers\": {\"Authorization\": \"Bearer $HOOK_TOKEN\"}, \"allowedEnvVars\": [\"HOOK_TOKEN\"], \"onFailure\": \"block\"}",
    "  A failed request (connection error, timeout, non-2xx, invalid JSON) does not block by default;",
    "  set \"onFailure\": \"block\" on PreToolUse hooks that must not be skipped.",
    "  Restrict them with \"allowedHttpHookUrls\" and \"httpHookAllowedEnvVars\". Credentials such as OMMD_AUTH_TOKEN are never sent.",
    "",
];

/// `Interrupt` payload 範例與各來源的觸發方式（AC-109-06；SA-118 接上中斷路徑）。
const INTERRUPT_SOURCES: &[&str] = &[
    "Interrupt payload (stdin JSON):",
    "  {\"hook_event_name\":\"Interrupt\",\"session_id\":\"<id>\",\"cwd\":\"<dir>\",\"source\":\"user\",\"reason\":\"stop\",\"via\":\"terminal\"}",
    "Interrupt sources:",
    "  user     Esc or Ctrl+C during a turn (via \"terminal\"), or `ommd stop <session-id>` without OMMD_SESSION_ID",
    "           (reason \"permission_denied\" when a permission prompt was open)",
    "  session  another session runs `ommd stop <session-id>` (ommd_source_session = its OMMD_SESSION_ID)",
    "  system   turn timeout via OMMD_TURN_TIMEOUT_SECS (reason \"other\", ommd_reason \"timeout\")",
    "Not run while ommd is exiting (SIGTERM, SIGHUP, Ctrl+C with -p) or when a background job is stopped.",
    "The matcher is compared with the source, for example \"user\" or \"user|session\".",
    "A completed turn never fires Interrupt; Stop fires only when the model ends the turn.",
];
