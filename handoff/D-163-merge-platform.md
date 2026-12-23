**Task ID:** D-163
**PR:** #661 https://github.com/wusung/oh-my-moda/pull/661
**分支：** D-163-swe-20262273
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-163-swe-20262273
**Head：** f61659965ab777b5dfc9c014c3813d0d9041a3eb
**標題：** D-163: 工具等待使用者輸入時暫停轉圈動畫
**開立：** task_pr.py 2026-12-23 20:08:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
工具執行中等待使用者輸入時（例：ExitPlanMode 選 `keep-planning`），轉圈動畫每 100 ms 清掉游標所在行，提示與輸入中的文字都看不到。

**做法**
- 新模組 `oh-my-moda-ui/src/progress_line.rs`：動畫的「檢查提示＋輸出」與提示的「宣告等待＋清掉動畫」用同一個鎖，鎖不跨等待輸入、不跨 `await`。
- 動畫停止或被中斷時同步清除，且只清自己畫出的那一行。回答後動畫恢復。

**本輪更新**
- 併入 main（含 #693、D-195），沒有衝突，產品程式碼未另外修改。
- `d163_prompt_spinner` 啟動 `ommd` 時設定 `OMMD_TRUST_WORKSPACE=1`，`OMMD_TMPDIR` 指到測試的暫存目錄。

**驗證（本機，有 tmux，沒有略過）**
- `d163_prompt_spinner` 7 passed、`d195_name_on_divider` 10 passed、`sa210_fixed_bar` 16 passed。
- `cargo check --workspace --tests` 通過；`module_lint.py` OK。
- 併入 main 後的完整測試由 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

（lead 2026-12-23 20:10：補修完成，已移除暫緩行。）

**已合入：** PR #661 1da6fadc7fdaa5c883b1f52ae6a2fa22194bdc6f（pr_merge.py）
