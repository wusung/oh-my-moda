**Task ID:** D-095
**PR:** #1183 https://github.com/wusung/oh-my-moda/pull/1183
**分支：** D-095-diag-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-095-diag-swe-20262796
**Head：** f084c7d77d865a0db0476c189c04b06a8302d39a
**標題：** l3 權限測試失敗時印出完整診斷
**開立：** task_pr.py 2027-01-01 06:02:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-095
**分支:** D-095-diag-swe-20262796

`d095_worktree_permissions::l3_actions_in_every_mode` 偶爾在 CI 失敗，原本的訊息不足以判斷原因。本 PR 只改測試：失敗時印出結束碼、stdout 尾端，以及模型替身收到與回覆的每個請求。

- 沒有改產品程式，也沒有放寬斷言；該測試另外要求結束碼為 0。
- 根因仍未確定，本 PR 不修正偶發失敗。

Commit `f084c7d77`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-cli `d095_`：16 項通過（run 53024564856）
- oh-my-moda-cli `d235_`：28 項通過（run 53027862618）
- oh-my-moda-cli `d248_`：20 項通過（run 53028431803）
- oh-my-moda-cli `d251_`：13 項通過（run 53044946840）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
