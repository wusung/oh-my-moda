**Task ID:** D-325
**PR:** #1017 https://github.com/wusung/oh-my-moda/pull/1017
**分支：** D-325-swe-20262667
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-325-swe-20262667
**Head：** c97175cc25d5d9ac578abefd04b4ae1ef53254f0
**標題：** 縮小終端改用逐行輸入的途中按 Enter 照常送出
**開立：** task_pr.py 2026-12-30 06:48:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-325）

閒置中把終端縮小到放不下底部輸入區時，ommd 改用逐行輸入。切換的瞬間按下的 Enter 以前會卡在輸入列，訊息沒有送出，要再按一次 Enter；現在照常送出，而且只送一次。

## 原因

底部輸入區讀鍵時 Enter 是 `\r`。切換時先開啟行緩衝，之後才還原 Enter 的轉換，這段期間收到的 `\r` 留在終端緩衝，而讀行只認 `\n`。PR #1013 的 CI run 52617545487 因此在 `req285_ac14_big_then_small_sigterm` 等不到請求。

## 做法

離開按鍵模式後，把切換期間收到的字全部讀出，`\r` 換成 `\n`，再依序交給一般讀行處理。

## 已知限制

切換途中打的字不一定會顯示在輸入列，或在 Enter 處顯示 `^M`；內容會照常送出。

## 測試（GitHub Actions）

- 新測試 `d325_`：讓 ommd 停在切換的前後兩個時間點，各以有草稿、沒有草稿執行。只加測試、尚未修正的 commit 上失敗，修正後連續 3 次通過。
- 既有測試：`req285_`、`d211_`、`d252_`、`d214_`、`d217_`、`d198_`、`interactive_eof`。
- 停止點由 `OMMD_TEST_FALL_BACK_DIR` 控制，只在 debug 建置有效，與既有的 `OMMD_TEST_PANIC` 相同。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1017 85ff951c824d02fb8d97e503bf7031725d987aec（pr_merge.py）
