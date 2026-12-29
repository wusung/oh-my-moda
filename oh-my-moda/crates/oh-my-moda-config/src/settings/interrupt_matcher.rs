//! `Interrupt` hook 的 `matcher`：名稱清單的解析與載入警告（D-188；REQ-109 FR-109-09、FR-109-14）。
//!
//! 比對與警告共用 [`names`]，兩邊對「什麼是清單」的判斷才會一致。
use super::{HooksSettings, hook_events};
use std::collections::BTreeSet;
use std::path::Path;

const EVENT: &str = "Interrupt";
/// payload 的 `source` 可能的值。
const SOURCES: &[&str] = &["user", "session", "system"];

/// `matcher` 是名稱清單時回傳其中的名稱（以 `,`、`|` 分開，略過空的項目）；其他寫法是正規表示式，回傳 `None`。
/// 空字串與 `*` 代表全部符合，由呼叫端先處理。
pub fn names(matcher: &str) -> Option<Vec<&str>> {
    let listed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ' ' | ',' | '|');
    matcher
        .chars()
        .all(listed)
        .then(|| matcher.split([',', '|']).map(str::trim).filter(|name| !name.is_empty()).collect())
}

/// 單一設定檔中不是中斷來源的名稱，每個名稱一行，依名稱排序。沒有 hook 的組不警告。
pub(super) fn unknown_source_warnings(path: &Path, hooks: &HooksSettings) -> Vec<String> {
    let groups = hooks.hooks.get(EVENT).into_iter().flatten().filter(|g| !g.hooks.is_empty());
    let unknown: BTreeSet<&str> =
        groups.filter_map(|g| names(&g.matcher)).flatten().filter(|name| !SOURCES.contains(name)).collect();
    // 專案層的候選路徑是相對路徑；訊息要顯示完整路徑。
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let line = |name: &str| {
        let hint = if name == "person" { " Use \"user\" instead." } else { "" };
        format!(
            "{}: hooks.{EVENT}: matcher \"{}\" is not an interrupt source and never matches; use {}.{hint}",
            path.display(),
            hook_events::display_name(name),
            SOURCES.join(", ")
        )
    };
    unknown.into_iter().map(line).collect()
}

#[cfg(test)]
mod tests;
