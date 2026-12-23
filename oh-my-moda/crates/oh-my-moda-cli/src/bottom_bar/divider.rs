//! 上分隔線：會話名稱在右端（REQ-207 FR-207-15，D-195）。

use console::measure_text_width;
use oh_my_moda_agent::terminal_text::strip_terminal_controls;

/// 名稱以外固定佔用的欄數：前後各一個空格與最右端的 `─`。
const FRAME: usize = 3;

/// `─…─ <名稱> ─`，顯示寬度等於 `width`；沒有可顯示的名稱時整列為 `─`。
pub(super) fn top(name: Option<&str>, width: usize) -> String {
    let name = display_name(name.unwrap_or_default(), width.saturating_sub(FRAME));
    if name.is_empty() {
        return "─".repeat(width);
    }
    let fill = width.saturating_sub(measure_text_width(&name) + FRAME);
    format!("{} {name} ─", "─".repeat(fill))
}

/// 去除控制序列與換行；超過 `max` 欄時截斷並以 `…` 結尾。
fn display_name(name: &str, max: usize) -> String {
    let mut name = strip_terminal_controls(name).replace(['\n', '\t'], "");
    if name.trim().is_empty() {
        return String::new();
    }
    if measure_text_width(&name) <= max {
        return name;
    }
    // 逐字量整段：`console::truncate_str` 以單字寬度累加，遇到 emoji 變體會超出。
    while !name.is_empty() && measure_text_width(&name) + 1 > max {
        name.pop();
    }
    name + "…"
}

#[cfg(test)]
mod tests;
