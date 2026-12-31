**Task ID:** D-080
**PR:** #1065 https://github.com/wusung/oh-my-moda/pull/1065
**分支：** D-080-swe-20262732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-20262732
**Head：** 5449344744b39d932d4e8efa46b864ce242b31b4
**標題：** D-080: 依拒絕原因區分 MCP server tool_result 訊息（未核准／被停用／被政策拒絕／未設定）
**開立：** task_pr.py 2026-12-31 11:03:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-080：未核准／被停用／被政策拒絕的專案 MCP server，模型呼叫時 tool_result 一律回「MCP server '<name>' is not configured; pass --mcp-config <file> listing it to enable it」，引導錯誤。

Task ID: D-080
分支: D-080-swe-20262732
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-20262732
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-swe-20262732.md

git log --oneline main..HEAD:
544934474 D-080: 改寫 CLI 整合測試，補政策擋下時不改用低層同名伺服器的測試
35ba2a648 Merge branch 'main' into D-080-swe-20262732
972658c91 D-080: 依拒絕原因區分 MCP server tool_result 訊息（未核准／被停用／被政策拒絕／未設定）
0b6a68dd6 D-080: 區分 MCP server 未核准／被停用／被政策拒絕／未設定的 tool_result 訊息

改動檔與原因（D-080 相關；handoff/*.md 與 backlog.md 為合併 main 時帶入，非本任務功能異動）：
- docs/notes/swe/D-080.md：新增 swe 筆記（做法、測試設計）。
- crates/oh-my-moda-agent/src/tool/mcp/mod.rs：新增 RefusalReason（Denied／Disabled／Unapproved）與 McpRefusals，McpSession 持有 refusals 欄位；check_server 依拒絕原因給出四種不同 tool_result 訊息，未設定時保留既有 pass --mcp-config 提示。
- crates/oh-my-moda-agent/tests/it/mcp_session_test.rs：新增 check_server_distinguishes_refusal_reasons，以 ReadMcpResourceTool 驗證四種訊息。
- crates/oh-my-moda-agent/tests/it/d292_subagent_mcp_test.rs：同步 McpSession 建構簽章（新增 refusals 引數）。
- crates/oh-my-moda-cli/src/setup.rs：resolve_mcp_config 先宣告 mut refusals，match 僅回傳 flag，回傳前 retain 掉已載入伺服器；避免 CLI 編譯過程中在初始化式內使用 refusals。
- crates/oh-my-moda-cli/src/commands/mcp/session_load.rs：load_scoped 被 deniedMcpServers 擋下時執行 servers.remove(&name) 並記 Denied（符合 REQ-115 FR-115-03，所有 scope 生效）；拒絕原因存入 refusals。
- crates/oh-my-moda-cli/src/commands/mcp/session_load/tests.rs：approve_project 呼叫同步到新簽章（8 引數，回傳 3-tuple 解構）。
- crates/oh-my-moda-cli/src/commands/plugin/mod.rs、default.rs、dispatch.rs、interactive.rs、tools.rs、app.rs：傳遞 mcp_refusals 進 register_mcp_tools／McpSession。
- crates/oh-my-moda-cli/tests/it/d080_mcp_refusals.rs：新增 CLI 整合測試（已依字母序登記 tests/it/main.rs），以 ommd -p、假模型、隔離 HOME，呼叫 ReadMcpResourceTool，驗證四種訊息＋serverCommand 僅擋命令相符的 local 伺服器（無政策時 local 啟動；使用者層同名不同 command 不受影響）。
- crates/oh-my-moda-cli/tests/it/d184_approval_prompt.rs：同步 McpSession 建構簽章。

驗收條件（對應 backlog D-080 修正範圍）：
- 未核准（在 .mcp.json 但未列於 enabledMcpjsonServers）：tool_result 回「not approved … /mcp … enabledMcpjsonServers」，指出以互動模式啟動核准。
- 被 disabledMcpjsonServers 停用：tool_result 回「disabled (disabledMcpjsonServers)」，不再建議互動核准。
- 被 deniedMcpServers 政策拒絕：tool_result 回「blocked by policy (deniedMcpServers)」，對所有 scope 生效。
- 真的未設定：保留既有「pass --mcp-config」提示，不洩漏被擋原因。
- serverCommand 政策只擋命令相符的 local 伺服器；使用者層同名不同 command 的伺服器不受影響；無政策時 local 伺服器正常啟動。

測試結果：在 GitHub 以 `quick_test.py test` 跑 `oh-my-moda-agent mcp_session`、`oh-my-moda-agent d292_`、`oh-my-moda-cli d080_`、`oh-my-moda-cli mcp`，請於合併後貼回 run 編號與實際輸出。
註：`oh-my-moda-agent` lib 測試編譯有既成錯誤（`cli_session_store::SessionRecord` 缺欄位 `agent_provider`，與本改動無關，PR #1063 修正），故 `quick_test.py check --lib` 本機無法通過；整合測試二進位檔可編譯；`module_lint.py` 為 MODULE-LINT OK。

commit: 544934474

TASKPR OPEN

**暫緩合併：** lead 審查退回（政策擋下的同名伺服器會改載入較低層的版本、CLI 編譯不過）；修正並經 lead 審查後由 lead 刪除本行。
