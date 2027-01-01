//! 外掛 hook 的告知（SA-348 裁決 10、11）：安裝、更新、啟用、停用、解除安裝、會話啟動與 details。
//! 不含 hook 內容以外的輸出；命令只列事件、matcher 與命令本身（details）。

use oh_my_moda_config::printable::printable;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

/// 事件名稱 → hook 數（依事件名稱排序，JSON 物件的鍵順序穩定）。
pub(crate) type Counts = BTreeMap<String, usize>;

/// 外掛目錄的 hook 數；無法載入時為空。
pub(crate) fn counts_at(path: &str) -> Counts {
    let Ok(loaded) = oh_my_moda_agent::plugin::discover_loadable(Path::new(path)) else {
        return Counts::new();
    };
    let mut out = Counts::new();
    for hook in &loaded.hooks {
        *out.entry(hook.event.clone()).or_default() += hook.group.hooks.len();
    }
    out
}

/// 事件數量的一行摘要：`PreToolUse 1、Stop 2`。
pub(crate) fn summary(counts: &Counts) -> String {
    counts.iter().map(|(event, n)| format!("{} {n}", printable(event))).collect::<Vec<_>>().join("、")
}

/// `--json` 的 `hooks` 欄位：事件 → 數量。
pub(crate) fn json_value(counts: &Counts) -> serde_json::Value {
    json!(counts)
}

/// 安裝、更新後的說明（裁決 10）：事件與數量、以使用者權限執行、進行中的會話不受影響。
pub(crate) fn announce(name: &str, counts: &Counts) {
    if counts.is_empty() {
        return;
    }
    println!("外掛 '{}' 附有 hook：{}（會以使用者權限執行）", printable(name), summary(counts));
    println!("進行中的會話不受影響；新會話生效。");
}

/// 啟用、停用、解除安裝的說明（裁決 10）：外掛含 hook 時才說明。
pub(crate) fn in_flight_note(path: Option<&str>) {
    if path.is_some_and(|p| !counts_at(p).is_empty()) {
        println!("外掛含 hook；進行中的會話不受影響，新會話生效。");
    }
}

/// details 的 hook 清單（裁決 10）：事件、matcher、命令。沒有 hook 時不印。
pub(crate) fn print_details(path: &str) {
    let Ok(loaded) = oh_my_moda_agent::plugin::discover_loadable(Path::new(path)) else {
        return;
    };
    if loaded.hooks.is_empty() {
        return;
    }
    println!("  Hooks:");
    for hook in &loaded.hooks {
        for handler in &hook.group.hooks {
            // http hook 只列網址；headers 可能含金鑰，不印。
            let what = if handler.kind == "http" {
                format!("url: {}", printable(&handler.http.url))
            } else {
                let args = match &handler.args {
                    oh_my_moda_config::settings::HookArgs::List(list) => format!("  args: {}", printable(&list.join(" "))),
                    _ => String::new(),
                };
                format!("command: {}{args}", printable(&handler.command))
            };
            println!("    - Event: {}  matcher: {}  {what}", printable(&hook.event), printable(&hook.group.matcher));
        }
    }
}

/// 會話啟動時的升級告知（裁決 11）：一行、列名稱、事件與數量，以及停用指令。
pub(crate) fn upgrade_notice(name: &str, counts: &Counts) -> String {
    format!(
        "Warning: 外掛 '{}' 附有 hook（{}），ommd 現在會以使用者權限執行它們。停用：ommd plugin disable {}",
        printable(name),
        summary(counts),
        printable(name)
    )
}

/// 把 `names` 的外掛標為 hook 升級告知：只改這些筆的 `hooks_notified`，其他欄位與筆數原樣保留（JSON 層級編輯）。
pub(crate) fn mark_notified(names: &[String]) -> anyhow::Result<()> {
    mark_field(names, "hooks_notified")
}

/// 把 `names` 的外掛標為 MCP 伺服器告知：只改這些筆的 `mcp_notified`，其他欄位與筆數原樣保留（JSON 層級編輯）。
pub(crate) fn mark_mcp_notified(names: &[String]) -> anyhow::Result<()> {
    mark_field(names, "mcp_notified")
}

fn mark_field(names: &[String], field: &str) -> anyhow::Result<()> {
    oh_my_moda_config::restricted::check_write().map_err(anyhow::Error::msg)?;
    let path = super::state::registry_path()?;
    let text = std::fs::read_to_string(&path)?;
    let mut value: serde_json::Value = serde_json::from_str(&text)?;
    if let Some(list) = value.get_mut("plugins").and_then(serde_json::Value::as_array_mut) {
        for entry in list {
            let hit = entry.get("name").and_then(serde_json::Value::as_str).is_some_and(|n| names.iter().any(|x| x == n));
            if hit {
                entry[field] = json!(true);
            }
        }
    }
    // 暫存檔每個行程不同名（同目錄），避免兩個會話同時寫入同一個暫存檔（SA-348 lead 小點）。
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(&value)?)?;
    if let Err(e) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}
