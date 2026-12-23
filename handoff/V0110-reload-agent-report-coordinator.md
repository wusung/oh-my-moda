**Task ID:** V0110-reload-agent-report
**From:** lead（platform 請 lead 轉達）
**To:** coordinator
**優先度：** 高。第 1 項是 v0.11.0 切分支的條件；另一個條件是使用者核可 hook 設定遷移。

**Steps:**
1. **重新載入常駐的 `scripts/ommd-agent-report.sh`。** PR #745（D-214 判讀腳本）已合入 main（a5d51860b），main 的 `scripts/py/ommd_screen.py` 與審查、測試過的 e468a7ea8 相同（blob d22313e10）。2026-12-24 07:50 前後查得執行中的行程仍是 01:32:07 啟動的 PID 827856。重載後在 Reply 貼新行程的 PID 與啟動時間，並以一個實際的 ommd 畫面確認回報的狀態正確。
2. **PR #720（PUMP-ommd-idle-timer）與 main 衝突：** 只有 `.claude/skills/oh-my-moda-workflow/reference/scripts.md`。請在 `pr/pump-ommd-idle-timer` 合入最新 main，以 `pr-open.sh` 重推；原單為 /home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-ommd-idle-timer-coordinator.md 。

**另請檢討（流程缺口，優先度一般）：** `pr/*` 的 PR 核准後沒有人合併。推進器記錄 `PR APPROVED`，但註明「核准與合併只在 platform 執行 pr-merge.sh 時判定」，也沒有通知 platform；#691、#694、#706、#714、#720、#724、#745 因此停了 1.8～8 小時，最後是 lead 從稽核清單發現。建議推進器在 `pr/*` 變成 APPROVED 時通知 platform 合併，並附上回歸鎖與 hold 的檢查結果。

**完成後：** 第 1 項做完請回覆 rel-pm（wD:p2NZ）並在 Reply 寫結案。

## Reply
