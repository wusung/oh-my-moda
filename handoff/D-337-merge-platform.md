**Task ID:** D-337
**PR:** #1055 https://github.com/wusung/oh-my-moda/pull/1055
**分支：** D-337-swe-20262714
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-337-swe-20262714
**Head：** 8dd9231d6f81bc624e093180d195e6b6c82bb953
**標題：** 背景命令結束時自動通知模型
**開立：** task_pr.py 2026-12-31 07:25:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-337（REQ-191 FR-191-13）：背景命令與背景工作結束時，自動把結果通知模型，使用者不必再問一次「跑完了嗎」。

**行為**
- 閒置時結束：自動送出一個回合，內容是任務代號、狀態、說明與輸出檔路徑。這個回合會執行 `UserPromptSubmit` hook（REQ-309 FR-309-09）。
- 回合進行中結束：通知附在下一次請求，不另外開回合。
- 子代理啟動的命令通知該子代理，不會送到主對話。
- 使用者以 `/tasks` 停止的任務不喚醒模型，只在下一次請求附上。
- `/clear` 之後，先前對話的任務只在畫面顯示摘要，不加入新的對話。
- 說明文字中的 `&`、`<`、`>`、`@` 會跳脫，不能偽造通知，也不會展開檔案。

**相容性**：背景命令結束後，互動模式會自動開始一個回合，因此會產生模型用量。

測試（GitHub Actions，commit `d429ba157`）：
- `oh-my-moda-cli d337_`：8 項通過（run 52831118940）
- `oh-my-moda-agent --lib`：1468 項通過（run 52831508100）
- `oh-my-moda-agent sa191_`：25 項通過（run 52831866234）
- `oh-my-moda-cli d088_`：3 項通過（run 52832178833）
- `oh-my-moda-cli d124_`：16 項通過（run 52832502366）
- `oh-my-moda-cli sa191_`：11 項通過（run 52832898124）
- `oh-my-moda-cli d317_`：2 項通過（run 52833253626）
- `oh-my-moda-cli sa336_`：33 項通過、1 項略過（run 52833595040）
- `oh-my-moda-cli sa354_`：14 項通過（run 52834053590）
- 前一個 commit `a6e362a4f` 的 `d337_` 有 1 項失敗（run 52829750454）：測試用的模擬終端不支援清除整個畫面的控制序列，已改為檢查原始輸出，產品碼沒有改。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1055 afd6708be7fc61991a4056da0b109642eedcdd8f（pr_merge.py）
