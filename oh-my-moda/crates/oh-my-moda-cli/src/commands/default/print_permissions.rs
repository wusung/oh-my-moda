//! REQ-013 FR-013-05：`--print "/permissions"` 本地顯示目前的權限規則與
//! 工具允許／拒絕清單（含 `--allowed-tools`／`--disallowed-tools`），不送模型。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_config::permission_rules::render_inspection;
use oh_my_moda_config::settings::inspect_permission_rules;
use oh_my_moda_config::tool_rules::render_tool_rules;

/// prompt 去頭尾空白後為 `/permissions` 或 `/permissions list` 時印出清單並 exit 0；否則直接返回。
pub(super) fn handle(prompt: &str, agent: &Agent) {
    let mut words = prompt.split_whitespace();
    if words.next() != Some("/permissions") {
        return;
    }
    if !matches!(words.next(), None | Some("list")) {
        return;
    }
    print!("{}", render_tool_rules(&agent.settings));
    print!("{}", oh_my_moda_config::add_dir::render()); // REQ-015 FR-015-05
    print!("{}", render_inspection(&inspect_permission_rules()));
    use std::io::Write;
    let _ = std::io::stdout().flush();
    std::process::exit(0);
}
