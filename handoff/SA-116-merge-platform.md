**Task ID:** SA-116
**PR:** #1108 https://github.com/wusung/oh-my-moda/pull/1108
**分支：** SA-116-swe-20262790
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-20262790
**Head：** f1fe1ead7da5a981b86644b1aaf659e322194f8f
**標題：** 回應進行中立即顯示 /status
**開立：** task_pr.py 2026-12-31 22:38:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-116
**分支:** SA-116-swe-20262790

模型回應進行中輸入 `/status` 會立即顯示，不排隊、不中斷回合（REQ-097 FR-097-03）。

- 回合開始時先取好資料，顯示時不等待回合使用的鎖。
- 只在固定底部區使用中的回合適用；逐行輸出模式與 `/compact` 等待期間維持排隊。
- 閒置時的輸出不變。

## 測試

Commit `f1fe1ead7`：

- oh-my-moda-cli `--lib`：319 項通過（run 52981572751）
- oh-my-moda-cli `sa116_`：11 項通過（run 52981851679）
- oh-my-moda-cli `d198_`：26 項通過（run 52982216426）
- oh-my-moda-cli `d236_`：8 項通過（run 52982611510）
- oh-my-moda-cli `d185_`：2 項通過（run 52982935861）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 2026-12-31：要補上驗收發現的 Version、Model 兩個欄位修正再合併；補完由 lead 解除。
