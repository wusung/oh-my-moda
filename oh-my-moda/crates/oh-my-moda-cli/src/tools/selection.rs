//! 工具清單的啟動時決定（SA-017：REQ-016 FR-016-02、04、06；REQ-050 FR-050-02、04）。
//!
//! 所有入口（`-p`、互動、子命令）在建立 `Agent` 之前呼叫 [`apply`] 一次。之後工具只由
//! `Agent::new` 依 `settings.tools` 登記，再套用 `settings.tool_removals`；子代理複製同一份 settings，因此繼承同一份清單。

use crate::*;

/// `--restricted` 移除的內建工具（canonical 名稱）。日後新增能執行命令或程式碼的內建工具也列入（REQ-050 FR-050-02）。
const RESTRICTED_REMOVED: [&str; 2] = ["bash", "webfetch"];

/// 決定 `settings.tools` 與 `settings.tool_removals`。`--tools` 覆寫設定檔的 `tools`。
pub(crate) fn apply(settings: &mut Settings, args: &Args) {
    select(settings, &args.tools, args.restricted);
}

/// 同 [`apply`]；`tools` 是 `--tools` 的原始引數。
pub(crate) fn select(settings: &mut Settings, tools: &[String], restricted: bool) {
    let cli: Option<Vec<String>> = (!tools.is_empty()).then(|| crate::tools::tool_tokens(tools));
    if let Some(list) = &cli {
        warn_lowercase_aliases(list);
        settings.tools = Some(list.clone());
    }
    // `default` 單獨出現＝預設集合（None），與未指定相同（REQ-016 FR-016-04、AC-016-02）。
    if matches!(&settings.tools, Some(t) if t.len() == 1 && t[0].trim().eq_ignore_ascii_case("default")) {
        settings.tools = None;
    }
    settings.tool_removals = if restricted {
        RESTRICTED_REMOVED
            .into_iter()
            .filter(|name| !explicitly_named(cli.as_deref(), name))
            .map(str::to_string)
            .collect()
    } else {
        Vec::new()
    };
}

/// 小寫內部名（`bash`、`read`）保留一版作為 CC 名稱的別名，並在 stderr 印一行 deprecation（REQ-016 OQ-1，PM 2026-12-20）。
/// 不分大小寫的比對本身不變；未知名稱仍靜默忽略（OQ-2）。
fn warn_lowercase_aliases(list: &[String]) {
    let lower: Vec<&str> = list
        .iter()
        .map(String::as_str)
        .filter(|t| t.starts_with(|c: char| c.is_ascii_lowercase()) && oh_my_moda_config::tool_names::is_builtin(t))
        .collect();
    if !lower.is_empty() {
        eprintln!("--tools: 小寫工具名 {} 已棄用，請改用 Claude Code 名稱（如 Bash、Read）；下一個 minor 版本移除", lower.join(", "));
    }
}

/// `--tools` 逐一指名才恢復（REQ-050 FR-050-04）。`default`、設定檔 `tools`、allow 規則都不恢復。
fn explicitly_named(cli: Option<&[String]>, name: &str) -> bool {
    cli.is_some_and(|list| list.iter().any(|t| oh_my_moda_config::tool_names::canonical(t) == name))
}
