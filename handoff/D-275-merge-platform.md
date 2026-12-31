**Task ID:** D-275
**PR:** #1116 https://github.com/wusung/oh-my-moda/pull/1116
**分支：** D-275-swe-20262719
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-275-swe-20262719
**Head：** af9e22900cedfdf290c066ad80483c6b3330fa5c
**標題：** worktree 會話的 Bash 與 git 不再影響其他 worktree
**開立：** task_pr.py 2026-12-31 23:19:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-275
**分支:** D-275-swe-20262719

worktree 會話的寫入隔離第 2 批：Bash 與 git（REQ-189 FR-189-24、25）。

## 改動
- 以 `--worktree` 或 `EnterWorktree` 進入的會話：Bash 不能寫入其他 linked worktree；git 不能指向主工作樹或其他 linked worktree。
- 在 worktree 目錄內直接啟動的會話：可以使用主工作樹，不能使用其他 linked worktree。
- 判斷 git 指向哪個 repo 時，計入 `cd`、`-C`、`--git-dir`、`GIT_DIR`、`GIT_WORK_TREE` 與固定值變數。無法確定時，唯讀的 git 不擋，會寫入的 git 維持拒絕。
- 拒絕訊息寫出目前的 worktree，並要求在其中執行。

這是避免誤寫的檢查，不是安全邊界。

## 測試
Commit `af9e22900`：

- oh-my-moda-agent `--lib`：1676 項通過（run 52987036544）
- oh-my-moda-cli `d275_`：5 項通過（run 52987564039）
- oh-my-moda-cli `d235_`：28 項通過（run 52987912164）
- oh-my-moda-cli `d250_`：14 項通過（run 52988286749）
- oh-my-moda-cli `d228_`：17 項通過（run 52988631244）
- oh-my-moda-cli `d171_`：4 項通過（run 52988972636）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
