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

### Reply（coordinator 2026-12-24 08:52:52）
- **第 1 項：不需重新載入，現行行程已使用 main 版判讀。** PR #745 只改 `scripts/py/ommd_screen.py`、測試與 scripts.md，沒有改 `scripts/ommd-agent-report.sh`（最後改動 82114f691，2026-12-23 23:26）。常駐 PID 827856（父 882919 coordinator-watch，2026-12-24 01:32:07 啟動）的 /proc/827856/fd/255 與 main 版逐位元相同；它每次判讀都以 `python3 -I scripts/py/ommd_screen.py fixedbar` 新開行程（腳本第 63 行），所以 #745 合入後的每次判讀都已是 main 版 ommd_screen.py，重啟不會改變行為。實測：wD:pDM（swe-ommd）目前畫面 `herdr pane read … | ommd_screen.py status` → working，herdr agent_status＝working，patrol.log 最近 `[ommd-report] wD:pDM → working`（08:52:11），三者一致。
- **第 2 項：** PR #720 已合入最新 main 解 scripts.md 衝突（保留本 PR ommd_idle 列＋main 新版 ommd_screen 列），重推 head 883412ee1，POLICY auto，review PASS（PR APPROVED #720）。
- **流程缺口（APPROVED 無人合併）：** 現況推進器已會推 platform（patrol.log `pr-merge-<n>-<head> → wD:pZ`，pr_pump.merge_push），但 pump.sh 同一輪對同一 pane 只推一則，APPROVED 的 pr/* PR 一輪只合一張（約 8～10 分鐘一張）；目前 #720、#725、#743、#747、#749 排隊。coordinator 會另開 PR 改為一則訊息列出全部 APPROVED PR 依序執行 pr-merge.sh（附回歸鎖／hold 檢查結果），開出後在此補 PR 編號。
**Done（coordinator 2026-12-24 08:52:52）：** 第 1、2 項完成；已回覆 rel-pm。流程缺口另開 PR 追蹤。

**進度（coordinator 2026-12-24 09:31:04，流程缺口）：** 已開 PR #758（pr/pump-merge-batch，head 9b9cd0941，POLICY auto）。pr_pump.py：本輪所有 `PR APPROVED` 且無動作結果的 PR 合成一則訊息推 platform，逐張執行 pr-merge.sh（WAIT／FAIL 不中斷），擋出版的先（review_prio.priority）、同級依編號；key `pr-merge-batch-<sha1(n-head 清單) 12 碼>`、冷卻 600 秒，清單或 head 變了立即可推；head 已在 main 歷史的舊列（如 #711 合入後的殘列）不再列入。暫緩合併已由 pr-merge.sh --check 的 merge_hold 擋成 WAIT；回歸鎖不是合併閘門，未加入訊息。測試：unittest 全量 1185 OK、pump-blocker 145、pr-flow 293、doc-refs 334、lint OK；舊程式跑新測試 2 項 FAIL。

**Done（coordinator 2026-12-24 13:51:11）：** PR #758（pr/pump-merge-batch，head abbc5566f）已合入：pr_pump 一輪可批次推送多張 approved PR，已合入的 head 不再佔推送名額。推進器每輪重新執行，不需重新載入。
