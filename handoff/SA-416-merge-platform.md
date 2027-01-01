**Task ID:** SA-416
**PR:** #1209 https://github.com/wusung/oh-my-moda/pull/1209
**分支：** SA-416-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775
**Head：** 01c8ca811c79e861a3512a87fa62872183dbbd5c
**標題：** 標記為需要使用者互動的 MCP 工具必須由本人核准（REQ-402）
**開立：** task_pr.py 2027-01-01 18:09:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-416
**分支:** SA-416-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775/handoff/SA-416-swe-20262775.md

## 目的（REQ-402）
MCP 工具定義的 `_meta["anthropic/requiresUserInteraction"]` 為 true 時，每次呼叫都要由人核准；沒有人可以回答時拒絕。既有 ommd 會照一般規則自動放行，屬部署版現行漏洞。

## 主要改動與原因（SA-416 與缺陷 D-440）

SA-416 Commit 1（判定與詢問）：
- `crates/oh-my-moda-agent/src/tool/mcp/interaction.rs`（新）：`McpServerTool` 實作 `loss()`（`always_ask: true`）與 `auto_ask()`，讀即時工具清單。
- `crates/oh-my-moda-agent/src/loop_/prompt_answer.rs`：帶標記的工具，prompt tool 回 `allow` 時轉為拒絕。
- `crates/oh-my-moda-config/src/permission.rs`：`dontAsk` 搭配 PreToolUse `ask` 時，這類工具仍拒絕。

SA-416 Commit 2（標記在執行期間改變，O2）：
- `crates/oh-my-moda-mcp/src/client.rs`：HTTP 重送與 session 重連先檢查標記，不自行重送 `tools/call`；session 換新後先重新列出工具並檢查，再重送一次。
- `crates/oh-my-moda-mcp/src/http.rs`、`http/reconnect.rs`、`transport.rs`、`lib.rs`、`server_error.rs`：`SessionRenewed` 錯誤與重送機制。
- `crates/oh-my-moda-agent/src/tool/mcp/mod.rs`、`catalog.rs`、`server_tool.rs`：重新整理加鎖（`relisting` 鎖），重列失敗保留舊清單；標記需本人核准。
- `crates/oh-my-moda-mcp/tests/it/d333_http_era.rs`：Lead 要求，更新重建連線後的請求順序（先 `tools/list` 再重送）。
- `docs/usage.md`：說明；`docs/notes/swe/SA-416.md`（新）：開發筆記。

D-440（缺陷；子代理 `--permission-prompt-tool` 呼叫被錯誤拒絕）：
- `crates/oh-my-moda-agent/src/tool/mcp/approver.rs`（新）：父代理 MCP 會話以弱參照掛在 `SessionRules` 上借給子代理，只有 `ask_prompt_tool` 使用；不設定 `exec_agent.mcp`。
- `crates/oh-my-moda-agent/src/session_rules.rs`、`agent.rs`、`tool/agent/parent_model.rs`、`tool/agent/depth.rs`：子代理建立路徑借用參照並移除核准工具。
- `crates/oh-my-moda-agent/src/tool/mcp/server_tool.rs`：`McpSession::tools()` 排除核准工具（主對話與子代理一致）。

## 測試（皆附未標記對照）
- `crates/oh-my-moda-cli/tests/it/sa416_mcp_user_interaction.rs`（新）：子代理＋prompt tool、prompt tool 本身帶標記、同批中途加標記、session 換新；stub 加 `STUB_MARK_AFTER`。
- `crates/oh-my-moda-cli/tests/it/d440_subagent_prompt_tool.rs`（新）：allow/deny、帶標記、deny 規則、清單不含核准工具、巢狀一層。
- `crates/oh-my-moda-cli/tests/it/sa314_support/mod.rs`：加 `print_by_conversation`，讓主對話與子代理拿不同腳本。
- `crates/oh-my-moda-cli/tests/it/main.rs`：依字母序註冊上述測試。
- `crates/oh-my-moda-cli/tests/fixtures/perm_mcp_server.py`、`sa305_mcp_server.py`：stub 行為（`PERM_BEHAVIOR=exit` 等）。

## 驗收條件
- `cargo-limit.sh check -p oh-my-moda-mcp -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests`：check exit=0
- `module_lint.py`：MODULE-LINT OK 1668
- `quick_test.py test oh-my-moda-cli sa416_`：13 項通過（run 53096825359）
- `quick_test.py test oh-my-moda-cli d440_`：6 項通過（run 53097111617）
- oh-my-moda-mcp 全部 198 項通過（run 53096018253）
- oh-my-moda-config --lib 1344 項通過（run 53096305809）
- oh-my-moda-agent --lib 1743 項通過（run 53096598652）
- 每一條「拒絕」都核對 stub 伺服器沒有收到 `tools/call`；每一項都有只差「沒有標記」的對照。
- deny 規則、hook deny、plan 模式的拒絕優先維持，不因詢問而變寬。

## git log --oneline main..HEAD
```
1c8991123f SA-416: 回報放行完成，PR #1209 已開，等待審查與 CI
91a636b3fb Merge branch 'TESTLIST-anchors' into SA-416-swe-20262775
d29c4990f5 Merge branch 'main' into SA-416-swe-20262775
94a8281345 Merge branch 'main' into SA-416-swe-20262775
f58f992f9d D-440: 主對話也不提供核准工具
662870fe9e D-440: 補核准工具中途結束的測試
91b5271f84 D-440: 子代理使用核准工具（--permission-prompt-tool）
fdca9998fa SA-416: 失敗紀錄加上子代理收到的工具結果
46d0a8e78a Merge branch 'main' into SA-416-swe-20262775
cc6e12d0f8 SA-416: 子代理測試的假模型讓主對話與子代理走不同腳本
ca1049e55f Merge branch 'main' into SA-416-swe-20262775
031507afbb SA-416: 子代理測試失敗時印出伺服器與模型請求紀錄
086e030dc3 Merge branch 'main' into SA-416-swe-20262775
c9c39c0b49 SA-416: 更新重建連線後的請求順序
326d4dda96 Merge branch 'main' into SA-416-swe-20262775
f57d88988d SA-416: 執行期間加上的標記也擋下未核准的呼叫
c12a237197 SA-416: MCP 工具標明須人核准時一律詢問（判定與詢問）
```
