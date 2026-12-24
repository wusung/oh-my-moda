//! 工具清單的啟動時決定（SA-017：REQ-016 FR-016-02、04、06；REQ-050 FR-050-02、04）。
//!
//! 所有入口（`-p`、互動、子命令）在建立 `Agent` 之前呼叫 [`apply`] 一次。之後工具只由
//! `Agent::new` 依 `settings.tools` 登記，再套用 `settings.tool_removals`；子代理複製同一份 settings，因此繼承同一份清單。

use crate::*;

/// `--restricted` 移除的內建工具（canonical 名稱）。日後新增能執行命令或程式碼的內建工具也列入（REQ-050 FR-050-02）。
const RESTRICTED_REMOVED: [&str; 2] = ["bash", "webfetch"];

/// 決定 `settings.tools` 與 `settings.tool_removals`。`--tools` 覆寫設定檔的 `tools`。
pub(crate) fn apply(settings: &mut Settings, args: &Args) {
    let cli: Option<Vec<String>> = (!args.tools.is_empty()).then(|| crate::tools::tool_tokens(&args.tools));
    if let Some(list) = &cli {
        settings.tools = Some(list.clone());
    }
    // `default` 單獨出現＝預設集合（None），與未指定相同（REQ-016 FR-016-04、AC-016-02）。
    if matches!(&settings.tools, Some(t) if t.len() == 1 && t[0].trim().eq_ignore_ascii_case("default")) {
        settings.tools = None;
    }
    settings.tool_removals = if args.restricted {
        RESTRICTED_REMOVED
            .into_iter()
            .filter(|name| !explicitly_named(cli.as_deref(), name))
            .map(str::to_string)
            .collect()
    } else {
        Vec::new()
    };
}

/// `--tools` 逐一指名才恢復（REQ-050 FR-050-04）。`default`、設定檔 `tools`、allow 規則都不恢復。
fn explicitly_named(cli: Option<&[String]>, name: &str) -> bool {
    cli.is_some_and(|list| list.iter().any(|t| oh_my_moda_config::tool_names::canonical(t) == name))
}
