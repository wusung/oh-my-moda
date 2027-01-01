**Task ID:** SA-416
**PR:** #1209 https://github.com/wusung/oh-my-moda/pull/1209
**分支：** SA-416-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775
**Head：** 91a636b3fb794f5aa7405b9ad058495197504b24
**標題：** 標記為需要使用者互動的 MCP 工具必須由本人核准
**開立：** task_pr.py 2027-01-01 13:56:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-416
**分支:** SA-416-swe-20262775

MCP 工具在 `_meta` 標記 `anthropic/requiresUserInteraction` 時，每次呼叫都必須由使用者本人核准（REQ-402）。

- 允許規則、權限模式與 `--permission-prompt-tool` 都不能代替使用者核准；沒有人可以核准時拒絕呼叫。
- 送出 `tools/call` 前重新整理工具清單，執行期間才加上的標記也有效。
- HTTP session 換新後，先重新列出工具並檢查，再重送一次。
- `--permission-prompt-tool` 指定的工具本身帶標記時，不呼叫它。
- 沒有標記的工具，核准行為不變。

同時修正 D-440：`-p` 搭配 `--permission-prompt-tool` 時，子代理需要核准的工具呼叫一律被拒絕。

- 子代理（含背景與巢狀）的呼叫現在交給同一個核准工具裁決；核准工具失敗時仍拒絕。
- 核准工具不再出現在子代理的工具清單。

## 測試

Commit `91a636b3f`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-mcp `全部`：198 項通過（run 53096018253）
- oh-my-moda-config `--lib`：1344 項通過（run 53096305809）
- oh-my-moda-agent `--lib`：1743 項通過（run 53096598652）
- oh-my-moda-cli `sa416_`：13 項通過（run 53096825359）
- oh-my-moda-cli `d440_`：6 項通過（run 53097111617）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
