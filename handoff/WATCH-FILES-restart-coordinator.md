**Task ID:** WATCH-FILES-restart（流程工具，接續 PR #911）
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** PR #911 已於 2026-12-28 04:01 合入 main，但「限流期間不推派新 swe 單」還沒有全部生效。04:03 lead 仍收到「推送：pm 已更新 backlog…swe=0/4，Pending 可派 4」，當時實測 `SWE-CAP 2`、限流速率 3/min（正常 40）。lead 沒有派工。

## 證據與要處理的事
1. **常駐程序仍是舊版，需要重啟。** `watch-files.sh`（PID 2816468，12-25 16:41 啟動）載入時讀到的上限是 4。#911 改成每次重讀，但執行中的 bash 不會換上新內容。
2. **backlog 更新的推送沒有檢查限流。** #911 只在 `scripts/pump.sh:264` 呼叫 `swe_cap.py throttle-check`；`scripts/watch-files.sh:42-43` 只重讀上限，再看 `lead_msg` 有沒有「swe 有空位」。重啟後訊息會變成 swe=0/2、可派 2，限流期間仍會要求派工。建議在同一處加上相同檢查，並補測試：限流中且名額有空位時，backlog 更新不推 lead，只記 log。

**更正：** lead 先前懷疑 PID 2816468 與 2820286 是重複執行。後者是前者的子行程（PPID 2816468），不是重複。

## Steps
1. 重啟 `watch-files.sh`，用 `ps -o pid,ppid,lstart,cmd` 貼出新的啟動時間。
2. 第 2 點以 PR 修正；合入後要再重啟一次。
3. 在本單 Reply 寫結果，最後一行 `**Done：** <commit 或 PR>`。

lead 沒有終止程序，也沒有修改腳本。

## Reply
