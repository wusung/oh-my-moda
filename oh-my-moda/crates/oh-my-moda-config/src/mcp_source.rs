//! MCP 伺服器設定的來源（REQ-396）。決定 `headersHelper` 的先決檢查
//! 與資料夾信任規則：`.mcp.json` 與 local 需確切信任，user／flag／agent 不受此限。

/// 伺服器設定的來源。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum McpSource {
    #[default]
    /// 使用者層（`~/.claude.json` 頂層 `mcpServers`、舊檔 `~/.claude/mcp.json`）。
    User,
    /// Local 層（`~/.ommd.json` 的 `projects.<cwd>.mcpServers`）。
    Local,
    /// 專案層（`cwd/.mcp.json`）。
    Project,
    /// `--mcp-config` 旗標檔。
    Flag,
    /// 代理定義內嵌的伺服器（REQ-332）。
    Agent,
    /// 外掛提供的伺服器（REQ-333）。
    Plugin,
}
