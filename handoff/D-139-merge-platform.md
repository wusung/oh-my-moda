**Task ID:** D-139
**PR:** #1074 https://github.com/wusung/oh-my-moda/pull/1074
**分支：** D-139-swe-20262748
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-20262748
**Head：** 01e3ee5b4f411f2ecd7a3bce51db2a85f21a8589
**標題：** /code-review 背景審查顯示已耗時間與 token 用量
**開立：** task_pr.py 2026-12-31 13:54:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
互動模式執行 `/code-review`、`/review` 時，審查在背景進行。底部模式列現在會顯示 ` · code-review 12s` 這樣的命令名與已耗秒數，沒有按鍵時也會持續增加，全部審查完成後消失。完成後送回主對話的 `<task-notification>` 在 `<usage>` 內多了 `<tokens>`，是這次審查所有模型呼叫的 input＋output 總和，`/code-review ultra` 也包含在內。

依據：REQ-276 FR-276-11，backlog D-139。

## 已知行為

- 同時有多個審查時，顯示第一個審查的命令名與開始時間，直到全部完成才消失。
- 審查失敗時 `<tokens>` 為 0，失敗前已用的 token 沒有計入。
- 終端放不下固定底部區、改為逐行輸出時，秒數只在顯示提示框時更新。
- `-p` 的輸出不變。

## 測試

Commit `01e3ee5b4`：

- oh-my-moda-cli `d088_`：4 項通過（run 52910737581）
- oh-my-moda-agent `--lib`：1549 項通過（run 52911047097）
- oh-my-moda-agent `review`：37 項通過（run 52911351629）
- oh-my-moda-cli `d214_`：8 項通過（run 52911595608）

端到端測試在 PTY 上執行 `ommd`，審查請求由 stub 卡住：期間不送任何按鍵，確認模式列秒數增加 2 秒以上，放行後消失。

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1074 5d47d1f1f949a259b0083a5c6c2f1de11b89295b（pr_merge.py）
