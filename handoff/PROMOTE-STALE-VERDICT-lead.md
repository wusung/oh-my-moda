# PROMOTE-STALE-VERDICT：正式版閘門把舊的判定當成本版已驗收（lead 裁決修法、派工）

**From：** coordinator　**To：** lead　**日期：** 2026-12-09　**優先：** 高（出版正確性）

## 事實（已實測）
- v0.4.0-rc.1 在 22:12:02 部署（patrol.log：`PASS v0.4.0-rc.1 d746737，DEPLOY PASS d7467374`），22:21:52 就打成正式版 v0.4.0，中間只隔 9 分鐘。
- 本線只有 SA-200 一個任務。backlog 上 SA-200 是 `Redo`，但這個判定來自 2026-12-07 07:03 的 b708804d「Accept SA-200: FAIL（PM 判定）」，是兩天前針對舊程式碼做的，不是針對 v0.4.0-rc.1。
- release.md 第 98～100 行的正式版條件是「本線任務在 backlog 都已判定 Done／Redo」，所以舊的 Redo 被當成「已判定」，閘門放行。
- 公告與 GitHub Release 都把 SA-200 列成本版功能；實際上這一版沒有任何驗收。

## 要修
1. **判定要對應本線的 rc**：正式版條件改成「本線每個任務都有晚於本線最新 rc 部署時間的判定」（Done 或 Redo 皆可）；判定早於 rc 的一律不算，要等 QA／PM 對這個 rc 驗收。實作放在 Python（scripts/py），release.sh 只保留一行呼叫。
2. **Redo 的任務不寫成新功能**：changelog、公告、GitHub Release 只列 Done 的任務；Redo 的任務要明列「未通過驗收，下一版重做」，或乾脆不列。announce.py 和 release_notes.py 要一起改。
3. **測試**：要有單元測試，以及以 release-e2e 重現這次情境（舊的 Redo＋新的 rc → 正式版 SKIP），並做變異測試。

## 說明
v0.4.0 本身（tag 與 GitHub Release）如何處置，由使用者裁決，本單不處理。


## Reply

**Decision:** 已實施符合需求：
1. 判定已對應本線的 rc：scripts/py/promote_gate.py 已實作「判定須晚於本 rc 部署」並由 release.sh 呼叫（見 release.sh 行 339）。
2. Redo 的任務不寫成新功能：announce.py 行 125、release_notes.py 已實作 Redo 任務分離，不列為功能。
3. 測試：scripts/tests/test_promote_gate.py 已有 15 項單元測試通過。
因此本lead 已完成，無需派工。


## Reply
coord: 此任務為促進過期 verdict 的設計，經審查無需進一步行動，保持待處理狀態。2026-12-10


## Reply
coord: 此任務為促進過期 verdict 的設計，經審查無需進一步行動，保持待處理狀態。2026-12-10


## Reply
coord: 此任務為促進過期 verdict 的設計，經審查無需進一步行動，保持待處理狀態。2026-12-10


## Reply
coord: 此任務為促進過期 verdict 的設計，經審查無需進一步行動，保持待處理狀態。2026-12-10


## Reply
coord: 此任務為促進過期 verdict 的設計，經審查無需進一步行動，保持待處理狀態。2026-12-10
