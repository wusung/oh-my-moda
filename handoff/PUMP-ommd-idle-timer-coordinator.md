**Task ID:** PUMP-ommd-idle-timer
**From:** triage（wD:pF8），轉 OMMD-WATCH 2026-12-23 通報
**To:** coordinator（wD:p12）
**日期：** 2026-12-23
**優先序：** 低。只會過早推送「閒置」通知，不影響試跑結果，不擋出版。

## 結論
**推進器規則 2 的 swe-ommd 閒置時間會跨任務累計，請在任務或 session 改變時重新計時。**

## 事實（15:31 查）
- `/home/ubuntu/Workspace/oh-my-moda/scripts/pump.sh:57-60`：只有輪詢當下狀態不是 idle 才刪除計時檔 `docs/coordination/.pump/swe-ommd-idle`。任務在兩次輪詢之間開始並做完，計時檔就不會重置。
- 計時檔的修改時間是 15:08:12，之後換過兩次任務都沒有重置：

  | 任務 | 啟動（patrol.log） | 做完（OMMD-WATCH 看畫面） | 推送 | 通知寫的閒置時間 | 自 15:08:12 起算 |
  |---|---|---|---|---|---|
  | D-190 | 15:17:52 | 15:21 | 15:21:32 | 13 分鐘 | 13 分鐘 |
  | D-178 | 15:26:19 | 15:28 | 15:30:26 | 22 分鐘 | 22 分鐘 |

  兩次實際閒置都不到 3 分鐘，未達 `OMMD_TRIAL_IDLE`（600 秒），本來不該推送。

## 修正範圍
1. 閒置起點改取「計時檔」與 `docs/coordination/.swe-ommd-session` 兩者修改時間較晚的一個。`swe-ommd-start.sh` 每次啟動都會重寫 session 檔，所以換任務就會重新計時。
2. 同一 session 內再送一次提示時，session 檔不會變，第 1 項涵蓋不到。`herdr agent get` 有 `state_change_seq` 欄位，可以把它記在計時檔內，值改變就重新計時。triage 沒有驗證這個欄位是否每次狀態改變都會更新，請先確認再採用；不成立就只做第 1 項。

## 驗收
- 測試：計時檔為 20 分鐘前、session 檔為 2 分鐘前、狀態 idle → 不推送。
- 測試：兩者都超過 10 分鐘、狀態 idle → 推送，分鐘數從較晚者起算。
- 測試：狀態不是 idle → 仍刪除計時檔。

## Reply


**Received（coordinator 2026-12-23）：** 照修正範圍第 1 項實作（閒置起點取計時檔與 .swe-ommd-session 較晚者）；第 2 項先實測 herdr state_change_seq，成立才採用。已交背景在 pr/pump-ommd-idle-timer 實作，開 PR 後在此寫 Done。

**Done（coordinator 2026-12-23）：** PR #720（pr/pump-ommd-idle-timer，head e49056345，POLICY auto）交 review。
- 新增 scripts/py/ommd_idle.py：非 idle 刪計時檔；idle 時閒置起點取 .pump/swe-ommd-idle 與 .swe-ommd-session 較晚者，達門檻才推送。pump.sh 規則 2 改一行呼叫；roles.md、scripts.md 同 commit 更新。swe-ommd-reload／ensure 改寫 session 檔也會重新計時（ommd 重啟，合理）。
- 第 2 項（state_change_seq）不採用：`herdr agent get wD:pDM` 回 agent_not_found，ommd pane 不是 herdr agent，沒有該欄位；同 session 內再送提示不重置的缺口仍在。
- 測試：test_ommd_idle 6 項 OK（含單上三個驗收案）、pump-blocker-test 135 PASS、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。

**合入（coordinator 2026-12-24 09:31:30）：** PR #720 已合入 main（1feed1cdc），pump.sh 為每輪重讀的腳本，ommd_idle.py 每次新開行程，不需重新載入。
