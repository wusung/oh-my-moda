**Task ID:** D-292
**PR:** #852 https://github.com/wusung/oh-my-moda/pull/852
**分支：** D-292-swe-20262474
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-292-swe-20262474
**Head：** 029df54f36f4bc289501ee000b20c6d20ef53618
**標題：** D-292: 子代理載入父代理的 MCP 工具
**開立：** task_pr.py 2026-12-26 16:17:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

子代理（`Agent` 工具）現在沿用父代理的 MCP 工具（REQ-307 AC-307-14 #14b；缺陷來源 D-184 triage 缺陷 A）。

- `tool/agent.rs`：`AgentTool` 保存父代理的 `McpSession`（`set_parent_mcp`）；`invoke()` 在 `tool_filter::apply` 前呼叫 `offer_in(&mut exec_agent.tools)`，因此子代理的 MCP 工具仍受類型 `tools` 白名單限制（D-084 不變）。
- `tool/skill/binding.rs`：`tools_for_run` 每次執行前同步父代理的 MCP session。
- **刻意不設定 `exec_agent.mcp`**（交接單寫的是 `exec_agent.mcp = …`，此處偏離）：loop 的 `mcp_refresh` 會把全部 MCP 工具重新加回，繞過白名單。
- 不改 D-293 深度計數、不改子代理白名單、不改 #10a／#10b。

已知未涵蓋：子代理仍無 `mcp` 欄位，因此 `--permission-prompt-tool` 在子代理內不可用（與修正前相同）；MCP 說明（instructions）不注入子代理（測試斷言維持此行為）。

## 測試斷言改寫（依 lead 裁決：只改這兩處，其餘斷言未動）

| 測試 | 原斷言（編碼缺陷） | 新斷言 |
|---|---|---|
| `d184_approval_prompt::ac14_subagent_shows_every_parameter` | 子代理工具清單**不得**含 `mcp__srv__send` | 子代理工具清單**應**含 `mcp__srv__send`；webfetch 參數顯示檢查不變 |
| `sa351_mcp_instructions::subagents_get_neither_mcp_tools_nor_instructions`（改名為 `subagents_get_mcp_tools_but_no_instructions`） | 子代理工具**不得**含 `mcp__a__` | 子代理工具**應**含 `mcp__a__`；`system` 不含 MCP 說明的斷言不變 |

## 新增測試

`crates/oh-my-moda-agent/tests/d292_subagent_mcp_test.rs`（2 項）：
- `subagent_offers_parent_mcp_tools`：修正前失敗（實跑輸出：`子代理工具清單缺少父代理的 MCP 工具：["Agent", "EnterPlanMode", … "write"]`），修正後通過。
- `subagent_type_whitelist_still_blocks_mcp_tools`：類型 `tools: ["read"]` 時子代理不得有 `mcp__*`（負向，通過）。

## 測試結果（本機）

- `cargo check --workspace --tests`：`CHECK_EXIT=0`
- `cargo test --workspace --no-fail-fast`：`TEST_EXIT=0`（輸出 359 行 `test result: ok`，無 FAILED）
- 已知 `d114_git_matrix`（D-286）本次未失敗。

## 既有 flake：`sa355_approval_menu`（基準對照，依裁決規則 (b)）

同一 binary 在修正後與 main 基準各連跑 6 次（基準為 detached worktree，跑完已移除）：

| 版本 | 結果 | 失敗的測試（次數） |
|---|---|---|
| 修正後（本 PR） | 3/6 失敗 | `no_and_escape_interrupt_the_turn`（2）、`file_changes_name_the_file`（1）、`keys_that_approve`（1） |
| main 基準 | 2/6 失敗 | `menu_replaces_the_progress_row_and_leaves_no_residue`（2） |

判定：兩邊都會偶發失敗，失敗項目不一致，失敗時耗時約 30 秒（對照通過約 4–7 秒），疑似 step timeout；屬既有 flake，非本變更造成。**CI 為最終判定。**

## 測試檔外的檢查

- 本 PR 未改 backlog、REQ、`docs/acceptance/`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #852 a3e947849600a50e1197649c579497a19a5a4624（pr_merge.py）
