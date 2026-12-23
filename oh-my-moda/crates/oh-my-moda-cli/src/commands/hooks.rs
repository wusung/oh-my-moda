//! `ommd hooks` — 列出可註冊的 hook 事件與說明（REQ-109 AC-109-06）。
//!
//! 僅做說明輸出；實際執行交由 `oh-my-moda-hooks` crate 依 settings 註冊的
//! 事件分派。設定範例見 `settings.json` 的 `hooks` 欄位。

use crate::*;

/// 可註冊的 hook 事件清單（與 oh-my-moda-hooks crate 對齊）。
const HOOK_EVENTS: &[(&str, &str)] = &[
    (
        "PreToolUse",
        "工具執行前觸發；matcher 可限定工具名稱（PreToolUseDecision：Allow/Deny，exit 2 或 JSON deny 會阻擋；hook 失敗預設不阻擋，設 \"onFailure\": \"block\" 時阻擋）。",
    ),
    (
        "Stop",
        "回合結束時觸發；不適用 matcher（StopDecision：Allow/Block，失敗只印警告並允許）。",
    ),
    (
        "Interrupt",
        "進行中的 turn 被中斷時觸發；payload source 為 person/session/system（僅 Allow，hook 失敗不阻斷也不恢復中斷；FR-109-07）。",
    ),
];

/// CLI entry point for `ommd hooks`：列出所有可註冊的 hook 事件。
pub(crate) fn run() {
    println!("Supported hook events (register under `hooks` in settings.json):");
    for (name, desc) in HOOK_EVENTS {
        println!("  {name:<16} {desc}");
    }
    println!();
    println!("Setting example:");
    println!("  {{\"hooks\": {{\"Interrupt\": [{{\"matcher\": \"*\", \"hooks\": [{{\"type\": \"command\", \"command\": \"...\"}}]}}]}}}}");
    println!();
    for line in HTTP_HOOKS.iter().chain(INTERRUPT_SOURCES) {
        println!("{line}");
    }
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
    "  {\"hook_event_name\":\"Interrupt\",\"session_id\":\"<id>\",\"cwd\":\"<dir>\",\"source\":{\"type\":\"person\",\"channel\":\"keyboard\"}}",
    "Interrupt sources:",
    "  person   Esc during a turn (channel \"keyboard\") or SIGINT/Ctrl+C (channel \"signal\")",
    "  session  another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or \"unknown\")",
    "  system   turn timeout via OMMD_TURN_TIMEOUT_SECS (reason \"timeout\") or SIGTERM (reason \"shutdown\")",
    "A completed turn never fires Interrupt; Stop fires only when the model ends the turn.",
];
