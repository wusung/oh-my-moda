**Task ID:** SA-352
**PR:** #1247 https://github.com/wusung/oh-my-moda/pull/1247
**分支：** SA-352-swe-20263127
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-352-swe-20263127
**Head：** 309c28db4c8aa1b9bbfb7fac9146d0f04f877b19
**標題：** SA-352: MCP prompt 命令 /mcp__伺服器__名稱
**開立：** task_pr.py 2027-01-02 18:44:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-352（REQ-314 批次 2：FR-314-06～07、09～14）
**分支：** SA-352-swe-20263127
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-352-swe-20263127/oh-my-moda
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-352-swe-20263127.md

`git log --oneline main..HEAD`：
- c2b2a36247 SA-352: /mcp__伺服器__提示 整合測試與撞名擋下
- 93d963beaa SA-352: cli 與互動模式 /mcp__伺服器__提示 執行
- 3a4c002764 SA-352: mcp 協定層 prompts/list 與 prompts/get
- 309c28db4c SA-352: docs 使用說明與 SWE 筆記

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/tool/mcp/prompts/mod.rs：`prompt_command_names()` 以 `assigned()` 擋下跨伺服器同名提示（FR-314-07）。
- crates/oh-my-moda-cli/src/commands/default.rs：`-p` 以原文 `raw_prompt` 判斷並本機執行 MCP 提示（FR-314-13）；`stream-json` `system/init` `slash_commands` 列 MCP 提示。
- crates/oh-my-moda-cli/src/commands/default/print_mcp_prompt.rs：`-p` MCP 提示本機執行處理（等伺服器上限 MCP_TIMEOUT，exit 0/1）。
- crates/oh-my-moda-cli/src/interactive/mcp_prompt.rs：互動模式 MCP 提示處理（不等伺服器，未連上 `Unknown command`）。
- crates/oh-my-moda-cli/tests/it/main.rs：字母序登記 `sa352_mcp_prompts`、`sa352_support`。
- crates/oh-my-moda-cli/tests/it/sa352_mcp_prompts.rs：整合測試（AC-314-06～15 不含 08）。
- crates/oh-my-moda-cli/tests/it/sa352_support/{mod,pty}.rs：`-p` / 互動 / PTY 測試模型。
- crates/oh-my-moda-cli/tests/fixtures/sa352_mcp_server.py：stdio stub MCP 伺服器（prompts/list 分頁、prompts/get 回覆/錯誤/中斷/列表變更通知）。
- docs/usage.md：新增「MCP 提示命令：`/mcp__<伺服器>__<提示>`」一節。
- docs/notes/swe/SA-352.md：SWE 筆記。

驗收條件：AC-314-06～15（選單 AC-314-12/FR-314-08 移 SA-356）。`module_lint`、`callsite_lint`、`cargo check -p oh-my-moda-mcp -p oh-my-moda-agent -p oh-my-moda-cli --tests` 通過。`quick_test.py test oh-my-moda-cli sa352_`（項數 > 0）、`test oh-my-moda-agent --lib`、`test oh-my-moda-cli sa416_` 已觸發，待 GitHub Actions 結果。

**純文件：** 否（含原始碼與測試）
