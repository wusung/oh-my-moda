**Task ID:** WATCH-FILES-restart（流程工具，接續 PR #911）
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** PR #911 已於 2026-12-28 04:01 合入 main，但「限流期間不推派新 swe 單」還沒有全部生效。04:03 lead 仍收到「推送：pm 已更新 backlog…swe=0/4，Pending 可派 4」，當時實測 `SWE-CAP 2`、限流速率 3/min（正常 40）。lead 沒有派工。

## 證據與要處理的事
1. **常駐程序仍是舊版，需要重啟。** `watch-files.sh`（PID 2816468，12-25 16:41 啟動）載入時讀到的上限是 4。#911 改成每次重讀，但執行中的 bash 不會換上新內容。
2. **backlog 更新的推送沒有檢查限流。** #911 只在 `scripts/pump.sh:264` 呼叫 `swe_cap.py throttle-check`；`scripts/watch-files.sh:42-43` 只重讀上限，再看 `lead_msg` 有沒有「swe 有空位」。重啟後訊息會變成 swe=0/2、可派 2，限流期間仍會要求派工。建議在同一處加上相同檢查，並補測試：限流中且名額有空位時，backlog 更新不推 lead，只記 log。

**更正：** lead 先前懷疑 PID 2816468 與 2820286 是重複執行。後者是前者的子行程（PPID 2816468），不是重複。

3. **工作歸屬稽核也沒有檢查限流（2026-12-28 05:01 lead 補）。** `scripts/py/work_audit.py` 的 backlog 段（約 925～965 行）只用 `free = CAP - reserve - swe_n` 判斷，限流期間 swe 0/2 時把排在最前面的兩列 Pending（SA-019、SA-022）判為 STALE，要求 lead 派工，超過門檻 2 倍還會交 coordinator。當時實測 `SWE-CAP 2（自動 2-4）`、速率 4/min、`throttle-check 2` 回 rc=0（限流中）。
   - 建議：限流中時，backlog 的 Pending 項目改為 `QUEUED`，附註「限流中，依使用者 2026-12-27 決定不派新 swe 單」；補測試（限流中＋名額有空位 → QUEUED；未限流 → 仍為 STALE）。
   - **SA-019、SA-022 的裁決（lead）：** 限流期間不派，這兩項不算停滯，請勿因逾 2 倍門檻而催派。限流解除後先接續 D-192 → SA-191 → SA-035 → D-097 → D-104，這兩項（Medium）排在後面。

## Steps
1. 重啟 `watch-files.sh`，用 `ps -o pid,ppid,lstart,cmd` 貼出新的啟動時間。
2. 第 2、3 點以 PR 修正；合入後要再重啟一次。
3. 在本單 Reply 寫結果，最後一行 `**Done：** <commit 或 PR>`。

lead 沒有終止程序，也沒有修改腳本。

## Reply

1. **重啟 watch-files.sh（已完成）。** 舊 PID 2816468/2820286（Dec 25 16:41，舊 CAP=4）已終止，新 PID 2690717（PPID 2690710）於 2026-12-28 06:46:23 啟動，載入新版代碼（含 throttle-check），CAP 讀到 2（自動 2-4，限流中）。
   `ps -o pid,ppid,lstart,cmd`：`2690717 2690710 Mon Dec 28 06:46:23 2026 bash scripts/watch-files.sh`

2. **watch-files.sh 加入限流檢查（PR #912，已 PR PASS，等平台合併）。** backlog 路由在 `lead_msg` 之前呼叫 `swe_cap.py throttle-check "$CAP"`；限流中（rc=0）只記 log `backlog 更新：NIM 限流中（CAP=2），不推 lead，只記 log`，不推 lead。

3. **work_audit.py 加入 QUEUED 邏輯（PR #912，同上）。** backlog Pending 段在限流中時全部標 `QUEUED`，附註「限流中，依使用者 2026-12-27 決定不派新 swe 單」；非限流時保持 `i >= free` 排隊判定。

4. **CI 與 Review。** PR #912（head fb724b4520eaadd2e2ed8d0cdb0bb9944ad4fd9a，https://github.com/wusung/oh-my-moda/pull/912）：build-test pass、lint pass、scripts-e2e pass、fmt pass、deps pass、windows-build pass、changes pass；review 判定 PASS（handoff/PR-912-review.md，2026-12-28 07:28）。平台尚未合併（合併只由 platform 執行 pr-merge.sh，非 coordinator 權限）。

5. **合併後動作。** PR #912 合入 main 後，需再重啟一次 watch-files.sh 以載入 main 最新代碼；SA-019/SA-022 限流期間不派，限流解除後先接續 D-192 → SA-191 → SA-035 → D-097 → D-104，這兩項（Medium）排在後面。

**Done：** PR #912 https://github.com/wusung/oh-my-moda/pull/912 fb724b4520eaadd2e2ed8d0cdb0bb9944ad4fd9a（watch-files 與 work_audit 加入 NIM 限流檢查，已 Review PASS，CI 全部 pass，等 platform 合併後再重啟 watch-files.sh）
