**Task ID:** D-080
**PR:** #1065 https://github.com/wusung/oh-my-moda/pull/1065
**分支：** D-080-swe-20262732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-20262732
**Head：** 972658c911038be8a8de6c4069a10ba50177f008
**標題：** D-080: 依拒絕原因區分 MCP server tool_result 訊息（未核准／被停用／被政策拒絕／未設定）
**開立：** task_pr.py 2026-12-31 10:54:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-080：未核准／被停用／被政策拒絕的專案 MCP server，模型呼叫時 tool_result 一律回「MCP server '<name>' is not configured; pass --mcp-config <file> listing it to enable it」，引導錯誤。

修法（commit 972658c91，針對 lead 審查 PR #1065 的 6 項必改）：
1. session_load.rs load_scoped：被 deniedMcpServers 擋下時恢復 `servers.remove(&name)`，並保留記錄 Denied（避免較低層同名伺服器誤載入）。
2. setup.rs：先 `let mut refusals = McpRefusals::new();`，match 只回傳 flag，最後 `refusals.extend(scoped_refusals)`（修正 CLI 編譯不過）。
3. mod.rs：strict 訊息恢復行尾單一 `\` 續行（移除誤寫的 `\\n`）。
4. resolve_mcp_config 回傳前執行 `refusals.retain(|name, _| merged.get(name).is_none())`（已載入的伺服器不留在 refusals）。
5. Disabled 訊息刪除「or approve it in interactive mode」。
6. mcp_session_test.rs 新增段落改回正常縮排。

`McpSession::check_server` 依 `refusals` 給出四種不同訊息：
- 被 `deniedMcpServers` 政策拒絕 → blocked by policy (deniedMcpServers)
- 被 `disabledMcpjsonServers` 停用 → disabled (disabledMcpjsonServers)
- 未核准 → not approved，請互動 `/mcp` 核准，或列入 enabledMcpjsonServers / enableAllProjectMcpServers
- 真的未設定 → 保留既有 pass --mcp-config 提示

新增測試：
- `crates/oh-my-moda-agent/tests/it/mcp_session_test.rs::check_server_distinguishes_refusal_reasons`
- `crates/oh-my-moda-cli/tests/it/d080_mcp_refusals.rs`（已登記 tests/it/main.rs）：`ommd -p`、假模型、隔離 HOME，呼叫 ReadMcpResourceTool，驗證四種訊息＋serverCommand 僅擋命令相符的 local 伺服器。

測試結果：在 GitHub 以 `quick_test.py test` 跑 `oh-my-moda-agent mcp_session`、`oh-my-moda-agent d292_`、`oh-my-moda-cli d080_`、`oh-my-moda-cli mcp`，請於合併後貼回 run 編號與實際輸出。
註：`oh-my-moda-agent` lib 測試編譯有既成錯誤（`cli_session_store::SessionRecord` 缺欄位 `agent_provider`，與本改動無關，PR #1063 修正），故 `quick_test.py check --lib` 本機無法通過；整合測試二進位檔可編譯。

commit: 972658c91

TASKPR OPEN

**暫緩合併：** lead 審查退回（政策擋下的同名伺服器會改載入較低層的版本、CLI 編譯不過）；修正並經 lead 審查後由 lead 刪除本行。
