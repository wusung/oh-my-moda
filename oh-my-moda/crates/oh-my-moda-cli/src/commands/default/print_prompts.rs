//! REQ-043：`--print` 的權限提示回答者（`--permission-prompts host|none`、`--permission-prompt-tool`）。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::mcp_names::split_configured;
use oh_my_moda_config::permission_prompts::split_prompt_tool;
use oh_my_moda_config::settings::Settings;

/// 標記 `--print`（headless）並套用 `--permission-prompt-tool`。
///
/// 未帶 `--permission-prompts` 時預設 `host`（CC 預設）：沒有 prompt tool 就拒絕需要核准的呼叫。
/// prompt tool 的 server 不在 `--mcp-config` 時啟動即報錯（exit 1），不讓每次提示都失敗。
pub(super) fn apply(mut settings: Settings, prompt_tool: Option<&str>, mcp_config: &McpConfig) -> Settings {
    settings.permissions.headless = true;
    if let Some(tool) = prompt_tool {
        if split_configured(tool, mcp_config).is_none() {
            let server = split_prompt_tool(tool).map_or("", |(server, _)| server);
            eprintln!(
                "ommd: --permission-prompt-tool {tool}: MCP server '{server}' is not configured; pass --mcp-config <file> listing it"
            );
            std::process::exit(1);
        }
        settings.permissions.prompt_tool = Some(tool.to_string());
    }
    settings
}
