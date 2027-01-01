**Task ID:** D-406
**PR:** #1163 https://github.com/wusung/oh-my-moda/pull/1163
**分支：** D-406-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775
**Head：** 2ba1d60a6a5485a5d177b3c1faa9f37b28451101
**標題：** 沒有人在場時，hook 回 defer 的工具不再執行
**開立：** task_pr.py 2027-01-01 08:03:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-406
**分支:** D-406-swe-20262775

PreToolUse hook 回 `defer`（要求暫停這次工具呼叫）時，ommd 以前當成沒有決定。在 `bypassPermissions` 或有 allow 規則時，hook 要求暫停的工具會直接執行。

- `-p` 與沒有終端機的執行（管線輸入、`--bg`、遠端控制）：拒絕該工具，包含子代理與同一回合的多個呼叫。拒絕訊息固定，不含 hook 的理由與工具參數。
- 有終端機的互動模式：忽略 `defer`、顯示警告，照一般權限流程，與 Claude Code 相同。
- `-p` 同一回合有多個呼叫時，Claude Code 會忽略 `defer`；這裡先拒絕，待 SA-169 實作暫停與恢復後改回。

這是行為變更：原本會執行的工具改為拒絕。

Commit `450ceb6cb`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1725 項通過（run 53019937272）
- oh-my-moda-cli `d406_`：6 項通過（run 53020634851）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
