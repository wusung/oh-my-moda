**Task ID:** SA-393
**PR:** #1069 https://github.com/wusung/oh-my-moda/pull/1069
**分支：** SA-393-swe-20262728
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-393-swe-20262728
**Head：** 0338696cc4d1372c88c6ec6c67bf4b5c87c879ff
**標題：** 代理定義的 mcpServers：代理執行期間啟動自己的 MCP 伺服器
**開立：** task_pr.py 2026-12-31 12:11:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-393（REQ-332 FR-332-13、14、23、24）
**分支：** SA-393-swe-20262728
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-393-swe-20262728.md

## 結果

代理定義可以用 `mcpServers` 帶自己的 MCP 伺服器：代理開始時啟動，結束、失敗或被中斷時關閉。工具只給這個代理，不進主會話。

- 每次委派各啟動一份伺服器。連不上時只警告，代理照常執行。
- 工具呼叫照常需要核准。不受代理的 `tools` 限制；要排除時寫在 `disallowedTools`。
- 專案與 `--add-dir` 的代理檔，只有該資料夾本身受信任時才啟動。使用者層的代理檔與 `--agents` 不需要。
- `--strict-mcp-config` 擋下代理檔的伺服器，不影響 `--agents`；`--bare`、`deniedMcpServers`、`allowedMcpServers` 對兩者都有效。
- 與主會話的伺服器同名時，使用主會話的。

**行為變更：** `disallowedTools` 現在對子代理生效，以前會被忽略。`tools` 與 `disallowedTools` 都可以用 `mcp__<伺服器>` 代表該伺服器的全部工具。

## 不在本 PR

- 以 `--agent` 作為主會話時啟動內嵌伺服器：下一張 PR。
- 子代理再委派的代理，拿不到上一層代理的內嵌伺服器。

## 位置

- 工具清單：`oh-my-moda-agent/src/subagent/tool_filter.rs`
- 解析與會話政策：`oh-my-moda-agent/src/subagent/mcp_servers.rs`；資料夾信任：`oh-my-moda-agent/src/subagent/files/mod.rs`
- 啟動與關閉：`oh-my-moda-agent/src/subagent/mcp_run.rs`（放在堆上，避免子代理堆疊溢位）
- 使用說明：`docs/usage.md`；筆記：`docs/notes/swe/SA-393.md`

## 測試

GitHub Actions（quick-test），已併入含 D-080 的 main：

Commit `0338696cc`：

- oh-my-moda-cli `sa393_`：16 項通過（run 52898049198）
- oh-my-moda-agent `--lib`：1539 項通過（run 52898339045）
- oh-my-moda-agent `subagent`：52 項通過（run 52898630759）
- oh-my-moda-cli `d080_`：5 項通過（run 52898825625）
- oh-my-moda-cli `sa305_`：17 項通過（run 52899108658）

編譯檢查（agent、cli，含測試）與 `module_lint` 通過。全套測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1069 4a1d80315da55745e169a4d55f59191d3bcaf14f（pr_merge.py）
