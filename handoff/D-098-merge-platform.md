**暫緩合併：** 第 2 張 PR（訂閱的傳輸層）第 3 個 commit 尚未完成，lead 正在做修正檔；審查通過後由 lead 刪除本行。
**Task ID:** D-098
**PR:** #1051 https://github.com/wusung/oh-my-moda/pull/1051
**分支：** D-098-swe-20262712
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-098-swe-20262712
**Head：** b0976829ac591a06ce564a13d9850396a8bc96b1
**標題：** McpEvents 工具：列出 MCP 伺服器提供的事件
**開立：** task_pr.py 2026-12-31 01:45:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-098 第 1 張 PR：互動會話新增 `McpEvents` 工具，列出 MCP 伺服器提供的事件（REQ-261）。

- 條件：`CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`、互動會話、至少一台伺服器以 MCP 2026-07-28 連線並宣告 `io.modelcontextprotocol/events`。條件不符時不出現工具，也不送 `events/*` 請求；`-p` 與外掛命令不提供。
- 只有 webhook 交付的事件不列出。單一伺服器失敗時仍列出其他伺服器，失敗的放在 `unavailable`。
- 列出時不詢問；`permissions.deny: ["McpEvents"]` 可移除工具。
- 不在本 PR：訂閱、核准、事件通知與停止（第 2、3 張 PR）。帶 `event` 參數會回錯誤。

測試（GitHub Actions，commit `80feb857c`）：
- oh-my-moda-cli `d098_` 5 項通過（run 52799521282）。前一次在 `fef26d9f0` 5 項失敗 4 項（run 52797539019），是產品缺陷，已在 `80feb857c` 修正。
- oh-my-moda-mcp `d098_` 4 項通過（run 52802056504）
- oh-my-moda-config `--lib` 1251 項通過（run 52802472002）
- oh-my-moda-agent `--lib` 1432 項通過（run 52803745130）
- oh-my-moda-cli `d097_` 5 項（run 52804136502）、`sa305_` 17 項（run 52804426662）、`sa017_` 24 項（run 52804724505）通過

`docs/usage.md` 已更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1051 514731f67302ffcd52ddbf7c2772b1e8540f4a73（pr_merge.py）
