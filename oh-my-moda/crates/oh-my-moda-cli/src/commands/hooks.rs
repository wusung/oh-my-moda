//! `ommd hooks` — 列出可註冊的 hook 事件與說明（REQ-109 AC-109-06）。
//!
//! 僅做說明輸出；實際執行交由 `oh-my-moda-hooks` crate 依 settings 註冊的
//! 事件分派。設定範例見 `settings.json` 的 `hooks` 欄位。

use crate::*;

/// 可註冊的 hook 事件清單（與 oh-my-moda-hooks crate 對齊）。
const HOOK_EVENTS: &[(&str, &str)] = &[
    (
        "PreToolUse",
        "工具執行前觸發；matcher 可限定工具名稱（PreToolUseDecision：Allow/Deny，失敗採 fail-closed 拒絕）。",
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
}
