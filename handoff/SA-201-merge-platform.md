**Task ID:** SA-201
**PR:** #1115 https://github.com/wusung/oh-my-moda/pull/1115
**分支：** SA-201-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20262775
**Head：** 4d210b76b582741a1035331df37daf8d605b4405
**標題：** 貼上快取遺失時，取消通知只出現一次
**開立：** task_pr.py 2026-12-31 23:18:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支:** SA-201-swe-20262775

貼上內容的快取遺失時，`/` 與 `!` 命令不執行；修正取消通知重複的問題（REQ-201 FR-201-06）。

## 改動
- 整行輸入模式（`TERM` 未設、`dumb`）：原本會無限重複通知，現在只印一次「命令未執行」與原文，回到提示。
- 一般終端：原本按一次 Enter 會通知兩次，現在一次，原文留在輸入列。
- 兩者根因相同：放回輸入列的文字帶著結尾換行，被當成再按一次 Enter。

## 測試
Commit `4d210b76b`：

- oh-my-moda-cli `--lib`：318 項通過（run 52987533870）
- oh-my-moda-cli `sa201_`：11 項通過（run 52987818426）
- oh-my-moda-cli `d023_`：10 項通過（run 52988163196）
- oh-my-moda-cli `sa154_`：7 項通過（run 52988492029）
- oh-my-moda-cli `d198_`：26 項通過（run 52988806871）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1115 67fa5178786699e10f2be3ab71218c5f1704b7ea（pr_merge.py）
