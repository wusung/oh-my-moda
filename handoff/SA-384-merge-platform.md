**Task ID:** SA-384
**PR:** #1225 https://github.com/wusung/oh-my-moda/pull/1225
**分支：** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**Head：** dd449b053894cb8909dc1612a4df1c4486faf8d0
**標題：** SA-384: 外掛 MCP 伺服器的管理、驗證與安裝時告知
**開立：** task_pr.py 2027-01-02 04:08:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384（PR-B）
**分支:** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-swe-20263024.md
**前置:** PR-A 已由 #1158 合入 main（SA-384-swe-20262788）

本次修正與原因（PR-B：mcp list/get/remove 與 /mcp、plugin validate、安裝/更新告知與 --json 欄位）：

- oh-my-moda/crates/oh-my-moda-agent/src/plugin.rs：新增 `component_counts(root)`，從 `unsupported::counts` 取得 agents/commands/mcp 等元件數量，供 `--json` 報表使用。
- oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/mcp.rs：`/mcp` 摘要新增列出會話中的外掛伺服器與外掛名稱；`McpSession` 新增 `plugin_servers()`。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/mod.rs：新增 `plugin_servers()` 過濾 `server.plugin()` 為 Some 的伺服器。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/get.rs：找不到 listing.servers 時再到 plugin_rows 尋找；列出檔案/範圍/傳輸/命令或 URL/健康狀態。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/health.rs：提取 `check_server()` 供 plugin 伺服器健檢複用。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/list.rs：健檢前呼叫 `installed()` + `notify()` 列出外掛 MCP 伺服器（範圍 plugin、來源：外掛 'name'）；Start 才健檢，否則顯示未啟動原因；兩邊都空才印「尚未配置」。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/mod.rs：`mod config` 改為 `pub(crate) mod config`，供 `plugin_mcp.rs` 匯入 `Listing`、`Scope`。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/remove.rs（新）：`plugin:` 開頭名稱回覆「由外掛 '<plugin>' 提供；請執行 ommd plugin disable <plugin> 或 ommd plugin uninstall <plugin>」，exit 1。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs：安裝完成後呼叫 `announce()` 告知 MCP 伺服器；`mcp_notified` 設 `Some(true)`；`--json` 新增 `mcpServers`、`agents`、`commands` 欄位。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/update/git.rs：update 時 `mcp_notified = Some(true)`（原為 None）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/validate.rs：`check_dir`/`check_file` 呼叫 `mcp::check_dir`/`check_file`；Found 訊息列出非零元件數量（skills + MCP server(s)）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/validate/mcp.rs（新）：複用 `oh_my_moda_agent::plugin::mcp::load` 規則；invalid item 回報錯誤（PLG_VALIDATE_MCP），unsupported (.mcpb 等) 回報警告；相對路徑 command 建議 `${CLAUDE_PLUGIN_ROOT}/...`。
- oh-my-moda/crates/oh-my-moda-cli/src/plugin_mcp.rs：新增 `installed(listing)` 從登錄檔讀取已安裝外掛並呼叫同一個 `rows()`；`notify` 設為 `pub(crate)` 供 mcp list/get 健檢前呼叫。
- oh-my-moda/crates/oh-my-moda-cli/src/plugin_mcp/notice.rs（新）：`announce(name, path)` 載入 `mcp::load(path)`，列印每個 server 的 key 與 command/url（原文，不代換）。
- docs/notes/swe/SA-384.md（外部筆記）：追加 2027-01-02 swe-20263024 與編譯修正節。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 log --oneline main..HEAD`:

dd449b0538 SA-384: 記錄 PR-B 編譯修正與教訓
37278e743c SA-384: 實作 PR-B：mcp list/get/remove 與 /mcp、plugin validate、安裝/更新告知與 --json 欄位

驗收條件（設計 §4 / REQ-333 FR-333-11/16/17，AC-333-09/12/13）：

- B1：`ommd mcp list`/`get`/`remove` 與 `/mcp` 列出已安裝外掛附的 MCP 伺服器並標示來源；`mcp remove` 對 `plugin:` 開頭名稱回覆改用 `plugin disable/uninstall`，exit 1。
- B2：`plugin validate` 複用 A1 `mcp::load` 規則檢查外掛 MCP 伺服器；`Found` 訊息列出非零元件數量；manifest 行內某個伺服器無效時整個外掛不載入。
- B3：`plugin install`/`update` 安裝完成後告知 MCP 伺服器；`mcp_notified` 安裝/更新時寫 `true`；`--json` 新增 `mcpServers`、`agents`、`commands` 三欄。
- `plugin_mcp::installed` 從登錄檔讀取已安裝外掛並呼叫同一個 `rows`；`list`/`get` 必須在健康檢查前呼叫 `notify`。
- `--json` 的 `agents`/`commands` 需透過 `component_counts` 從 `unsupported::counts` 取得。

驗證（本地 cargo check）：

- oh-my-moda-cli `cargo check`：QUICK PASS local 37278e743c
- oh-my-moda-agent `cargo check`：QUICK PASS local 37278e743c
- `module_lint.py`：MODULE-LINT OK

不合併、不移除 worktree、不直接執行 gh；推進器之後會開 review tab 審查。
