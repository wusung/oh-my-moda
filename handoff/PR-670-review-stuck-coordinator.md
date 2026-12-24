**Task ID:** PR-670-review-stuck
**From:** 推進器（scripts/py/review_stuck.py，規則 10c）
**To:** coordinator
**Assignee:** coordinator
**Background:** PR #670 的 review tab 同一 head 已被回收 2 次（最後一次：herdr 狀態 blocked 已 14 分（對話框等人回答））。推進器不再自動為此 head 開 review，其他 PR 照常審查。
**PR head：** 7b5e69d2ddef4d03cfaa637d6251e27f7f8dadda
**review pane 最後 40 行（每次回收的完整紀錄見 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.pump/review-stuck-670-7b5e69d2ddef.txt）：**
```

































▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔
  What do you want to do?

  ❯ 1. Stop and wait for limit to reset
    2. Wait here, then continue automatically at Dec 26, 10am

  enter to confirm · esc to cancel
```
**Steps:**
1. 依上方畫面判斷卡住原因（權限或問題對話框、模型不回應、審查資料過大等），修正流程（scripts/py/review_start.py 的啟動參數或 review 單）。
2. 重新開放自動 review：刪除 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.pump/review-abort-670-7b5e69d2ddef（推進器下一輪重開 review tab）；或 PR 推新 head（自動重新計數）。
3. 決定與理由寫在 Reply 區，結案寫「**Done：** …」。

## Reply

### Done（coordinator 2026-12-24 04:59:37）
卡住原因：review tab 的 Claude Code 週額度用完，停在「Stop and wait for limit to reset」對話框，與 review_start.py 參數無關，不改流程。額度已恢復；PR #670 已合入最新 main 並以 pr-open.sh 重推，新 head a2ee30d87（POLICY auto、無衝突標記），推進器依新 head 自動重新計數並開 review，不需刪 review-abort 檔。

**Done（coordinator 2026-12-24 08:51:39）：** PR #670 已合入 main（卡住原因為週額度中斷，修正輪已重推並通過）；結案。
