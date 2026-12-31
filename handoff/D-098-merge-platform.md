**Task ID:** D-098
**PR:** #1083 https://github.com/wusung/oh-my-moda/pull/1083
**分支：** D-098-swe-20262756
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-098-swe-20262756
**Head：** 120c05486916b5d4880e7caf00cce3966298b97a
**標題：** 可停止 MCP 事件訂閱
**開立：** task_pr.py 2026-12-31 15:51:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-098
**分支:** D-098-swe-20262756

## 改動

MCP 事件訂閱（REQ-261）的第 4 張：讓使用者停止訂閱。

- 互動模式的 `/tasks` 列出仍有效的事件訂閱；按 `x` 並確認後停止。
- 使用者停止後不會觸發新的請求，停止原因附在下一則訊息的請求。停止前已收到的事件仍會送出。
- 會話切到 `bypassPermissions` 時停止全部訂閱，並在同一次請求告訴模型原因。
- 沒有訂閱時，`/tasks` 的畫面不變。

## 沒有做的部分

「拒絕規則改變」與「伺服器被停用」兩種停止條件目前不會在會話中發生：`/permissions add` 下次啟動才生效，也沒有停用伺服器的功能。使用說明已註明。

## 測試

Commit `120c05486`：

- oh-my-moda-cli `d098_`：16 項通過（run 52925203300）
- oh-my-moda-cli `sa191_`：11 項通過（run 52925465663）
- oh-my-moda-cli `d337_`：8 項通過（run 52925703277）
- oh-my-moda-agent `--lib`：1640 項通過（run 52925963608）
- oh-my-moda-agent `sa191_`：25 項通過（run 52926250518）

端到端測試涵蓋停止、取消、切到 bypass，以及只差選項的對照（切到 manual 時訂閱保留）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1083 d096c272bf60274b9a85174a3bc8033b0a8d31b3（pr_merge.py）
